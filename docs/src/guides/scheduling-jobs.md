# Scheduling Jobs

Jobs can be scheduled either from SQL or from Rust. Both paths write to the
same Graphile Worker tables and use the same job options: task identifier,
JSON payload, queue name, scheduled time, retry limit, job key, priority, and
flags.

Use SQL when you are already inside a database migration, trigger, or stored
procedure. Use `WorkerUtils` when scheduling from Rust application code.

## Scheduling From SQL

The worker schema exposes an `add_job` function. The default schema is
`graphile_worker`, so a minimal insert looks like this:

```sql
select * from graphile_worker.add_job(
    identifier => 'send_email',
    payload => '{"to":"user@example.com"}'::json
);
```

The Rust scheduler calls the same function with these named arguments:

```sql
select * from graphile_worker.add_job(
    identifier => 'send_email',
    payload => '{"to":"user@example.com"}'::json,
    queue_name => 'mailers',
    run_at => now() + interval '5 minutes',
    max_attempts => 10,
    job_key => 'send_email:user@example.com',
    priority => 5,
    flags => array['transactional'],
    job_key_mode => 'replace'
);
```

`identifier` must match a registered task identifier in your worker process.
`payload` is passed to the task handler as JSON.

## Scheduling From Rust

### Scheduling Without A Worker

Hosts that only enqueue jobs can construct `WorkerUtils` directly from a
PostgreSQL pool and schema. This does not create a worker or start a job
processing loop.

With the default Tokio and SQLx features, add these dependencies:

```toml
[dependencies]
graphile_worker = "0.15"
serde_json = "1"
sqlx = { version = "0.9", default-features = false, features = ["postgres", "runtime-tokio", "tls-rustls"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The SQLx version must match the version used by your `graphile_worker` release
so its `PgPool` can be converted into a worker database handle.

This complete producer program connects, migrates the schema, enqueues a job,
and exits:

```rust,no_run
{{#include ../../../examples/producer.rs}}
```

Run the repository example with `DATABASE_URL` pointing to your PostgreSQL
database:

```bash
DATABASE_URL=postgres://postgres:password@localhost/mydb cargo run --example producer
```

Use the same database and schema on the producer and worker hosts. The worker
hosts must register a task handler whose `IDENTIFIER` is `send_email` and whose
payload accepts the `to` and `subject` fields. The producer does not need to
implement or register that handler when using `add_raw_job`. If it shares the
task type with the worker, it can also use the typed `add_job` API.

The schema must be migrated before jobs can be enqueued. This example calls
`utils.migrate().await?`; if your deployment already runs migrations, producer
hosts can omit that call and use credentials permitted to enqueue jobs.

### Scheduling From An Initialized Worker

Create `WorkerUtils` from an initialized worker when you want it to share the
worker's database, schema, hooks, task details, and time configuration:

```rust,ignore
let utils = worker.create_utils();
```

For a typed task, pass the task payload and a `JobSpec`. The task identifier
comes from `TaskHandler::IDENTIFIER`, and the payload is serialized with
`serde_json`.

```rust,ignore
use graphile_worker::{JobSpec, TaskHandler};

let job = utils
    .add_job(
        SendEmail {
            to: "user@example.com".to_string(),
            subject: "Welcome".to_string(),
        },
        JobSpec::default(),
    )
    .await?;
```

For dynamic scheduling, use a raw identifier and any serializable payload:

```rust,ignore
use graphile_worker::JobSpec;
use serde_json::json;

let job = utils
    .add_raw_job(
        "send_email",
        json!({
            "to": "user@example.com",
            "subject": "Welcome"
        }),
        JobSpec::default(),
    )
    .await?;
```

Raw jobs are useful when the caller does not know the Rust task type at compile
time. Typed jobs are preferred when the task type is available because the
identifier and payload type stay tied to the `TaskHandler` implementation.

## Job Options

`JobSpec` controls how the job is inserted:

```rust,ignore
use time::{Duration, OffsetDateTime};
use graphile_worker::{JobKeyMode, JobSpecBuilder};

let spec = JobSpecBuilder::new()
    .queue_name("mailers")
    .run_at(OffsetDateTime::now_utc() + Duration::minutes(5))
    .max_attempts(10)
    .job_key("send_email:user@example.com")
    .job_key_mode(JobKeyMode::Replace)
    .priority(5)
    .flags(vec!["transactional".to_string()])
    .build();
```

All `JobSpec` fields are optional. `JobSpec::default()` or
`JobSpec::new()` schedules with no explicit options.

| Field | Effect |
| --- | --- |
| `queue_name` | Assigns the job to a named queue. |
| `run_at` | Delays execution until the given `time::OffsetDateTime` instant. |
| `max_attempts` | Sets the maximum number of attempts before the job is permanently failed. |
| `job_key` | Identifies the job to update or replace within this schema. |
| `job_key_mode` | Controls how an existing keyed job is handled. |
| `priority` | Sets job priority. Lower numbers run sooner. |
| `flags` | Stores string flags on the job for worker features and custom conventions. |

When `run_at` is not supplied, the database function schedules the job using
its default time behavior. If the worker is configured to use local application
time, `WorkerUtils` supplies `OffsetDateTime::now_utc()` for jobs without an explicit `run_at`.

### Migrating from Chrono

Job timestamps now use `time::OffsetDateTime`. If your application still uses
Chrono, convert its timestamps at the worker API boundary. Pass both seconds and
fractional nanoseconds to preserve precision.

```rust,ignore
let run_at = time::OffsetDateTime::from_unix_timestamp_nanos(
    i128::from(chrono_run_at.timestamp()) * 1_000_000_000
        + i128::from(chrono_run_at.timestamp_subsec_nanos()),
)?;
let spec = JobSpecBuilder::new().run_at(run_at).build();
```

Cron matchers receive `&time::PrimitiveDateTime`, and weekly schedules use
`time::Weekday` values such as `Weekday::Monday`. Custom cron clocks use
`OffsetDateTime` for `now` and `sleep_until`. They follow the host timezone by
default and can override `Clock::local_time` to use a different timezone or
keep a fixed offset.

If your own job payload has timestamp fields, use `#[serde(with = "time::serde::rfc3339")]` with the
`time` feature `serde-well-known` to keep reading RFC 3339 strings from
jobs already in the queue.

## Job Keys

Set `job_key` when multiple scheduling attempts should refer to the same
logical job.

```rust,ignore
use graphile_worker::{JobKeyMode, JobSpecBuilder};

let spec = JobSpecBuilder::new()
    .job_key("recalculate-account:42")
    .job_key_mode(JobKeyMode::Replace)
    .build();

utils.add_job(RecalculateAccount { account_id: 42 }, spec).await?;
```

Keys are shared across tasks in a schema. Include the task name in the key
if different tasks might use the same account ID. Once a job succeeds, its
row disappears and a later call can reuse the key.

| Mode | When the key matches an unlocked job with attempts left |
| --- | --- |
| `JobKeyMode::Replace` (default) | Update the row with the incoming values, reset attempts and clear the last error. |
| `JobKeyMode::PreserveRunAt` | Apply the same update, keeping the previous `run_at` only if attempts are zero. |
| `JobKeyMode::UnsafeDedupe` | Keep the existing work and discard the incoming changes. Only the revision and `updated_at` change on the job. |

All three updates increment the revision. For `Replace` and `PreserveRunAt`,
the incoming payload replaces the old one unless both are JSON arrays.
Two arrays concatenate in order, so `[1, 2]` followed by `[3]` becomes
`[1, 2, 3]`.

### When the worker already holds the job

**A job key alone allows overlapping executions.** A worker can hold a lock
while running a handler or while the job waits in its local queue. With
`Replace` or `PreserveRunAt`, PostgreSQL clears the locked row's key and
sets its attempts to the maximum. The worker keeps its claim. A running
handler continues, but a failure gets no automatic retry. Rust also
[keeps the old job retired during recovery](../reference/compatibility.md#revision-22-and-replaced-jobs).

The new row takes the key, incoming payload and incoming `run_at` in both
modes. Even an exhausted, unlocked row gives up its key this way. Payloads
from separate rows never merge.

For example, while one worker recalculates account 42, another request can
schedule a second calculation with the same key. As soon as that job is due,
a free slot can claim it. If a third request arrives after that claim, all
three calculations can overlap. To serialize them, give **every** calculation
for that account the same [queue name](../concepts/scheduling.md#queues),
such as `recalculate-account:42`.

`UnsafeDedupe` also keeps the existing work when the row is locked or
exhausted. It schedules no follow-up, so the worker may never see the new
data. This mode is available only for single-job scheduling.

## Bulk Scheduling

Use `add_jobs` to schedule many jobs of the same task type in one database
round trip:

```rust,ignore
use graphile_worker::JobSpecBuilder;

let urgent = JobSpecBuilder::new().priority(-10).build();
let normal = JobSpec::default();

let jobs = vec![
    (SendEmail { to: "a@example.com".to_string() }, &urgent),
    (SendEmail { to: "b@example.com".to_string() }, &normal),
];

let added = utils.add_jobs::<SendEmail>(&jobs).await?;
```

Each item can reference its own `JobSpec`, or many items can share the same
spec.

Use `add_raw_jobs` when a single bulk insert needs heterogeneous task
identifiers:

```rust,ignore
use graphile_worker::{JobSpec, RawJobSpec};
use serde_json::json;

let jobs = vec![
    RawJobSpec {
        identifier: "send_email".into(),
        payload: json!({ "to": "a@example.com" }),
        spec: JobSpec::default(),
    },
    RawJobSpec {
        identifier: "refresh_search_index".into(),
        payload: json!({ "model": "account", "id": 42 }),
        spec: JobSpec::default(),
    },
];

let added = utils.add_raw_jobs(&jobs).await?;
```

Empty bulk inputs return an empty `Vec` and do not insert jobs.

Bulk scheduling has two job-key limitations:

- `JobKeyMode::UnsafeDedupe` is rejected for `add_jobs` and `add_raw_jobs`.
- If any job in the batch uses `JobKeyMode::PreserveRunAt`, the batch call
  applies the preserve-run-at setting to the underlying database operation. Use
  individual `add_job` or `add_raw_job` calls when each job needs independent
  key-mode behavior.

## Attempts, Priority, And Flags

`max_attempts` controls the retry limit for the scheduled job. Failed jobs are
retried by the worker until their attempt count reaches this limit.

`priority` is stored as an integer. Jobs are fetched in ascending priority
order, so lower values, including negative values, run before the default
priority `0`.

Pass `flags` as a list of strings. PostgreSQL stores nonempty lists as a
JSON object with each flag name mapped to `true`.

For changing jobs after they have been scheduled, see
[Job Management](./job-management.md).

A newly scheduled job starts with `attempts = 0`. Claiming the job increments
that count, including when a worker prefetches it. Replacement can exhaust
the old row's attempts even while its handler is still on the first attempt.
Repeated insertion or registration of an existing task or named queue does
not normally consume another task/queue identity. Concurrent first insertions
may still consume identities through PostgreSQL conflict handling; gaps are valid.
