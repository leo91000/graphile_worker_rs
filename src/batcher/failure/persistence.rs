use graphile_worker_database::{Database, Schema};
use tracing::error;

use graphile_worker_queries::errors::Result;
use graphile_worker_queries::fail_job::batch::{fail_jobs_with_results, FailedJob};
use graphile_worker_queries::fail_job::single::fail_job_if_owned;

use super::FailureRequest;

pub(super) struct FailureBatchResult {
    persisted: Vec<bool>,
}

impl FailureBatchResult {
    pub(super) fn persisted(&self) -> &[bool] {
        &self.persisted
    }
}

/// Persists a batch, falling back per job and retaining each persistence outcome.
pub(super) async fn persist_failure_batch(
    batch: &[FailureRequest],
    database: &Database,
    schema: &Schema,
    worker_id: &str,
) -> FailureBatchResult {
    let failed_jobs: Vec<FailedJob<'_>> = batch
        .iter()
        .map(|req| FailedJob {
            job: req.job.as_ref(),
            error: &req.error,
        })
        .collect();

    match fail_jobs_with_results(database, &failed_jobs, schema, worker_id).await {
        Ok(persisted) => return FailureBatchResult { persisted },
        Err(error) => error!(?error, batch_size = batch.len(), "Failed to fail jobs"),
    }

    let mut persisted = Vec::with_capacity(batch.len());
    for req in batch {
        persisted.push(
            fail_job_direct(req, database, schema, worker_id)
                .await
                .unwrap_or(false),
        );
    }
    FailureBatchResult { persisted }
}

/// Persists one failure while preserving the original database error for callers.
pub(super) async fn fail_job_direct(
    req: &FailureRequest,
    database: &Database,
    schema: &Schema,
    worker_id: &str,
) -> Result<bool> {
    fail_job_if_owned(database, &req.job, schema, worker_id, &req.error, None)
        .await
        .inspect_err(|error| {
            error!(?error, job_id = ?req.job.id(), "Failed to fail job directly");
        })
}
