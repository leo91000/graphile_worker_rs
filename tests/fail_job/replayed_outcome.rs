use graphile_worker::sql::{
    fail_job::{
        batch::{fail_jobs, FailedJob},
        single::fail_job,
    },
    get_job::get_job,
    task_identifiers::get_tasks_details,
};
use graphile_worker::{Job, JobSpec};
use serde_json::json;
use time::{Duration, OffsetDateTime};

use crate::helpers::{with_test_db, TestDatabase};

async fn persist_failure(db: &TestDatabase, job: &Job, batched: bool, error: &str) {
    if batched {
        fail_jobs(
            &db.database,
            &[FailedJob { job, error }],
            "graphile_worker",
            "same-worker",
        )
        .await
        .unwrap();
    } else {
        fail_job(
            &db.database,
            job,
            "graphile_worker",
            "same-worker",
            error,
            Some(json!([error])),
        )
        .await
        .unwrap();
    }
}

async fn check_replayed_failure(batched: bool, named: bool, retire: bool) {
    with_test_db(move |db| async move {
        db.worker_utils().migrate().await.unwrap();
        let spec = JobSpec {
            queue_name: named.then(|| "serialized".into()),
            job_key: retire.then(|| "replaceable".into()),
            max_attempts: Some(3),
            ..Default::default()
        };
        db.add_job("replayed_failure", json!({}), spec.clone())
            .await;
        let tasks = get_tasks_details(
            &db.database,
            "graphile_worker",
            vec!["replayed_failure".into()],
        )
        .await
        .unwrap();
        let now = OffsetDateTime::now_utc() + Duration::minutes(1);
        let claim = || {
            get_job(
                &db.database,
                &tasks,
                "graphile_worker",
                "same-worker",
                &[],
                Some(now),
            )
        };
        let first = claim().await.unwrap().unwrap();
        persist_failure(&db, &first, batched, "first attempt").await;
        let second = claim().await.unwrap().unwrap();
        assert_eq!(first.id(), second.id());
        assert_eq!(first.locked_at(), second.locked_at());
        assert_eq!((*first.attempts(), *second.attempts()), (1, 2));

        persist_failure(&db, &first, batched, "stale failure").await;
        let jobs = db.get_jobs().await;
        assert_eq!(jobs[0].locked_by.as_deref(), Some("same-worker"));
        assert_eq!(jobs[0].last_error.as_deref(), Some("first attempt"));
        assert_eq!(jobs[0].run_at, *second.run_at());
        if !batched {
            assert_eq!(jobs[0].payload, json!(["first attempt"]));
        }
        let queues = db.get_job_queues().await;
        if named {
            assert_eq!(queues[0].locked_by.as_deref(), Some("same-worker"));
        }

        if retire {
            db.add_job("replayed_failure", json!({"replacement": true}), spec)
                .await;
            persist_failure(&db, &first, batched, "stale failure after retirement").await;
            let jobs = db.get_jobs().await;
            let retired = jobs.iter().find(|job| job.id == *second.id()).unwrap();
            assert_eq!(retired.attempts, 3);
            assert_eq!(retired.run_at, *second.run_at());
            assert_eq!(retired.locked_by.as_deref(), Some("same-worker"));
            if named {
                assert_eq!(
                    db.get_job_queues().await[0].locked_by.as_deref(),
                    Some("same-worker")
                );
            }
        }

        persist_failure(&db, &second, batched, "second attempt").await;
        let jobs = db.get_jobs().await;
        let row = jobs.iter().find(|job| job.id == *second.id()).unwrap();
        assert!(row.locked_by.is_none());
        assert_eq!(row.attempts, if retire { 3 } else { 2 });
        assert_eq!(row.last_error.as_deref(), Some("second attempt"));
        assert!(db
            .get_job_queues()
            .await
            .iter()
            .all(|queue| queue.locked_by.is_none()));
    })
    .await;
}

#[tokio::test]
async fn stale_direct_failure_preserves_next_attempt() {
    check_replayed_failure(false, false, false).await;
    check_replayed_failure(false, true, false).await;
}

#[tokio::test]
async fn stale_batch_failure_preserves_next_attempt() {
    check_replayed_failure(true, false, false).await;
    check_replayed_failure(true, true, false).await;
}

#[tokio::test]
async fn stale_failure_cannot_release_a_newer_retired_claim() {
    check_replayed_failure(false, true, true).await;
    check_replayed_failure(true, true, true).await;
}
