//! Fault-injection tests for retaining claims across failed or cancelled returns.
use std::any::Any;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use graphile_worker_database::{
    BoxFuture, DatabaseDriver, DbError, DbExecutor, DbParams, DbRow, DbTransaction,
    NotificationStream,
};
use graphile_worker_job::Job;

use super::*;

#[derive(Debug, Default)]
struct ReturnDriver {
    fail: AtomicBool,
    first_error: Option<&'static str>,
    block: AtomicBool,
    calls: AtomicUsize,
    fetch_calls: AtomicUsize,
    allow_fetch: AtomicBool,
}

#[derive(Debug)]
struct TestDriver(Arc<ReturnDriver>);

impl DbExecutor for TestDriver {
    /// Injects failures or a pending response only for the job-return SQL.
    fn execute<'a>(
        &'a self,
        sql: &'a str,
        _params: DbParams,
    ) -> BoxFuture<'a, Result<u64, DbError>> {
        Box::pin(async move {
            assert!(sql.contains("_private_return_jobs"));
            let call = self.0.calls.fetch_add(1, Ordering::SeqCst);
            if let (0, Some(code)) = (call, self.0.first_error) {
                return Err(DbError::with_code("injected first return failure", code));
            }
            if self.0.block.load(Ordering::SeqCst) {
                std::future::pending::<()>().await;
            }
            if self.0.fail.load(Ordering::SeqCst) {
                return Err(DbError::new("injected return failure"));
            }
            Ok(1)
        })
    }

    /// Fails if a return unexpectedly starts fetching jobs.
    fn fetch_all<'a>(
        &'a self,
        _sql: &'a str,
        _params: DbParams,
    ) -> BoxFuture<'a, Result<Vec<DbRow>, DbError>> {
        Box::pin(async move {
            assert!(
                self.0.allow_fetch.load(Ordering::SeqCst),
                "unexpected fetch"
            );
            self.0.fetch_calls.fetch_add(1, Ordering::SeqCst);
            Ok(Vec::new())
        })
    }
}

impl DatabaseDriver for TestDriver {
    /// Exposes the driver wrapper through the database trait contract.
    fn as_any(&self) -> &dyn Any {
        self
    }

    /// Fails if the return path unexpectedly starts a client transaction.
    fn begin(&self) -> BoxFuture<'_, Result<DbTransaction, DbError>> {
        Box::pin(async { panic!("unexpected transaction") })
    }

    /// Fails if these isolated return scenarios start a notification listener.
    fn listen<'a>(
        &'a self,
        _channel: &'a str,
    ) -> BoxFuture<'a, Result<Option<NotificationStream>, DbError>> {
        Box::pin(async { panic!("unexpected listener") })
    }
}

/// Supplies inert queue configuration for fault-injection scenarios.
fn queue_params(driver: Arc<ReturnDriver>) -> LocalQueueParams {
    static NEXT_WORKER: AtomicUsize = AtomicUsize::new(0);
    let (job_signal_sender, _rx) = runtime::channel(1);
    LocalQueueParams {
        config: LocalQueueConfig::default(),
        database: Database::new(TestDriver(driver)),
        schema: "graphile_worker".into(),
        worker_id: format!(
            "return-test-{}",
            NEXT_WORKER.fetch_add(1, Ordering::Relaxed)
        ),
        task_details: Default::default(),
        poll_interval: Duration::from_secs(1),
        continuous: true,
        shutdown_signal: None,
        hooks: Arc::new(HookRegistry::default()),
        job_signal_sender,
        use_local_time: false,
    }
}

/// Seeds a claimed job without starting unrelated fetch or timer tasks.
async fn queue_with_claim(driver: Arc<ReturnDriver>) -> LocalQueue {
    let queue: LocalQueue = queue_params(driver).into();
    *queue.0.mode.write().await = LocalQueueMode::Waiting;
    queue
        .0
        .job_queue
        .lock()
        .await
        .push_back(Job::builder().id(1).build());
    queue
}

