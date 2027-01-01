use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures::FutureExt;
use graphile_worker_lifecycle_hooks::{HookRegistry, JobComplete, JobFail};
use graphile_worker_shutdown_signal::ShutdownSignal;
use sqlx::postgres::{PgArguments, PgPoolOptions, PgRow};
use sqlx::query::{Query, QueryAs};
use sqlx::{FromRow, PgPool, Postgres};

use super::{CompletionBatcher, CompletionRequest, FailureBatcher, FailureRequest};

fn safe_query(sql: impl Into<String>) -> Query<'static, Postgres, PgArguments> {
    sqlx::query(sqlx::AssertSqlSafe(sql.into()))
}

fn safe_query_as<T>(sql: impl Into<String>) -> QueryAs<'static, Postgres, T, PgArguments>
where
    T: for<'row> FromRow<'row, PgRow>,
{
    sqlx::query_as(sqlx::AssertSqlSafe(sql.into()))
}

static SCHEMA_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn database_pool() -> Option<PgPool> {
    let database_url = std::env::var("DATABASE_URL").ok()?;
    PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy(&database_url)
        .ok()
}

async fn setup_schema(pg_pool: &PgPool, prefix: &str) -> String {
    let schema = format!(
        "graphile_worker_{prefix}_{}_{}",
        std::process::id(),
        SCHEMA_COUNTER.fetch_add(1, Ordering::SeqCst)
    );
    graphile_worker_migrations::migrate(pg_pool, &schema)
        .await
        .expect("Failed to migrate fallback test schema");
    schema
}

async fn drop_schema(pg_pool: &PgPool, schema: &str) {
    safe_query(format!("DROP SCHEMA IF EXISTS {schema} CASCADE"))
        .execute(pg_pool)
        .await
        .expect("Failed to drop fallback test schema");
}

async fn lock_jobs(pg_pool: &PgPool, schema: &str, worker_id: &str) {
    safe_query(format!(
        "UPDATE {schema}._private_jobs SET locked_by=$1, locked_at=now()"
    ))
    .bind(worker_id.to_owned())
    .execute(pg_pool)
    .await
    .expect("Failed to lock fallback test jobs");
}

fn completion_hooks(counter: Arc<AtomicUsize>) -> Arc<HookRegistry> {
    let mut hooks = HookRegistry::new();
    hooks.on(JobComplete, move |_ctx| {
        let counter = counter.clone();
        async move {
            counter.fetch_add(1, Ordering::SeqCst);
        }
    });
    Arc::new(hooks)
}

fn failure_hooks(counter: Arc<AtomicUsize>) -> Arc<HookRegistry> {
    let mut hooks = HookRegistry::new();
    hooks.on(JobFail, move |_ctx| {
        let counter = counter.clone();
        async move {
            counter.fetch_add(1, Ordering::SeqCst);
        }
    });
    Arc::new(hooks)
}

fn ready_shutdown_signal() -> ShutdownSignal {
    futures::future::ready(()).boxed().shared()
}

#[tokio::test]
/// Closed-channel completion persists before emitting a named release hint.
async fn completion_batcher_falls_back_after_shutdown() {
    let Some(pg_pool) = database_pool() else {
        return;
    };
    for has_queue in [false, true] {
        let schema = setup_schema(&pg_pool, "completion_fallback").await;
        let utils = crate::worker_utils::client::WorkerUtils::new(pg_pool.clone(), schema.clone());
        let job = utils
            .add_raw_job(
                "completion_fallback_job",
                serde_json::json!({}),
                crate::JobSpec {
                    queue_name: has_queue.then(|| "completion_fallback_queue".into()),
                    ..Default::default()
                },
            )
            .await
            .expect("Failed to add completion fallback job");
        let job_id = *job.id();
        lock_jobs(&pg_pool, &schema, "worker").await;
        if has_queue {
            safe_query(format!(
                "UPDATE {schema}._private_job_queues SET locked_by='worker', locked_at=now()"
            ))
            .execute(&pg_pool)
            .await
            .unwrap();
        }
        let hook_count = Arc::new(AtomicUsize::new(0));

        let wakeup = Arc::new(crate::queue_wakeup::QueueWakeup::default());
        let batcher = CompletionBatcher::new(
            Duration::from_secs(60),
            pg_pool.clone(),
            schema.clone(),
            "worker".to_string(),
            completion_hooks(hook_count.clone()),
            ready_shutdown_signal(),
            wakeup.clone(),
        );
        batcher.await_shutdown().await;

        batcher
            .complete(CompletionRequest {
                job_id,
                has_queue,
                job: Arc::new(job),
                duration: Duration::ZERO,
            })
            .await
            .expect("direct fallback completion must persist successfully");

        assert_eq!(hook_count.load(Ordering::SeqCst), 1);
        assert_eq!(wakeup.next().now_or_never(), has_queue.then_some(1));

        let remaining: (i64,) = safe_query_as(format!(
            "SELECT COUNT(*) FROM {schema}._private_jobs WHERE id = $1"
        ))
        .bind(job_id)
        .fetch_one(&pg_pool)
        .await
        .expect("Failed to count completed fallback job");
        assert_eq!(remaining.0, 0);

        if has_queue {
            let queue: (Option<String>, bool) = safe_query_as(format!(
                "SELECT locked_by, locked_at IS NOT NULL FROM {schema}._private_job_queues"
            ))
            .fetch_one(&pg_pool)
            .await
            .unwrap();
            assert_eq!(
                queue,
                (None, false),
                "successful fallback releases the named queue"
            );
        }

        drop_schema(&pg_pool, &schema).await;
    }
    pg_pool.close().await;
}

