# Local Queue

Local Queue is an optional worker-side cache for high-throughput workloads. When
enabled, the worker fetches a batch of jobs from PostgreSQL, keeps them locked
locally, and lets worker concurrency drain that local batch without another
database round trip for every job.

Use it when many small jobs make database fetch overhead noticeable. For slow or
rare jobs, the default direct database fetch path is usually simpler and keeps
less work locked inside a single process.

## Basic Configuration

Enable the feature with `WorkerOptions::local_queue`:

```rust,ignore
use graphile_worker::{LocalQueueConfig, RefetchDelayConfig, WorkerOptions};
use std::time::Duration;

let worker = WorkerOptions::default()
    .concurrency(4)
    .local_queue(
        LocalQueueConfig::default()
            .with_size(100)
            .with_ttl(Duration::from_secs(300))
            .with_refetch_delay(
                RefetchDelayConfig::default()
                    .with_duration(Duration::from_millis(100))
                    .with_threshold(10)
                    .with_max_abort_threshold(500),
            ),
    )
    .define_job::<SendEmail>()
    .pg_pool(pg_pool)
    .init()
    .await?;
```

The same settings are available through the generated builders:

```rust,ignore
use graphile_worker::{LocalQueueConfig, RefetchDelayConfig};
use std::time::Duration;

let config = LocalQueueConfig::builder()
    .size(100)
    .ttl(Duration::from_secs(300))
    .refetch_delay(
        RefetchDelayConfig::builder()
            .duration(Duration::from_millis(100))
            .threshold(10)
            .max_abort_threshold(500)
            .build(),
    )
    .build();
```

## Config Fields

`size` controls the maximum number of jobs fetched and held by each local queue.
The default is `100`. It must be greater than zero and must not exceed
`i32::MAX`.

`ttl` controls how long fetched jobs may remain unclaimed in the local queue
before they are returned to PostgreSQL. The default is five minutes.

`refetch_delay` is optional. It slows the next fetch after a low-yield fetch so
the worker does not immediately poll the database again when the queue appears
empty or nearly empty.

`queue_count` controls how many independent local queues run inside one worker.
The default is `1`. It must be greater than zero. `size` applies per queue, so
the maximum local capacity is `size * queue_count`.

If `queue_count` is greater than worker concurrency, it is capped at the
concurrency value because each local queue needs a worker draining it.

## Modes

Each local queue moves through a small state machine:

- `Polling`: the queue may fetch jobs from PostgreSQL.
- `Waiting`: jobs are cached locally and are being served from memory.
- `TtlExpired`: the local cache TTL expired and unclaimed jobs are being
  returned to PostgreSQL.
- `Released`: the local queue has shut down and will not provide more jobs.

When the cached batch is drained, the queue returns to `Polling`. When TTL
expires, unclaimed jobs are returned to PostgreSQL and later fetches can poll
again.

While a Local Queue is waiting with cached jobs, a notification can count
toward an active refetch delay's abort threshold. It does not replace the
current batch. A newly enqueued high-priority job is considered when a worker
next fetches from PostgreSQL, alongside the normal handling of notifications
and polls.

## Refetch Delay

Refetch delay starts when a fetch returns fewer jobs than requested and the
number of jobs fetched is at most the configured threshold. A threshold of
zero delays only empty fetches. A threshold at or above `size - 1` delays every
partial fetch. Full batches bypass this delay.

```rust,ignore
use graphile_worker::{LocalQueueConfig, RefetchDelayConfig};
use std::time::Duration;

let config = LocalQueueConfig::default().with_refetch_delay(
    RefetchDelayConfig::default()
        .with_duration(Duration::from_millis(200))
        .with_threshold(5),
);
```

The actual delay is jittered between half of `duration` and the full `duration`.
`duration` must not be larger than the worker `poll_interval`.

PostgreSQL notifications can wake the local queue sooner. While a refetch delay
is active, incoming job pulses increment an internal counter. When that counter
reaches the abort threshold, the delay is aborted and the queue fetches again.
If `max_abort_threshold` is not set, the abort threshold is randomized up to
`5 * size`. If it is set, the randomized abort threshold is capped by that
value.

## Distribution

Local Queue does not change job ownership rules. Jobs are still locked in
PostgreSQL under the worker id, and the worker's normal concurrency controls how
many handlers can run at the same time.