/// The TTL loop selects a delay even with pooled SQL retries disabled.
#[tokio::test(start_paused = true)]
async fn ttl_return_backs_off_by_database_error() {
    for (code, min_ms, max_ms) in [
        ("40001", 25, 76),
        ("57P03", 1500, 4501),
        ("55P03", 25, 76),
        ("57P01", 1500, 4501),
        ("53300", 1500, 4501),
        ("42601", 100, 201),
    ] {
        let driver = Arc::new(ReturnDriver {
            first_error: Some(code),
            ..Default::default()
        });
        let queue = queue_with_claim(driver.clone()).await;
        let start = tokio::time::Instant::now();
        queue.set_mode_ttl_expired().await;
        let elapsed = start.elapsed();
        assert!(
            (Duration::from_millis(min_ms)..=Duration::from_millis(max_ms)).contains(&elapsed),
            "{code} took {elapsed:?}"
        );
        assert_eq!(driver.calls.load(Ordering::SeqCst), 2);
        assert!(queue.0.pending_returns.lock().await.jobs.is_empty());
        assert!(queue.0.claims.try_fetch().is_some());
        queue.release().await.unwrap();
        assert_eq!(driver.calls.load(Ordering::SeqCst), 2);
    }
}

/// Exhausts the real retry policy under virtual time, then retries through shutdown.
#[tokio::test(start_paused = true)]
async fn ttl_failure_retains_claims_for_release() {
    let driver = Arc::new(ReturnDriver::default());
    driver.fail.store(true, Ordering::SeqCst);
    let queue = queue_with_claim(driver.clone()).await;
    queue.set_mode_ttl_expired().await;
    assert_eq!(driver.calls.load(Ordering::SeqCst), 20);
    assert_eq!(queue.0.pending_returns.lock().await.jobs.len(), 1);
    assert!(
        queue.get_job(&[]).await.is_none(),
        "uncertain returns must not reach handlers"
    );
    assert_eq!(*queue.0.mode.read().await, LocalQueueMode::TtlExpired);
    driver.fail.store(false, Ordering::SeqCst);
    queue.release().await.unwrap();
    assert_eq!(driver.calls.load(Ordering::SeqCst), 21);
    assert!(queue.0.job_queue.lock().await.is_empty());
    assert!(queue.0.pending_returns.lock().await.jobs.is_empty());
}

/// Cancelling a TTL return must leave its claims available to awaited shutdown.
#[tokio::test]
async fn cancelled_ttl_return_retains_claims() {
    let driver = Arc::new(ReturnDriver::default());
    driver.block.store(true, Ordering::SeqCst);
    let queue = queue_with_claim(driver.clone()).await;
    {
        let ttl = queue.set_mode_ttl_expired();
        futures::pin_mut!(ttl);
        assert!(futures::poll!(ttl.as_mut()).is_pending());
    }
    assert_eq!(queue.0.pending_returns.lock().await.jobs.len(), 1);
    driver.block.store(false, Ordering::SeqCst);
    queue.release().await.unwrap();
    assert_eq!(driver.calls.load(Ordering::SeqCst), 2);
    assert!(queue.0.job_queue.lock().await.is_empty());
    assert!(queue.0.pending_returns.lock().await.jobs.is_empty());
}

/// Cancelling a release caller must permit the next caller to finish its return.
#[tokio::test]
async fn cancelled_release_retains_claims() {
    let driver = Arc::new(ReturnDriver::default());
    driver.block.store(true, Ordering::SeqCst);
    let queue = queue_with_claim(driver.clone()).await;
    {
        let release = queue.release();
        futures::pin_mut!(release);
        assert!(futures::poll!(release.as_mut()).is_pending());
    }
    assert_eq!(queue.0.pending_returns.lock().await.jobs.len(), 1);
    driver.block.store(false, Ordering::SeqCst);
    queue.release().await.unwrap();
    assert_eq!(driver.calls.load(Ordering::SeqCst), 2);
    assert!(queue.0.job_queue.lock().await.is_empty());
    assert!(queue.0.pending_returns.lock().await.jobs.is_empty());
}

/// A consumer waiting behind a return must recheck the terminal shutdown mode.
#[tokio::test]
async fn waiting_consumer_does_not_take_claim_after_release() {
    let driver = Arc::new(ReturnDriver::default());
    let queue = queue_with_claim(driver.clone()).await;
    let cache = queue.0.job_queue.lock().await;
    let mut consumer = Box::pin(queue.get_job(&[]));
    assert!(futures::poll!(consumer.as_mut()).is_pending());
    let mut release = Box::pin(queue.release());
    assert!(futures::poll!(release.as_mut()).is_pending());
    drop(cache);
    assert!(consumer.await.is_none());
    release.await.unwrap();
    assert_eq!(driver.calls.load(Ordering::SeqCst), 1);
}