#[tokio::test]
async fn completion_batcher_acknowledges_enqueue_before_persistence() {
    let Some(pg_pool) = database_pool() else {
        return;
    };
    let schema = setup_schema(&pg_pool, "completion_enqueue").await;
    let utils = crate::worker_utils::client::WorkerUtils::new(pg_pool.clone(), schema.clone());
    let job = utils
        .add_raw_job(
            "completion_enqueue_job",
            serde_json::json!({}),
            crate::JobSpec::default(),
        )
        .await
        .unwrap();
    let job_id = *job.id();
    lock_jobs(&pg_pool, &schema, "worker").await;
    let completed = Arc::new(AtomicUsize::new(0));
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let shutdown_signal = async move {
        let _ = shutdown_rx.await;
    }
    .boxed()
    .shared();
    let batcher = CompletionBatcher::new(
        Duration::from_secs(60),
        pg_pool.clone(),
        schema.clone(),
        "worker".into(),
        completion_hooks(completed.clone()),
        shutdown_signal,
        Default::default(),
    );
    batcher
        .complete(CompletionRequest {
            job_id,
            has_queue: false,
            job: Arc::new(job),
            duration: Duration::ZERO,
        })
        .await
        .expect("open channel acknowledges enqueueing");
    assert_eq!(completed.load(Ordering::SeqCst), 0);
    let remaining: (i64,) = safe_query_as(format!(
        "SELECT count(*) FROM {schema}._private_jobs WHERE id=$1"
    ))
    .bind(job_id)
    .fetch_one(&pg_pool)
    .await
    .unwrap();
    assert_eq!(remaining.0, 1);
    shutdown_tx.send(()).unwrap();
    tokio::time::timeout(Duration::from_secs(5), batcher.await_shutdown())
        .await
        .expect("pending completions drain");
    assert_eq!(completed.load(Ordering::SeqCst), 1);
    let remaining: (i64,) = safe_query_as(format!(
        "SELECT count(*) FROM {schema}._private_jobs WHERE id=$1"
    ))
    .bind(job_id)
    .fetch_one(&pg_pool)
    .await
    .unwrap();
    assert_eq!(remaining.0, 0);
    drop_schema(&pg_pool, &schema).await;
    pg_pool.close().await;
}

