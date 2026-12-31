# Classify retries when returning expired Local Queue claims

A worker returning an expired batch after a PostgreSQL restart used to try
again within 200 ms. It waited just as long after a serialization failure.
Upstream [#474](https://github.com/graphile/worker/pull/474) selects a delay
from the last error. [#669](https://github.com/graphile/worker/pull/669)
extends the classifier to additional SQL states and connection failures.

Keep the decision to replay separate from the delay calculation.
`SqlRetryPolicy::delay_for_idempotent_retry` supplies timing for a caller
that can safely repeat an operation. It accepts a zero-based retry index,
applies a 1.5 multiplier and adds jitter after capping. It does not execute
SQL, sleep or set the retry limit. A temporary DNS code can come from a
custom driver. We avoid guessing from diagnostic text.

Local Queue already retries expired returns. The pending buffer retains the
original job IDs and the permit in `claims.rs` prevents another local queue
using the same worker ID from claiming them during that interval. Revision
22 checks ownership and preserves retirement on return. A repeated return
after a lost acknowledgement cannot reverse an attempt twice under this
protocol. Worker IDs must remain unique across processes. Low-level clients
must keep separate IDs.

Use the classified delay in the TTL loop even when pooled retries are off.
The longer waits for server failures also keep sibling queues from fetching
for longer. The outer loop still makes at most 20 attempts. Each attempt can
include separately configured pooled retries as described in
[ADR 0005](0005-sql-retries-and-upstream-016-audit.md). On exhaustion retain
the claims for release. Keep the existing shorter fallback for unknown
errors and shutdown. Upstream rejects a failed return when already released.
Rust cancels the TTL timer and retries pending returns during awaited
shutdown. Extending that shutdown delay to the restart schedule would
increase the time needed to drain a worker.

SQLx retains the I/O cause and tokio-postgres exposes typed causes and
closed clients. A closed native client during acquisition is treated like
EOF. After dispatch, transport errors remain unmarked as acquisition
failures. The ordinary pooled policy still propagates uncertain outcomes
under [ADR 0009](0009-safe-postgresql-retry-and-migration-boundaries.md).
Transactions, task failure backoff, notification handling, refetch delay,
SQL and applied migrations are unchanged.