/// Shutdown retains an interrupted TTL return and any jobs added by an in-flight fetch.
#[tokio::test]
async fn release_returns_ttl_backlog_and_in_flight_fetch() {
    let driver = Arc::new(ReturnDriver::default());
    driver.block.store(true, Ordering::SeqCst);
    let queue = queue_with_claim(driver.clone()).await;
    let ttl_queue = queue.clone();
    queue
        .0
        .ttl_timer_task
        .replace_abort(runtime::spawn(async move {
            ttl_queue.set_mode_ttl_expired().await;
        }));
    tokio::time::timeout(Duration::from_secs(2), async {
        while driver.calls.load(Ordering::SeqCst) == 0 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("TTL did not start its return");
    queue.0.run_complete.store(false, Ordering::Release);
    let fetch_queue = queue.clone();
    let fetch = runtime::spawn(async move {
        fetch_queue
            .received_jobs(vec![Job::builder().id(2).build()], false)
            .await;
        fetch_queue.0.run_complete.store(true, Ordering::Release);
        fetch_queue.0.run_complete_notify.notify_waiters();
    });
    driver.block.store(false, Ordering::SeqCst);
    tokio::time::timeout(Duration::from_secs(2), queue.release())
        .await
        .expect("release must unblock the fetch before waiting for it")
        .unwrap();
    fetch.await.unwrap();
    assert_eq!(driver.calls.load(Ordering::SeqCst), 2);
    assert!(queue.0.job_queue.lock().await.is_empty());
    assert!(queue.0.pending_returns.lock().await.jobs.is_empty());
}

/// The public conversion builds an unstarted queue whose release must finish.
#[tokio::test]
async fn unstarted_queue_release_does_not_wait_for_a_fetch_loop() {
    let driver = Arc::new(ReturnDriver::default());
    let queue: LocalQueue = queue_params(driver.clone()).into();
    tokio::time::timeout(Duration::from_secs(1), queue.release())
        .await
        .expect("an unstarted queue has no fetch loop to await")
        .unwrap();
    assert_eq!(driver.calls.load(Ordering::SeqCst), 0);
}

/// An uncertain response blocks batch and direct reclaims across sibling queues.
#[tokio::test(start_paused = true)]
async fn uncertain_return_blocks_same_worker_reclaims_until_acknowledged() {
    let driver = Arc::new(ReturnDriver::default());
    driver.fail.store(true, Ordering::SeqCst);
    driver.allow_fetch.store(true, Ordering::SeqCst);
    let queue = queue_with_claim(driver.clone()).await;
    let mut sibling_params = queue_params(driver.clone());
    sibling_params.worker_id = queue.0.worker_id.clone();
    let sibling: LocalQueue = sibling_params.into();
    *sibling.0.mode.write().await = LocalQueueMode::Polling;
    let independent: LocalQueue = queue_params(driver.clone()).into();
    {
        let mut ttl = Box::pin(queue.set_mode_ttl_expired());
        assert!(futures::poll!(ttl.as_mut()).is_pending());
        assert_eq!(driver.calls.load(Ordering::SeqCst), 1);
        // A transport error is indistinguishable from a committed return whose
        // response was lost. Neither sibling fetch path may reclaim that job.
        sibling.fetch().await;
        assert!(sibling.get_job(&["flag".into()]).await.is_none());
        assert_eq!(driver.fetch_calls.load(Ordering::SeqCst), 0);
        assert!(queue.get_job(&[]).await.is_none());
        assert_eq!(*queue.0.mode.read().await, LocalQueueMode::TtlExpired);
        assert!(independent.get_job(&["flag".into()]).await.is_none());
        assert_eq!(driver.fetch_calls.load(Ordering::SeqCst), 1);
    }
    // Cancelling the caller does not reopen the gate while claims remain pending.
    sibling.fetch().await;
    assert_eq!(driver.fetch_calls.load(Ordering::SeqCst), 1);
    driver.fail.store(false, Ordering::SeqCst);
    queue.release().await.unwrap();
    sibling.fetch().await;
    assert_eq!(driver.fetch_calls.load(Ordering::SeqCst), 2);
    assert_eq!(driver.calls.load(Ordering::SeqCst), 2);
}

/// Multiple uncertain returns do not prevent sequential shutdown from draining them.
#[tokio::test]
async fn sibling_pending_returns_can_finish_in_either_order() {
    let driver = Arc::new(ReturnDriver::default());
    driver.block.store(true, Ordering::SeqCst);
    let first = queue_with_claim(driver.clone()).await;
    let mut params = queue_params(driver.clone());
    params.worker_id = first.0.worker_id.clone();
    let second: LocalQueue = params.into();
    *second.0.mode.write().await = LocalQueueMode::Waiting;
    second
        .0
        .job_queue
        .lock()
        .await
        .push_back(Job::builder().id(2).build());
    for queue in [&second, &first] {
        let mut ttl = Box::pin(queue.set_mode_ttl_expired());
        assert!(futures::poll!(ttl.as_mut()).is_pending());
    }
    driver.block.store(false, Ordering::SeqCst);
    first.release().await.unwrap();
    assert!(first.0.claims.try_fetch().is_none());
    second.release().await.unwrap();
    assert!(first.0.claims.try_fetch().is_some());
    assert_eq!(driver.calls.load(Ordering::SeqCst), 4);
}

/// A successful TTL return permits demand to resume polling after acknowledgement.
#[tokio::test]
async fn acknowledged_ttl_return_allows_polling() {
    let driver = Arc::new(ReturnDriver::default());
    let queue = queue_with_claim(driver.clone()).await;
    queue.set_mode_ttl_expired().await;
    assert!(queue.get_job(&[]).await.is_none());
    assert_eq!(*queue.0.mode.read().await, LocalQueueMode::Polling);
    assert!(queue.0.claims.try_fetch().is_some());
    assert_eq!(driver.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn cache_waiter_observes_shutdown_before_removing_the_claim() {
    use futures::{channel::oneshot, FutureExt};

    let driver = Arc::new(ReturnDriver::default());
    let (shutdown, receiver) = oneshot::channel::<()>();
    let queue: LocalQueue = LocalQueueParams {
        shutdown_signal: Some(receiver.map(|_| ()).boxed().shared()),
        ..queue_params(driver.clone())
    }
    .into();
    *queue.0.mode.write().await = LocalQueueMode::Waiting;
    let mut cache = queue.0.job_queue.lock().await;
    cache.push_back(Job::builder().id(1).build());

    let claim = queue.get_job(&[]);
    futures::pin_mut!(claim);
    assert!(futures::poll!(claim.as_mut()).is_pending());
    shutdown.send(()).unwrap();
    drop(cache);

    assert!(claim.await.is_none());
    assert_eq!(queue.0.job_queue.lock().await.len(), 1);
    queue.release().await.unwrap();
    assert_eq!(driver.calls.load(Ordering::SeqCst), 1);
}

/// Shutdown cancels the long restart timer and takes over the pending return.
#[tokio::test(start_paused = true)]
async fn release_interrupts_ttl_restart_delay() {
    let driver = Arc::new(ReturnDriver {
        first_error: Some("57P03"),
        ..Default::default()
    });
    let queue = queue_with_claim(driver.clone()).await;
    let ttl = queue.clone();
    queue
        .0
        .ttl_timer_task
        .replace_abort(runtime::spawn(async move {
            ttl.set_mode_ttl_expired().await;
        }));
    tokio::time::timeout(Duration::from_secs(1), async {
        while driver.calls.load(Ordering::SeqCst) == 0 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .expect("TTL return did not start");
    assert_eq!(driver.calls.load(Ordering::SeqCst), 1);
    assert!(queue.0.claims.try_fetch().is_none());
    tokio::time::timeout(Duration::from_secs(1), queue.release())
        .await
        .expect("shutdown must not wait for the restart backoff")
        .unwrap();
    tokio::time::advance(Duration::from_secs(5)).await;
    assert_eq!(driver.calls.load(Ordering::SeqCst), 2);
    assert!(queue.0.claims.try_fetch().is_some());
}

/// Release keeps its existing bound even if PostgreSQL is starting up.
#[tokio::test(start_paused = true)]
async fn release_keeps_its_shorter_retry_schedule() {
    let driver = Arc::new(ReturnDriver {
        first_error: Some("57P03"),
        ..Default::default()
    });
    let queue = queue_with_claim(driver.clone()).await;
    let start = tokio::time::Instant::now();
    queue.release().await.unwrap();
    assert!((Duration::from_millis(100)..=Duration::from_millis(201)).contains(&start.elapsed()));
    assert_eq!(driver.calls.load(Ordering::SeqCst), 2);
}
