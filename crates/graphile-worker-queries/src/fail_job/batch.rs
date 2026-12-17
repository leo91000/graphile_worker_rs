use graphile_worker_database::{DbExecutorArg, DbParams, DbRow, DbValue, Schema};
use indoc::formatdoc;

use crate::errors::Result;
use graphile_worker_job::Job;

use super::shared::{failure_claim_guard, FailJobTables};

pub struct FailedJob<'a> {
    pub job: &'a Job,
    pub error: &'a str,
}

/// Persists failure outcomes for the claims still owned by this worker.
pub async fn fail_jobs(
    executor: impl DbExecutorArg,
    jobs: &[FailedJob<'_>],
    schema: impl Into<Schema>,
    worker_id: &str,
) -> Result<()> {
    fail_jobs_with_results(executor, jobs, schema, worker_id).await?;
    Ok(())
}

/// Returns one flag per request, in input order. Stale requests and duplicate
/// inputs that did not update a row have a false flag.
#[tracing::instrument(skip_all, err, fields(otel.kind="client", db.system="postgresql"))]
pub async fn fail_jobs_with_results(
    mut executor: impl DbExecutorArg,
    jobs: &[FailedJob<'_>],
    schema: impl Into<Schema>,
    worker_id: &str,
) -> Result<Vec<bool>> {
    if jobs.is_empty() {
        return Ok(Vec::new());
    }

    let tables = FailJobTables::new(&schema.into());
    let queue_release = if jobs.iter().any(|job| job.job.job_queue_id().is_some()) {
        formatdoc!(
            r#"
                , released AS (
                    UPDATE {queues} AS queues
                    SET locked_by = NULL, locked_at = NULL
                    FROM failed
                    WHERE queues.id = failed.job_queue_id AND queues.locked_by = $3::text
                )
            "#,
            queues = tables.job_queues,
        )
    } else {
        String::new()
    };
    // The same claim may already have been failed by another call. Confirm
    // this particular write by its unique receipt, never by its message.
    let receipt = format!("{:032x}", rand::random::<u128>());
    let claim_guard = failure_claim_guard("input.attempts", "NULLIF(input.claim_generation, -1)");
    let sql = formatdoc!(
        r#"
            WITH failed AS (
                UPDATE {jobs_table} AS jobs
                SET
                    last_error = input.error,
                    last_failure_receipt = $6::text || ':' || input.ordinal::text,
                    run_at = greatest(now(), jobs.run_at) + (exp(least(jobs.attempts, 10)) * interval '1 second'),
                    locked_by = NULL,
                    locked_at = NULL
                FROM unnest($1::bigint[], $2::text[], $4::int[], $5::bigint[])
                    WITH ORDINALITY AS input(id, error, attempts, claim_generation, ordinal)
                WHERE jobs.id = input.id
                    AND jobs.locked_by = $3::text
                    AND {claim_guard}
                RETURNING jobs.job_queue_id, input.ordinal
            )
            {queue_release}
            SELECT ordinal - 1 AS request_index FROM failed
        "#,
        jobs_table = tables.jobs,
    );

    match executor
        .fetch_all(&sql, batch_params(worker_id, jobs, &receipt))
        .await
    {
        Ok(rows) => persisted_requests(rows, jobs.len()),
        Err(error) => {
            // When the commit reply was lost, even one receipt proves that
            // the atomic statement committed. A fresh request has a new token.
            let check = formatdoc!(
                r#"
                    SELECT input.ordinal - 1 AS request_index
                    FROM unnest($1::bigint[]) WITH ORDINALITY AS input(id, ordinal)
                    JOIN {jobs_table} AS jobs ON jobs.id = input.id
                    WHERE jobs.last_failure_receipt = $2::text || ':' || input.ordinal::text
                "#,
                jobs_table = tables.jobs,
            );
            let params = vec![
                DbValue::I64Array(jobs.iter().map(|job| *job.job.id()).collect()),
                DbValue::Text(receipt),
            ];
            match executor.fetch_all(&check, params.into()).await {
                Ok(rows) if !rows.is_empty() => persisted_requests(rows, jobs.len()),
                _ => Err(error.into()),
            }
        }
    }
}

fn persisted_requests(rows: Vec<DbRow>, count: usize) -> Result<Vec<bool>> {
    let mut persisted = vec![false; count];
    for row in rows {
        let index: i64 = row.try_get("request_index")?;
        let flag = usize::try_from(index)
            .ok()
            .and_then(|index| persisted.get_mut(index))
            .ok_or_else(|| {
                graphile_worker_database::DbError::new("invalid failure batch request index")
            })?;
        *flag = true;
    }
    Ok(persisted)
}

fn batch_params(worker_id: &str, jobs: &[FailedJob<'_>], receipt: &str) -> DbParams {
    vec![
        DbValue::I64Array(jobs.iter().map(|job| *job.job.id()).collect()),
        DbValue::TextArray(jobs.iter().map(|job| job.error.to_string()).collect()),
        DbValue::Text(worker_id.to_string()),
        DbValue::I32Array(
            jobs.iter()
                .map(|job| i32::from(*job.job.attempts()))
                .collect(),
        ),
        DbValue::I64Array(
            jobs.iter()
                .map(|job| job.job.claim_generation().unwrap_or(-1))
                .collect(),
        ),
        DbValue::Text(receipt.to_owned()),
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use graphile_worker_database::DbCell;

    #[test]
    fn persisted_flags_follow_input_positions_and_reject_invalid_indices() {
        let row = |index| DbRow::new([("request_index".into(), DbCell::I64(index))].into());
        assert_eq!(
            persisted_requests(vec![row(2), row(0)], 3).unwrap(),
            [true, false, true]
        );
        for index in [-1, 3] {
            let error = persisted_requests(vec![row(index)], 3).unwrap_err();
            assert!(error
                .to_string()
                .contains("invalid failure batch request index"));
        }
    }
}