With a single local queue, one batch is shared by the worker tasks. With
`queue_count` greater than one, the worker starts multiple independent local
queues and checks them round-robin. This can improve throughput for very small,
high-volume jobs, but it can also lock more work inside one process:

```rust,ignore
use graphile_worker::LocalQueueConfig;

let config = LocalQueueConfig::default()
    .with_size(50)
    .with_queue_count(4);
```

In this example, up to `200` jobs may be locked locally if worker concurrency is
at least `4`.

Prefetch can keep ready jobs locked while another process has idle slots. A
smaller batch reduces the amount of work each process holds. A shorter TTL
lets other workers compete sooner for unclaimed jobs when task runtimes vary.
After an abrupt exit, prefetched claims need the usual worker recovery.
Completion and failure batching can also be enabled with direct job fetching.

Observe batch sizes, mode changes, returns and refetch delays with the
[Local Queue hooks](hooks.md#local-queue-hooks). When tuning a bursty workload,
compare job start latency and database fetch rate during both the burst and
the quiet period.

## Shutdown And TTL

Local Queue returns unclaimed cached jobs to PostgreSQL in two cases:

- the queue TTL expires while jobs are still cached;
- the worker shuts down and releases the local queue.

Only unclaimed jobs enter this return loop. Running handlers follow the
worker's normal shutdown policy. The loop makes up to 20 attempts, even if
[pooled SQL retries](../configuration/worker-options.md#sql-retries) are off.
Enabling pooled retries can add more attempts inside each return.

After TTL expiry, the latest database error determines the next delay.

| Error | Initial delay | Cap before jitter |
| --- | ---: | ---: |
| Serialization failure, deadlock or idle session timeout | 50 ms | 5 s |
| Lock unavailable | 50 ms | 120 s |
| Database restart, connection limit or recognized network failure | 3 s | 120 s |

The base delay grows by a factor of 1.5 after each retry. After capping, the
worker randomly chooses between half and 1.5 times the result. For example,
the first retry after a restart waits between 1.5 and 4.5 seconds.

Shutdown cancels an outstanding TTL wait. Shutdown returns and unclassified
errors use the existing 200 ms initial delay, 1.5 multiplier and 30 s cap,
with a random wait between half and all of the capped delay.

Claims being returned are kept separately from jobs available to handlers. If
return retries fail or the return future is cancelled, a subsequent return or
awaited release retries those pending claims. This avoids losing their IDs or
running a job whose database return may already have committed. Until a return
is acknowledged, every local queue in the process with that worker ID pauses
new database claims, including direct fetches. This prevents a retry from
unlocking a newer same-worker claim after a lost database response. Other
workers can continue fetching. Failed TTL returns remain paused until an
awaited release succeeds; do not discard a queue after a failed release.

Worker IDs must remain unique across processes. Low-level query calls outside
Local Queue do not participate in this in-process coordination and must not
reuse an active local queue's worker ID for fetching.

Choose `ttl` based on how much work you are comfortable locking inside one
process if handlers are slower than the local batch drain rate.

## Job Flag Filters

Workers configured with accepted or forbidden flags retain local queue batching.
Each queue stores the worker's filter and applies it in PostgreSQL before the
batch limit and claim updates. Any accepted label matches, and forbidden labels
veto. Rejected jobs never enter the cache or consume attempts, and named queues
remain available unless an eligible job claims them. See
[Job Flag Routing](../configuration/job-flags.md) for empty sets and untagged jobs.

A batch claims at most one job from each named queue. Other jobs in that queue
remain unclaimed until the selected job releases its queue lock, including when
another worker fetches the next batch. Unnamed jobs can still run concurrently.
Because candidates are limited before deduplication, a batch can contain fewer
jobs than its configured size when many candidates share a queue.

Successful completion or persisted failure of a named job pulses this worker's
local queues after the queue lock is released. A preloaded backlog can therefore
drain without an insert notification or a full polling interval between jobs.
Pulses retain the configured refetch delay and its abort threshold. This wakeup
is local to the completing worker; other processes still rely on their own
notifications or polling. Direct workers also receive an immediate poll hint.

Direct slots continue draining ready jobs after a wakeup until a fetch returns
none, including when higher-priority unnamed jobs precede the named backlog.
Shutdown is checked between claims; already started processing is awaited.