#[tokio::test]
/// Neither a batch nor the direct fallback deletes a job another worker holds.
async fn completion_batcher_keeps_jobs_of_another_worker() {
    let Some(pg_pool) = database_pool() else {
        return;
    };
    for (has_queue, direct) in [(false, false), (false, true), (true, false), (true, true)] {
        let schema = setup_schema(&pg_pool, "completion_other_holder").await;
        let utils = crate::worker_utils::client::WorkerUtils::new(pg_pool.clone(), schema.clone());
        let job = utils
            .add_raw_job(
                "completion_other_holder_job",
                serde_json::json!({}),
                crate::JobSpec {
                    queue_name: has_queue.then(|| "completion_other_holder_queue".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        lock_jobs(&pg_pool, &schema, "other").await;

        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
        let batcher = CompletionBatcher::new(
            Duration::from_secs(60),
            pg_pool.clone(),
            schema.clone(),
            "worker".into(),
            Arc::new(HookRegistry::new()),
            async move {
                let _ = shutdown_rx.await;
            }
            .boxed()
            .shared(),
            Default::default(),
        );
        let request = CompletionRequest {
            job_id: *job.id(),
            has_queue,
            job: Arc::new(job),
            duration: Duration::ZERO,
        };
        if direct {
            shutdown_tx.send(()).unwrap();
            batcher.await_shutdown().await;
            batcher.complete(request).await.unwrap();
        } else {
            batcher.complete(request).await.unwrap();
            shutdown_tx.send(()).unwrap();
            batcher.await_shutdown().await;
        }

        let holders: Vec<(Option<String>,)> =
            safe_query_as(format!("SELECT locked_by FROM {schema}._private_jobs"))
                .fetch_all(&pg_pool)
                .await
                .unwrap();
        assert_eq!(
            holders,
            [(Some("other".to_owned()),)],
            "has_queue={has_queue}, direct={direct}"
        );
        drop_schema(&pg_pool, &schema).await;
    }
    pg_pool.close().await;
}

#[tokio::test]
/// Successful direct fallback persists the error and emits its failure hook.
/// Closed-channel failure persists before emitting a named release hint.
async fn failure_batcher_falls_back_after_shutdown() {
    let Some(pg_pool) = database_pool() else {
        return;
    };
    for has_queue in [false, true] {
        let schema = setup_schema(&pg_pool, "failure_fallback").await;
        let utils = crate::worker_utils::client::WorkerUtils::new(pg_pool.clone(), schema.clone());
        utils
            .add_raw_job(
                "failure_fallback_job",
                serde_json::json!({}),
                crate::JobSpec {
                    queue_name: has_queue.then(|| "serial".into()),
                    ..Default::default()
                },
            )
            .await
            .expect("Failed to add failure fallback job");
        let tasks = graphile_worker_queries::task_identifiers::get_tasks_details(
            &pg_pool,
            &schema,
            vec!["failure_fallback_job".into()],
        )
        .await
        .unwrap();
        let job = graphile_worker_queries::get_job::get_job(
            &pg_pool,
            &tasks,
            &schema,
            "worker",
            &[],
            None,
        )
        .await
        .unwrap()
        .expect("Failed to claim failure fallback job");
        let job_id = *job.id();
        let hook_count = Arc::new(AtomicUsize::new(0));

        let wakeup = Arc::new(crate::queue_wakeup::QueueWakeup::default());
        let batcher = FailureBatcher::new(
            Duration::from_secs(60),
            pg_pool.clone(),
            schema.clone(),
            "worker".to_string(),
            failure_hooks(hook_count.clone()),
            ready_shutdown_signal(),
            wakeup.clone(),
        );
        batcher.await_shutdown().await;

        batcher
            .fail(FailureRequest {
                job: Arc::new(job),
                error: "direct failure".to_string(),
                will_retry: true,
            })
            .await
            .expect("direct fallback failure must persist successfully");

        assert_eq!(hook_count.load(Ordering::SeqCst), 1);
        assert_eq!(wakeup.next().now_or_never(), has_queue.then_some(1));

        let row: (Option<String>, Option<String>) = safe_query_as(format!(
            "SELECT last_error, locked_by FROM {schema}._private_jobs WHERE id = $1"
        ))
        .bind(job_id)
        .fetch_one(&pg_pool)
        .await
        .expect("Failed to fetch failed fallback job");
        assert_eq!(row.0.as_deref(), Some("direct failure"));
        assert!(row.1.is_none());

        drop_schema(&pg_pool, &schema).await;
    }
}

#[derive(Clone, Debug, Default)]
struct CompletionGate {
    started: Arc<tokio::sync::Notify>,
    finish: Arc<tokio::sync::Notify>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct ShutdownCompletionJob {}

impl crate::TaskHandler for ShutdownCompletionJob {
    const IDENTIFIER: &'static str = "shutdown_completion_job";

    async fn run(self, ctx: crate::WorkerContext) -> impl crate::IntoTaskHandlerResult {
        let gate = ctx.get_ext::<CompletionGate>().unwrap().clone();
        gate.started.notify_one();
        gate.finish.notified().await;
    }
}

#[tokio::test]
async fn worker_reports_direct_completion_failure_during_shutdown() {
    use crate::errors::GraphileWorkerError;
    use crate::runner::{ReleaseJobError, WorkerRuntimeError};

    let Some(pg_pool) = database_pool() else {
        return;
    };
    for has_queue in [false, true] {
        let schema = setup_schema(&pg_pool, "completion_error").await;
        let gate = CompletionGate::default();
        let completed = Arc::new(AtomicUsize::new(0));
        let worker = Arc::new(
            crate::Worker::options()
                .database(pg_pool.clone())
                .schema(schema.clone())
                .concurrency(1)
                .poll_interval(Duration::from_millis(10))
                .use_notification_delivery(false)
                .listen_os_shutdown_signals(false)
                .shutdown_grace_period(Duration::from_secs(5))
                .complete_job_batch_delay(Duration::from_secs(60))
                .define_job::<ShutdownCompletionJob>()
                .add_extension(gate.clone())
                .on(JobComplete, {
                    let completed = completed.clone();
                    move |_| {
                        let completed = completed.clone();
                        async move {
                            completed.fetch_add(1, Ordering::SeqCst);
                        }
                    }
                })
                .init()
                .await
                .unwrap(),
        );
        let job = worker
            .create_utils()
            .add_job(
                ShutdownCompletionJob {},
                crate::JobSpec {
                    queue_name: has_queue.then(|| "shutdown_completion_queue".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let job_id = *job.id();
        safe_query(format!("CREATE FUNCTION {schema}.reject_completion() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION USING ERRCODE='40001', MESSAGE='injected completion failure'; END $$"))
            .execute(&pg_pool).await.unwrap();
        safe_query(format!("CREATE TRIGGER reject_completion BEFORE DELETE ON {schema}._private_jobs FOR EACH ROW EXECUTE FUNCTION {schema}.reject_completion()"))
            .execute(&pg_pool).await.unwrap();

        let runner = worker.clone();
        let run = tokio::spawn(async move { runner.run().await });
        tokio::time::timeout(Duration::from_secs(5), gate.started.notified())
            .await
            .expect("handler started");
        worker.request_shutdown();
        // Wait for the shutdown listener to close the channel while the handler
        // is still running in its grace period, then finish the handler.
        tokio::time::timeout(
            Duration::from_secs(5),
            worker.completion_batcher.as_ref().unwrap().await_shutdown(),
        )
        .await
        .expect("batcher shut down");
        gate.finish.notify_one();
        let error = tokio::time::timeout(Duration::from_secs(5), run)
            .await
            .expect("worker shutdown finished")
            .expect("worker task completed")
            .expect_err("Worker::run must report the failed fallback completion");
        let WorkerRuntimeError::ProcessJob(error) = error else {
            panic!("unexpected runtime error: {error:?}");
        };
        let error = std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<ReleaseJobError>()
            .expect("release error in runtime source chain");
        assert!(error.to_string().contains(&format!("job '{job_id}'")));
        let source = std::error::Error::source(error)
            .unwrap()
            .downcast_ref::<GraphileWorkerError>()
            .expect("original query error in source chain");
        let GraphileWorkerError::SqlError(source) = source else {
            panic!("expected database error");
        };
        assert_eq!(source.code(), Some("40001"));
        assert!(source.to_string().contains("injected completion failure"));
        assert_eq!(completed.load(Ordering::SeqCst), 0);
        let remaining: (i16, Option<String>, bool) = safe_query_as(format!(
            "SELECT attempts,locked_by,locked_at IS NOT NULL FROM {schema}._private_jobs WHERE id=$1"
        )).bind(job_id).fetch_one(&pg_pool).await.unwrap();
        assert_eq!(remaining, (1, Some(worker.worker_id().clone()), true));
        if has_queue {
            let queue: (Option<String>, bool) = safe_query_as(format!(
                "SELECT locked_by,locked_at IS NOT NULL FROM {schema}._private_job_queues"
            ))
            .fetch_one(&pg_pool)
            .await
            .unwrap();
            assert_eq!(queue, (Some(worker.worker_id().clone()), true));
        }
        drop(worker);
        drop_schema(&pg_pool, &schema).await;
    }
    pg_pool.close().await;
}

#[derive(Clone, Debug, Default)]
struct FailureGate {
    started: Arc<tokio::sync::Notify>,
    finish: Arc<tokio::sync::Notify>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct ShutdownFailureJob {}

impl crate::TaskHandler for ShutdownFailureJob {
    const IDENTIFIER: &'static str = "shutdown_failure_job";

    /// Fails only after the batcher's channel has been deterministically closed.
    async fn run(self, ctx: crate::WorkerContext) -> impl crate::IntoTaskHandlerResult {
        let gate = ctx.get_ext::<FailureGate>().unwrap().clone();
        gate.started.notify_one();
        gate.finish.notified().await;
        Err("handler failure after batcher shutdown")
    }
}

/// Both run modes preserve fallback failure errors and queued ownership after closure.
#[tokio::test]
async fn worker_reports_direct_failure_after_batcher_shutdown() {
    use crate::errors::GraphileWorkerError;
    use crate::runner::{ReleaseJobError, WorkerRuntimeError};

    let Some(pg_pool) = database_pool() else {
        return;
    };
    for (has_queue, run_once) in [(false, false), (true, false), (false, true), (true, true)] {
        let schema = setup_schema(&pg_pool, "failure_error").await;
        let gate = FailureGate::default();
        let failed = Arc::new(AtomicUsize::new(0));
        let worker = Arc::new(
            crate::Worker::options()
                .database(pg_pool.clone())
                .schema(schema.clone())
                .concurrency(1)
                .poll_interval(Duration::from_millis(10))
                .use_notification_delivery(false)
                .listen_os_shutdown_signals(false)
                .shutdown_grace_period(Duration::from_secs(5))
                .fail_job_batch_delay(Duration::from_secs(60))
                .define_job::<ShutdownFailureJob>()
                .add_extension(gate.clone())
                .on(JobFail, {
                    let failed = failed.clone();
                    move |_| {
                        let failed = failed.clone();
                        async move {
                            failed.fetch_add(1, Ordering::SeqCst);
                        }
                    }
                })
                .init()
                .await
                .unwrap(),
        );
        let job = worker
            .create_utils()
            .add_job(
                ShutdownFailureJob {},
                crate::JobSpec {
                    queue_name: has_queue.then(|| "shutdown_failure_queue".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let job_id = *job.id();
        safe_query(format!("CREATE FUNCTION {schema}.reject_failure() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION USING ERRCODE='40001', MESSAGE='injected failure persistence'; END $$"))
            .execute(&pg_pool).await.unwrap();
        safe_query(format!("CREATE TRIGGER reject_failure BEFORE UPDATE ON {schema}._private_jobs FOR EACH ROW WHEN (OLD.locked_by IS NOT NULL AND NEW.locked_by IS NULL) EXECUTE FUNCTION {schema}.reject_failure()"))
            .execute(&pg_pool).await.unwrap();

        let runner = worker.clone();
        let run = tokio::spawn(async move {
            if run_once {
                runner.run_once().await
            } else {
                runner.run().await
            }
        });
        tokio::time::timeout(Duration::from_secs(5), gate.started.notified())
            .await
            .expect("handler started");
        worker.request_shutdown();
        // Wait for the shutdown listener to close the channel while the handler
        // is still running in its grace period, then finish the handler.
        tokio::time::timeout(
            Duration::from_secs(5),
            worker.failure_batcher.as_ref().unwrap().await_shutdown(),
        )
        .await
        .expect("batcher shut down");
        gate.finish.notify_one();
        let error = tokio::time::timeout(Duration::from_secs(5), run)
            .await
            .expect("worker shutdown finished")
            .expect("worker task completed")
            .expect_err("worker must report the failed fallback failure");
        let WorkerRuntimeError::ProcessJob(error) = error else {
            panic!("unexpected runtime error: {error:?}");
        };
        let error = std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<ReleaseJobError>()
            .expect("release error in runtime source chain");
        assert!(error.to_string().contains(&format!("job '{job_id}'")));
        let source = std::error::Error::source(error)
            .unwrap()
            .downcast_ref::<GraphileWorkerError>()
            .expect("original query error in source chain");
        let GraphileWorkerError::SqlError(source) = source else {
            panic!("expected database error");
        };
        assert_eq!(source.code(), Some("40001"));
        assert!(source.to_string().contains("injected failure persistence"));
        assert_eq!(failed.load(Ordering::SeqCst), 0);
        let remaining: (i16, Option<String>, bool) = safe_query_as(format!(
            "SELECT attempts,locked_by,locked_at IS NOT NULL FROM {schema}._private_jobs WHERE id=$1"
        )).bind(job_id).fetch_one(&pg_pool).await.unwrap();
        assert_eq!(remaining, (1, Some(worker.worker_id().clone()), true));
        if has_queue {
            let queue: (Option<String>, bool) = safe_query_as(format!(
                "SELECT locked_by,locked_at IS NOT NULL FROM {schema}._private_job_queues"
            ))
            .fetch_one(&pg_pool)
            .await
            .unwrap();
            assert_eq!(queue, (Some(worker.worker_id().clone()), true));
        }
        drop(worker);
        drop_schema(&pg_pool, &schema).await;
    }
    pg_pool.close().await;
}

/// A skipped stale request cannot emit a hook or pulse its still-locked queue.
#[tokio::test]
async fn stale_failure_in_mixed_batch_and_closed_fallback_is_silent() {
    let Some(pool) = database_pool() else {
        return;
    };
    let schema = setup_schema(&pool, "stale_failure").await;
    let utils = crate::worker_utils::client::WorkerUtils::new(pool.clone(), schema.clone());
    for name in ["stale", "current"] {
        utils
            .add_raw_job(
                "mixed_failure",
                serde_json::json!({}),
                crate::JobSpec {
                    queue_name: Some(name.into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
    }
    let tasks = graphile_worker_queries::task_identifiers::get_tasks_details(
        &pool,
        &schema,
        vec!["mixed_failure".into()],
    )
    .await
    .unwrap();
    let jobs = graphile_worker_queries::batch_get_jobs::batch_get_jobs(
        &pool,
        &tasks,
        &schema,
        "worker",
        &[],
        2,
        None,
    )
    .await
    .unwrap();
    assert_eq!(jobs.len(), 2);
    safe_query(format!(
        "UPDATE {schema}._private_jobs SET locked_at = locked_at + interval '1 second' WHERE id = $1"
    ))
    .bind(jobs[0].id())
    .execute(&pool)
    .await
    .unwrap();
    let failed = Arc::new(AtomicUsize::new(0));
    let wakeup = Arc::new(crate::queue_wakeup::QueueWakeup::default());
    let (stop, shutdown) = tokio::sync::oneshot::channel();
    let batcher = FailureBatcher::new(
        Duration::from_secs(60),
        pool.clone(),
        schema.clone(),
        "worker".into(),
        failure_hooks(failed.clone()),
        async move { shutdown.await.unwrap() }.boxed().shared(),
        wakeup.clone(),
    );
    let request = |index: usize| FailureRequest {
        job: Arc::new(jobs[index].clone()),
        error: "handler failed".into(),
        will_retry: true,
    };
    batcher.fail(request(0)).await.unwrap();
    batcher.fail(request(1)).await.unwrap();
    stop.send(()).unwrap();
    tokio::time::timeout(Duration::from_secs(5), batcher.await_shutdown())
        .await
        .unwrap();
    assert_eq!(failed.load(Ordering::SeqCst), 1);
    assert_eq!(wakeup.next().now_or_never(), Some(1));
    batcher.fail(request(0)).await.unwrap();
    assert_eq!(failed.load(Ordering::SeqCst), 1);
    assert!(wakeup.next().now_or_never().is_none());
    drop_schema(&pool, &schema).await;
    pool.close().await;
}

/// A rejected batch falls back per job, emitting hooks and unlocking only persisted failures.
#[tokio::test]
async fn failure_batch_fallback_preserves_partial_persistence() {
    let Some(pg_pool) = database_pool() else {
        return;
    };
    for has_queue in [false, true] {
        let schema = setup_schema(&pg_pool, "failure_partial").await;
        let utils = crate::worker_utils::client::WorkerUtils::new(pg_pool.clone(), schema.clone());
        for poison in [true, false] {
            utils
                .add_raw_job(
                    "failure_partial_job",
                    serde_json::json!({"poison": poison}),
                    crate::JobSpec {
                        queue_name: has_queue.then(|| format!("failure_partial_{poison}")),
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
        }
        let tasks = graphile_worker_queries::task_identifiers::get_tasks_details(
            &pg_pool,
            &schema,
            vec!["failure_partial_job".into()],
        )
        .await
        .unwrap();
        let jobs = graphile_worker_queries::batch_get_jobs::batch_get_jobs(
            &pg_pool,
            &tasks,
            &schema,
            "worker",
            &[],
            2,
            None,
        )
        .await
        .unwrap();
        assert_eq!(jobs.len(), 2);
        assert!(jobs.iter().all(|job| *job.attempts() == 1));
        safe_query(format!("CREATE SEQUENCE {schema}.rejected_updates"))
            .execute(&pg_pool)
            .await
            .unwrap();
        safe_query(format!("CREATE FUNCTION {schema}.reject_failure() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN PERFORM nextval('{schema}.rejected_updates'); RAISE EXCEPTION USING ERRCODE='40001', MESSAGE='injected partial failure'; END $$"))
            .execute(&pg_pool).await.unwrap();
        safe_query(format!("CREATE TRIGGER reject_failure BEFORE UPDATE ON {schema}._private_jobs FOR EACH ROW WHEN (OLD.payload::jsonb->>'poison'='true' AND NEW.locked_by IS NULL) EXECUTE FUNCTION {schema}.reject_failure()"))
            .execute(&pg_pool).await.unwrap();
        let failed = Arc::new(AtomicUsize::new(0));
        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
        let wakeup = Arc::new(crate::queue_wakeup::QueueWakeup::default());
        let batcher = FailureBatcher::new(
            Duration::from_secs(60),
            pg_pool.clone(),
            schema.clone(),
            "worker".into(),
            failure_hooks(failed.clone()),
            async move {
                let _ = shutdown_rx.await;
            }
            .boxed()
            .shared(),
            wakeup.clone(),
        );
        for job in &jobs {
            batcher
                .fail(FailureRequest {
                    job: Arc::new(job.clone()),
                    error: "handler failed".into(),
                    will_retry: true,
                })
                .await
                .expect("open channel accepts failure requests");
        }
        assert_eq!(failed.load(Ordering::SeqCst), 0);
        assert!(wakeup.next().now_or_never().is_none());
        shutdown_tx.send(()).unwrap();
        tokio::time::timeout(Duration::from_secs(5), batcher.await_shutdown())
            .await
            .expect("asynchronous batch and single-job fallback drain");
        assert_eq!(wakeup.next().now_or_never(), has_queue.then_some(1));
        let rejected: (i64,) =
            safe_query_as(format!("SELECT last_value FROM {schema}.rejected_updates"))
                .fetch_one(&pg_pool)
                .await
                .unwrap();
        assert_eq!(
            rejected.0, 2,
            "both the batch and the poisoned single-job retry must fail"
        );
        assert_eq!(
            failed.load(Ordering::SeqCst),
            1,
            "only persisted failure emits a hook"
        );
        for job in &jobs {
            let persisted = job.payload()["poison"] == false;
            let row: (Option<String>, Option<String>, bool) = safe_query_as(format!(
                "SELECT last_error,locked_by,locked_at IS NOT NULL FROM {schema}._private_jobs WHERE id=$1"
            )).bind(job.id()).fetch_one(&pg_pool).await.unwrap();
            assert_eq!(
                row,
                if persisted {
                    (Some("handler failed".into()), None, false)
                } else {
                    (None, Some("worker".into()), true)
                }
            );
            if let Some(queue_id) = job.job_queue_id() {
                let queue: (Option<String>, bool) = safe_query_as(format!(
                    "SELECT locked_by,locked_at IS NOT NULL FROM {schema}._private_job_queues WHERE id=$1"
                )).bind(queue_id).fetch_one(&pg_pool).await.unwrap();
                assert_eq!(
                    queue,
                    if persisted {
                        (None, false)
                    } else {
                        (Some("worker".into()), true)
                    }
                );
            }
        }
        drop_schema(&pg_pool, &schema).await;
    }
    pg_pool.close().await;
}

/// A failed named completion group must not wake fetchers just because the
/// independent unnamed group commits. A later acknowledged fallback may wake.
#[tokio::test]
async fn partial_completion_only_wakes_after_named_persistence() {
    let Some(pg_pool) = database_pool() else {
        return;
    };
    let schema = setup_schema(&pg_pool, "completion_partial").await;
    let utils = crate::worker_utils::client::WorkerUtils::new(pg_pool.clone(), schema.clone());
    let mut jobs = Vec::new();
    for has_queue in [true, false] {
        jobs.push(
            utils
                .add_raw_job(
                    "completion_partial",
                    serde_json::json!({}),
                    crate::JobSpec {
                        queue_name: has_queue.then(|| "serial".into()),
                        ..Default::default()
                    },
                )
                .await
                .unwrap(),
        );
    }
    safe_query(format!(
        "UPDATE {schema}._private_jobs SET locked_by='worker', locked_at=now(), attempts=1"
    ))
    .execute(&pg_pool)
    .await
    .unwrap();
    safe_query(format!(
        "UPDATE {schema}._private_job_queues SET locked_by='worker', locked_at=now()"
    ))
    .execute(&pg_pool)
    .await
    .unwrap();
    safe_query(format!("CREATE FUNCTION {schema}.reject_completion() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION USING ERRCODE='40001', MESSAGE='injected named completion'; END $$"))
        .execute(&pg_pool).await.unwrap();
    safe_query(format!("CREATE TRIGGER reject_completion BEFORE DELETE ON {schema}._private_jobs FOR EACH ROW WHEN (OLD.job_queue_id IS NOT NULL) EXECUTE FUNCTION {schema}.reject_completion()"))
        .execute(&pg_pool).await.unwrap();
    let completed = Arc::new(AtomicUsize::new(0));
    let wakeup = Arc::new(crate::queue_wakeup::QueueWakeup::default());
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let batcher = CompletionBatcher::new(
        Duration::from_secs(60),
        pg_pool.clone(),
        schema.clone(),
        "worker".into(),
        completion_hooks(completed.clone()),
        async move {
            let _ = shutdown_rx.await;
        }
        .boxed()
        .shared(),
        wakeup.clone(),
    );
    for job in &jobs {
        batcher
            .complete(CompletionRequest {
                job_id: *job.id(),
                has_queue: job.job_queue_id().is_some(),
                job: Arc::new(job.clone()),
                duration: Duration::ZERO,
            })
            .await
            .unwrap();
    }
    assert!(
        wakeup.next().now_or_never().is_none(),
        "enqueueing is not persistence"
    );
    shutdown_tx.send(()).unwrap();
    tokio::time::timeout(Duration::from_secs(5), batcher.await_shutdown())
        .await
        .unwrap();
    assert_eq!(completed.load(Ordering::SeqCst), 1);
    assert!(
        wakeup.next().now_or_never().is_none(),
        "named group rolled back"
    );
    let remaining: (i64, String, i16) = safe_query_as(format!(
        "SELECT id,locked_by,attempts FROM {schema}._private_jobs"
    ))
    .fetch_one(&pg_pool)
    .await
    .unwrap();
    assert_eq!(remaining, (*jobs[0].id(), "worker".into(), 1));
    safe_query(format!(
        "DROP TRIGGER reject_completion ON {schema}._private_jobs"
    ))
    .execute(&pg_pool)
    .await
    .unwrap();
    batcher
        .complete(CompletionRequest {
            job_id: *jobs[0].id(),
            has_queue: true,
            job: Arc::new(jobs.remove(0)),
            duration: Duration::ZERO,
        })
        .await
        .unwrap();
    assert_eq!(wakeup.next().now_or_never(), Some(1));
    assert_eq!(completed.load(Ordering::SeqCst), 2);
    let queue: (bool, bool) = safe_query_as(format!(
        "SELECT locked_by IS NULL,locked_at IS NULL FROM {schema}._private_job_queues"
    ))
    .fetch_one(&pg_pool)
    .await
    .unwrap();
    assert_eq!(queue, (true, true));
    drop_schema(&pg_pool, &schema).await;
    pg_pool.close().await;
}

/// Simulate a connection failure after PostgreSQL commits a real failure batch.
#[derive(Debug)]
struct LostBatchReply(graphile_worker_database::Database);

impl graphile_worker_database::DbExecutor for LostBatchReply {
    fn execute<'a>(
        &'a self,
        sql: &'a str,
        params: graphile_worker_database::DbParams,
    ) -> graphile_worker_database::BoxFuture<'a, Result<u64, graphile_worker_database::DbError>>
    {
        self.0.execute(sql, params)
    }

    fn fetch_all<'a>(
        &'a self,
        sql: &'a str,
        params: graphile_worker_database::DbParams,
    ) -> graphile_worker_database::BoxFuture<
        'a,
        Result<Vec<graphile_worker_database::DbRow>, graphile_worker_database::DbError>,
    > {
        Box::pin(async move {
            let rows = self.0.fetch_all(sql, params).await?;
            if sql.contains("UPDATE") {
                return Err(graphile_worker_database::DbError::new(
                    "lost commit response",
                ));
            }
            Ok(rows)
        })
    }
}

impl graphile_worker_database::DatabaseDriver for LostBatchReply {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn begin(
        &self,
    ) -> graphile_worker_database::BoxFuture<
        '_,
        Result<graphile_worker_database::DbTransaction, graphile_worker_database::DbError>,
    > {
        Box::pin(self.0.begin())
    }

    fn listen<'a>(
        &'a self,
        channel: &'a str,
    ) -> graphile_worker_database::BoxFuture<
        'a,
        Result<
            Option<graphile_worker_database::NotificationStream>,
            graphile_worker_database::DbError,
        >,
    > {
        Box::pin(self.0.listen(channel))
    }
}

#[tokio::test]
async fn lost_failure_reply_confirms_only_the_original_commit() {
    let Some(pool) = database_pool() else { return };
    let schema = setup_schema(&pool, "lost_failure").await;
    let utils = crate::worker_utils::client::WorkerUtils::new(pool.clone(), schema.clone());
    utils
        .add_raw_job(
            "lost_failure",
            serde_json::json!({}),
            crate::JobSpec {
                queue_name: Some("named".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let tasks = graphile_worker_queries::task_identifiers::get_tasks_details(
        &pool,
        &schema,
        vec!["lost_failure".into()],
    )
    .await
    .unwrap();
    let job = Arc::new(
        graphile_worker_queries::get_job::get_job(&pool, &tasks, &schema, "worker", &[], None)
            .await
            .unwrap()
            .unwrap(),
    );
    let database = graphile_worker_database::Database::new(LostBatchReply((&pool).into()));
    let failed = Arc::new(AtomicUsize::new(0));
    let wakeup = Arc::new(crate::queue_wakeup::QueueWakeup::default());
    for first in [true, false] {
        let (stop, shutdown) = tokio::sync::oneshot::channel();
        let batcher = FailureBatcher::new(
            Duration::from_secs(60),
            database.clone(),
            schema.clone(),
            "worker".into(),
            failure_hooks(failed.clone()),
            async move { shutdown.await.unwrap() }.boxed().shared(),
            wakeup.clone(),
        );
        batcher
            .fail(FailureRequest {
                job: job.clone(),
                error: "identical failure".into(),
                will_retry: true,
            })
            .await
            .unwrap();
        stop.send(()).unwrap();
        tokio::time::timeout(Duration::from_secs(5), batcher.await_shutdown())
            .await
            .unwrap();
        assert_eq!(failed.load(Ordering::SeqCst), 1);
        assert_eq!(wakeup.next().now_or_never(), first.then_some(1));
    }
    drop_schema(&pool, &schema).await;
    pool.close().await;
}
