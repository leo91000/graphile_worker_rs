use std::fmt::{Display, Formatter};

use derive_builder::Builder;
use getset::{Getters, MutGetters, Setters};
use time::OffsetDateTime;

/// How to schedule work when the job key already exists in this schema.
///
/// With [`Replace`](Self::Replace) or [`PreserveRunAt`](Self::PreserveRunAt),
/// a locked or exhausted job loses its key and has no automatic retries left.
/// A new row takes the key and the incoming payload and schedule. A running
/// handler continues and can overlap with successive replacements. Set the
/// same [`JobSpec::queue_name`] on every job that must run serially.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum JobKeyMode {
    /// Update an available row, concatenating payloads if both are arrays.
    #[default]
    Replace,
    /// Like [`Replace`](Self::Replace), keeping the old schedule only when
    /// updating a row in place with zero attempts.
    PreserveRunAt,
    /// Keep even locked or exhausted jobs, updating only revision and timestamp.
    /// The new work may never run. Supported only for single inserts.
    UnsafeDedupe,
}

impl Display for JobKeyMode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let display = match self {
            JobKeyMode::Replace => "replace",
            JobKeyMode::PreserveRunAt => "preserve_run_at",
            JobKeyMode::UnsafeDedupe => "unsafe_dedupe",
        };
        write!(f, "{display}")
    }
}

#[derive(Getters, Setters, MutGetters, Debug, Default, Clone, Builder)]
#[getset(get = "pub", set = "pub", get_mut = "pub")]
#[builder(
    build_fn(private, name = "build_internal"),
    setter(strip_option),
    default,
    pattern = "owned"
)]
pub struct JobSpec {
    #[builder(setter(into))]
    pub queue_name: Option<String>,

    #[builder(setter(into))]
    pub run_at: Option<OffsetDateTime>,

    pub max_attempts: Option<i16>,

    #[builder(setter(into))]
    pub job_key: Option<String>,

    #[builder(setter(into))]
    pub job_key_mode: Option<JobKeyMode>,

    pub priority: Option<i16>,

    #[builder(setter(into))]
    pub flags: Option<Vec<String>>,
}

impl JobSpec {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn builder() -> JobSpecBuilder {
        JobSpecBuilder::new()
    }
}

impl JobSpecBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn build(self) -> JobSpec {
        self.build_internal()
            .expect("There is a default value for all fields")
    }
}

impl From<Option<JobSpec>> for JobSpec {
    fn from(spec: Option<JobSpec>) -> Self {
        spec.unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_job_spec() {
        let now = OffsetDateTime::now_utc();
        let job_spec = JobSpecBuilder::new()
            .queue_name("default")
            .run_at(now)
            .max_attempts(3)
            .job_key("job_key")
            .job_key_mode(JobKeyMode::Replace)
            .priority(1)
            .flags(vec!["flag".to_string()])
            .build();

        assert_eq!(job_spec.queue_name(), &Some("default".to_string()));
        assert_eq!(job_spec.run_at(), &Some(now));
        assert_eq!(job_spec.max_attempts(), &Some(3));
        assert_eq!(job_spec.job_key(), &Some("job_key".to_string()));
        assert_eq!(job_spec.job_key_mode(), &Some(JobKeyMode::Replace));
        assert_eq!(job_spec.priority(), &Some(1));
        assert_eq!(job_spec.flags(), &Some(vec!["flag".to_string()]));
    }

    #[test]
    fn should_build_unset_job_spec_without_panic() {
        let _ = JobSpecBuilder::new().build();
    }

    #[test]
    fn test_job_spec_new() {
        let spec = JobSpec::new();
        assert_eq!(spec.queue_name(), &None);
        assert_eq!(spec.priority(), &None);
    }

    #[test]
    fn test_job_spec_from_option_some() {
        let spec = JobSpec::builder().priority(5).build();
        let result: JobSpec = Some(spec).into();
        assert_eq!(result.priority(), &Some(5));
    }

    #[test]
    fn test_job_spec_from_option_none() {
        let result: JobSpec = None.into();
        assert_eq!(result.priority(), &None);
    }
}
