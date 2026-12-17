use graphile_worker_database::{DbValue, Schema};

use crate::schema_names::PrivateTable;
use graphile_worker_job::Job;
use indoc::formatdoc;
use time::UtcOffset;

pub(super) struct FailJobTables {
    pub jobs: String,
    pub job_queues: String,
}

impl FailJobTables {
    pub fn new(schema: &Schema) -> Self {
        Self {
            jobs: PrivateTable::Jobs.qualified(schema),
            job_queues: PrivateTable::JobQueues.qualified(schema),
        }
    }
}

pub(super) fn single_job_params(
    job: &Job,
    worker_id: &str,
    message: &str,
    replacement_payload: Option<serde_json::Value>,
) -> Vec<DbValue> {
    vec![
        DbValue::I64(*job.id()),
        DbValue::Text(message.to_string()),
        DbValue::Text(worker_id.to_string()),
        DbValue::JsonOpt(replacement_payload),
        DbValue::I32(i32::from(*job.attempts())),
        DbValue::Text(keyed_run_at(job)),
    ]
}

/// A keyed replacement/removal exhausts the existing row without changing its
/// owner or schedule. A previous failure advanced run_at before the next claim,
/// so a replay from that attempt cannot release the now-retired newer claim.
pub(super) fn failure_attempt_guard(attempts: &str, keyed_run_at: &str) -> String {
    formatdoc!(
        "(jobs.attempts = {attempts} OR (
            jobs.key IS NULL
            AND jobs.attempts = jobs.max_attempts
            AND jobs.run_at = NULLIF({keyed_run_at}, '')::timestamptz
        ))"
    )
}

/// Encode an optional timestamptz as text for the database drivers' text arrays.
/// An empty value has no keyed retirement path. Use PostgreSQL's date spelling
/// for extended years, including BC, and preserve its microsecond precision.
pub(super) fn keyed_run_at(job: &Job) -> String {
    if job.key().is_none() {
        return String::new();
    }
    let Some(run_at) = job.run_at().checked_to_offset(UtcOffset::UTC) else {
        return String::new();
    };
    let (year, month, day) = run_at.to_calendar_date();
    let (hour, minute, second, microsecond) = run_at.to_hms_micro();
    let (year, era) = if year > 0 {
        (year, "")
    } else {
        (1 - year, " BC")
    };
    format!(
        "{year:04}-{:02}-{day:02} {hour:02}:{minute:02}:{second:02}.{microsecond:06}+00{era}",
        u8::from(month)
    )
}
