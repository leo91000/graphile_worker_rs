# Graphile Worker upstream audit — 2026-12-17

## Checkpoints

| Reference | Verified value |
| --- | --- |
| Rust main at inspection | `302732afce6bba00df9b1463e21c57b13e0bd16d` ([Rust #590](https://github.com/leo91000/graphile_worker_rs/pull/590)) |
| Last committed inspected upstream SHA | `097ea4912a0e155814c6da8abc206da4c3f4256f` ([December 10 audit](graphile-worker-js-upstream-2026-12-10.md)) |
| Official upstream main | `2bb8b735e8ceb652161956577e893a7cb5cad399` |
| Weekly inspected range | `097ea4912a0e155814c6da8abc206da4c3f4256f..2bb8b735e8ceb652161956577e893a7cb5cad399`, 16 first-parent changes, 86 reachable commits and 36 changed files |
| Published stable | [v0.18.1](https://github.com/graphile/worker/releases/tag/v0.18.1), published December 1, 2026. Official tag and npm `latest` gitHead resolve to the previous inspection SHA. |
| Merged but unreleased | Entire weekly inspected range. [Compare](https://github.com/graphile/worker/compare/v0.18.1...2bb8b735e8ceb652161956577e893a7cb5cad399). |
| Implementation coverage | Prior Rust ports listed below are on the inspection baseline. This report accompanies four runtime ports and documentation updates. The inspected upstream SHA advances independently of delivery and the limits below remain open. |

The local checkpoint directory and September 5 report were absent. The
committed December 10 report is an ancestor of current Rust main and its
upstream checkpoint is an ancestor of current official upstream main. The
older [pre-0.13 ledger](graphile-worker-js-upstream-2026-11-26.md#historical-published-ledger-through-v0130),
[later historical ledger](graphile-worker-js-upstream-2026-11-19.md#historical-published-stable-ledger),
[0.16 ledger](graphile-worker-js-upstream-2026-10-22.md#broadened-published-stable-ledger-v0160v0166)
and [0.18 ledger](graphile-worker-js-upstream-2026-09-17.md#change-ledger)
cover the prior reconstructed history. All 524 first-parent commit IDs through
the previous checkpoint occur in the prior reports. The weekly ledger below
accounts for all 86 additional commits, including 16 on the first-parent
line. The upstream `0.13.x`, `0.15.x` and
`0.17.x` maintenance tips remain ancestors of main. This week's ledger groups
each side commit under the first-parent change that introduced it.

## Published stable ledger

The published patch delta remains
`4cda192c5df254392a1dff350e5d73f7d2c18a85..097ea4912a0e155814c6da8abc206da4c3f4256f`.
The GitHub release notes describe the named-queue fix. The tag comparison also
contains Joi resolution (#634), CI PostgreSQL provisioning (#652), deployment
docs (#657) and package versioning (#654). The
[previous stable ledger](graphile-worker-js-upstream-2026-12-10.md#published-stable-ledger)
retains its 15 commit dispositions. Current Rust source rechecks follow.

| Upstream behavior | Rust main evidence |
| --- | --- |
| Named-queue release nudge [#653](https://github.com/graphile/worker/pull/653) | Rust #581 (`9fb97f3`) is an ancestor. Direct slots drain until no work is ready and named outcomes trigger wakeups after persistence in `src/runner/release` and `src/batcher`. `tests/queue_wakeup.rs` and `tests/queue_wakeup/mixed.rs` cover batching, serialization and shutdown. |
| Prisma Postgres TLS and listener pooling [#657](https://github.com/graphile/worker/pull/657) | Rust #588 (`e8d008d`) is an ancestor. The [deployment guide](../src/operations/deployment.md#prisma-postgres) describes SQLx TLS verification, the native TLS connector, polling, and session-mode/direct connections. |
| Joi, npm versions and pg_dump CI | Cargo resolves worker dependencies, Release-plz owns Cargo versions and the independent admin UI has no Joi in its lockfile. Test uses PostgreSQL service containers and checked-in migration fixtures. |

## Merged but unreleased ledger

| Upstream PR / first-parent and side commits | Changed behavior and affected components | Rust disposition and evidence |
| --- | --- | --- |
| [#671](https://github.com/graphile/worker/pull/671) `d4b02b4`; `89a7c1c f6502a0` | `processSharedOptions` rejects several special characters in schema names before compilation. Adds an upstream contributor FAQ and release note. | **Implemented with compatibility decision.** Rust already escapes PostgreSQL identifiers. Packaged migration templates also interpolate those identifiers inside dollar-quoted bodies. The migrator and direct revision execution reject the `$$` body delimiter, retaining other valid quoted names. `tests/migrate/install_schema.rs` verifies early rejection and ordinary quoted identifiers. The upstream contributor policy and npm changeset are repository-specific. |
| [#660](https://github.com/graphile/worker/pull/660) `73dda6c`; `a1e9d59 51fd9e6 016ed35 a1d1794 9aaad1f` | Task identifier details live in a WeakMap keyed by the owning Node options, so replacing workers releases old caches. An explicit-GC test was added then removed before merge. | **Already supported.** `SharedTaskDetails` is owned by reference-counted Rust worker/utility handles. Its value holds IDs and names. The bounded thread-local fetch cache holds SQL text only and has cap/eviction tests in `fetch_query_cache.rs`. Cleanup tests verify refresh and registration ordering. |
| [`85cfa17`](https://github.com/graphile/worker/commit/85cfa176e870ce7b3cc7786f42dd750423202800) | Documents the additional TypeScript file extensions in the Node loader defaults. | **Inapplicable.** Rust `WorkerOptions::define_job` registers compiled task handlers and has no filesystem import policy. |
| [`2c9806c`](https://github.com/graphile/worker/commit/2c9806c) | Website sources changelog from a different filename. | **Inapplicable.** The Rust mdBook and Cargo changelogs are maintained independently. |
| [`399afcb`](https://github.com/graphile/worker/commit/399afcb9de3e5ac03bddb5b337c19e2353e4cd1e) | Changesets dependency upgrade removes local package patch. | **Inapplicable.** Cargo and Release-plz own Rust package versions and changelogs. |
| [#669](https://github.com/graphile/worker/pull/669) `3801ab4`; `6ed8427 efbd966 fd65160 4bc5a1b b82c53f 0c2bfd5 67bdbe8 bf566bc 411e5ab 63d717d e074f74 ace41cf f36f18c fd191fe eca4ff6 a9c5f77 919cd1c 59c926f` | Expands retry classification/backoff for server restart, lock pressure and socket errors in enhanced client, batch loops and local returns. Guards failure SQL by claim attempt, covering named/unnamed rows. | **Implemented safe pooled retry classes and both failure-query paths.** Driver conversion records acquisition phase; `SqlRetryPolicy` adds upstream backoff classes. Single and batch SQL check the claim generation, so administrative attempt edits preserve release by the current handler. See [ADR 0009](../adr/0009-safe-postgresql-retry-and-migration-boundaries.md). Skipped stale failures emit no hooks or queue wakeups. Handles still opt in. Rust returns ambiguous execution failures because the pool also accepts non-idempotent writes and raw query callers. Portable EAI_AGAIN classification and automatic recovery from ambiguous commit remain compatibility limits below. LocalQueue already retries returns using its own bounded schedule and pending-claim coordination. |
| [#673](https://github.com/graphile/worker/pull/673) `b7d159a`; `b7d4b07 3cee3f8` | Node batch loop used to break after the first error. Repairs the retry loop and clears/recreates the deferred backpressure state across subsequent failures. | **Already supported with Rust retry policy.** `src/batcher/shared.rs` drains a bounded channel; there is no deferred backpressure latch. Each batch executes via the pooled executor, so enabling `SqlRetryPolicy` already executes the bounded retry loop. `tests/sql_retry.rs` and the batcher tests cover real statement aborts, falling back per job and subsequent batches. Rust keeps per-job failure fallback and the opt-in policy. |
| [#674](https://github.com/graphile/worker/pull/674) `d6086d5`; `2b24ba6 ce0e5f8 1484ee2 655e911 aeda57b 76d0227 fa0933e` | Corepack-driven Yarn installs, CI commands and Node Docker build repair. | **Inapplicable.** Rust pins its Rust toolchain, builds binaries through Cargo, and uses npm with a separate lockfile only for the admin UI. |
| [#670](https://github.com/graphile/worker/pull/670) `a3be4f8`; `66d270b 719ed1e e02ebd4 19f6053 b0f252c e087d64 44ddae7` | The Node pool now waits for pending unbatched success and failure writes on graceful shutdown. | **Already supported.** `runner/release` awaits direct SQL, including payload replacements and closed-channel fallback. `runner/lifecycle/run.rs` and dispatcher drain active slots and stop batchers before returning. `tests/shutdown.rs`, `tests/run_once/release_errors.rs` and `tests/worker_recovery_shutdown.rs` assert persisted outcomes and lock state. Rust recovers interrupted work according to its shutdown/recovery policy. |
| [#668](https://github.com/graphile/worker/pull/668) `7ee9755`; `1cd8a16 28a3e1c 9f79bf3 bb2a91b 5488a73 7aaba2e` | A LISTEN failure and shutdown could release the same Node client twice. Guards client ownership and tests the interleaving. | **Implemented shutdown coordination.** Rust owns each listener once. The worker skips startup when shutdown is already pending and consumes late errors when it wins during setup. Tokio-postgres cancels the subscription and closes the socket. SQLx uses one pool lease and drains in-flight setup. Immediate SQLx socket cancellation is deferred under [ADR 0009](../adr/0009-safe-postgresql-retry-and-migration-boundaries.md). |
| [#676](https://github.com/graphile/worker/pull/676) `060a095`; `22e758e 2bb97ab` | TSDoc defaults render with `@defaultValue`. | **Inapplicable mechanism.** Rust uses rustdoc and mdBook. Rust defaults come from its builders, as documented in [Worker Options](../src/configuration/worker-options.md). |
| [#677](https://github.com/graphile/worker/pull/677) `7b5339b`; `188f088 5e1738e 4cf0136 0594d02` | Node generator expands nested worker settings and changes graphile-config dependencies. | **Already covered in docs.** The mdBook and Rust types document the nested LocalQueue, refetch and shutdown options. The Node generator and its dependency updates have no Rust equivalent. |
| [#678](https://github.com/graphile/worker/pull/678) `2e9a412`; `2f54e45 3c2f16d` | Clarifies periodic polling, LocalQueue batch size, TTL and useful refetch thresholds. | **Implemented in Rust docs.** The Local Queue guide documents threshold bounds and notification counting during a cached batch. Worker Options explains fallback polling. The descriptions follow `src/local_queue/fetch.rs` and `refetch_delay.rs`. |
| [#679](https://github.com/graphile/worker/pull/679) `4bcea7a`; `4fbda15` | Publishes Node Docker images only for actual Changesets releases and uses SemVer-derived tags. | **Inapplicable.** Rust has its own release/binary workflows and no matching Changesets Docker publish job. |
| [#680](https://github.com/graphile/worker/pull/680) `bdf8c94`; `d7a788e 1055eb0 b1c4613 47b33a1 2a05d16 3e07215 11aeb03 6c9a0c4` | Documents the full public WorkerEventMap, distinguishes internal signals and corrects LocalQueue event descriptions. Type declarations moved with no event runtime change. | **Implemented relevant documentation.** Rust uses typed lifecycle hooks and tracing, with no Node EventEmitter or global shutdown event API. The hooks guide now describes empty-batch fetches, acknowledged returns, mode changes, and the existing CronBackfill hook. |
| [#649](https://github.com/graphile/worker/pull/649) `2bb8b73`; `9b3b596 ce8d56e c6150de 047a613 093e987 d79dccf` | Dedicated guide describes latency, fairness, ownership, expiry, tuning and hook signals for optional prefetch. Side merges integrate main. | **Implemented documentation additions.** Rust already had a Local Queue guide. It now describes priority visibility, idle instances, stale locks and throughput measurements against Rust's per-queue configuration and recovery. No runtime optimization was introduced. |

## Earlier Rust ports and retained gaps

- **Named queues and identifiers.** Rust #524, #547 and #581 are on main.
  `batch_get_jobs.rs`, revisions 21–22, `fetch_query_cache.rs` and
  `tests/upstream_sync.rs` preserve one claim per named queue, ordered
  keyed locks, registration without identity churn, and bounded caching.
  Rust #576 and #582 remain on main with queue-name lookup, explicit cleanup
  keep lists, and lossless native driver diagnostics. Cleanup races,
  retryable failure and priority tests are the relevant coverage.
- **Cron and scheduling.** Rust #514 and #585 are ancestors. Registration and
  backfill can recover with bounded backoff and cancellation, and programmatic
  predicates share clock selection in live and missed-minute paths. ADR 0007
  records restricted day-field conjunction and typed weekday stepping.
  Changing the default to upstream OR can introduce new executions. Scalar and
  array payload wrapping can break existing typed handlers. An opt-in versioned
  calendar format and typed payload-envelope contract would allow closer
  compatibility. Existing per-entry predicates remain the supported remedy.
- **Migration upgrade and listeners.** Rust #585 and #588 are ancestors.
  Revisions and committed notices, pinned session lifecycle, post-rollback
  callbacks, and CLI PostgreSQL environment precedence remain on main.
  `tests/migrate/hooks.rs` covers backend loss, cancellation and session
  state. `tests/migrate/identity_upgrade.rs` tests both revision-20
  upgrade paths. ADR 0008 requires direct/session connections for pinned
  callbacks. The JavaScript continuation's ability to bypass the ledger
  or mutate compiled plugin state is specific to the Node API.
- **Shared-schema retirement and producer locks.** Rust's revision-22
  retirement marker and locking discipline remain in effect. The December 10
  differential showed that Node v0.18.1's return SQL unlocks a retired job and
  decrements attempts, potentially making it available. The return statement on
  unreleased Node main is unchanged. Upgrading a stopped revision-20 schema is
  covered; safely running independent mixed writers still requires shared
  migration ownership, coordinated producer locks and marker-aware returns in
  every deployed runtime. Pre-22 jobs need reliable historical data or explicit
  operator selection before retirement can be backfilled. The fixture and
  [compatibility guide](../src/reference/compatibility.md) describe the boundary.
- **Disconnects and batch policy.** LocalQueue returns retain their capped
  retry schedule and pause claims to avoid returning an ABA-reclaimed job.
  Database writes that lost the server response still propagate rather than
  being replayed by the SQL policy. Changing that requires operation-level
  idempotency, durable claim identity and fault fixtures that differentiate
  disconnects before execution, before commit and after commit. Rust's portable
  I/O classification cannot distinguish temporary from permanent name
  resolution failure. A driver preserving a structured temporary-DNS error
  would allow an acquisition-only classification without text matching.
- **Deployment scope and worker capabilities.** The isolated fixtures cover the
  supported drivers and declared CI matrix. Prisma and Cloud SQL Proxy require
  configured isolated endpoints to validate those topologies. An arbitrary
  multi-runtime rollout requires the shared-state tests above. A capabilities
  protocol still requires a public taxonomy and rollout contract under ADR 0004.
  Accepted, forbidden, and allowlisted flags are implemented.

## Open proposals

The [December 10 tracking ledger](graphile-worker-js-upstream-2026-12-10.md#open-upstream-proposals)
covers unchanged heads #633, #637, #643, #644, #645, #646, #647, #655, #656,
#664 and #667. #660, #649 and #668 are now in the merged ledger. #659 was
superseded by #660's WeakMap; #640 and #651 remain closed without merge.
The [braces advisory](https://github.com/advisories/GHSA-vfj7-8cjw-p6xm)
remains withdrawn as of October 23, 2026. The UI development lockfile has
braces 3.0.3.

| PR / current head | Tracking disposition |
| --- | --- |
| [#642](https://github.com/graphile/worker/pull/642) `2a1a701` | Sponsorship content uses upstream's metadata. |
| [#648](https://github.com/graphile/worker/pull/648) `3d438b3` | Updated pool/cron promise rejection and shutdown sequencing. Rust `Worker::run` forwards worker errors after draining and applies ADR 0001's cron error recovery. Reassess the merged policy. |
| [#666](https://github.com/graphile/worker/pull/666) `a043c41` | Updated opt-in listener default and per-write/GUC notification selection in a proposed revision 21. Rust has a polling-only option and defaults to LISTEN; defaults, installed SQL signatures, cron notifications and migrations need comparison after merge. |
| [#672](https://github.com/graphile/worker/pull/672) `f65d82e` | Changesets version PR. Published stable remains v0.18.1. |
| [#681](https://github.com/graphile/worker/pull/681) `0335de0` | Proposed TCP disconnect fixture, cross-realm Node error wrapping and Windows ECONNABORTED. Rust retains native error sources and tests connection failures by phase. Full outage semantics (including commits with missing replies) need a separate operation-specific fixture before broadening replay. |

## Validation

- Built upstream source at `2bb8b735e8ceb652161956577e893a7cb5cad399` with
  Node 24.21.0 (the upstream CI Node 24 major) and Yarn 4.16.0. Its
  `failJobs.retry`, `main.listenClient` and `main.runTaskList` suites passed
  all 22 tests using isolated databases on PostgreSQL 18.7. These cover
  stale-replay lock ownership, connection classification, delayed LISTEN failure
  and persisted unbatched outcomes after shutdown.
- On the same PostgreSQL 18.7 instance in separate databases, the new Rust
  stale-failure regressions failed before the SQL change: the stale write
  unlocked attempt two under the same worker ID. The guarded version passes
  for named and unnamed jobs in both single and batched SQL. The single-path
  fixture also verifies the newer claim's schedule and payload survive. A
  second replay scenario retires attempt two by replacing its key, deliberately
  reuses the same lock clock across both claims, and verifies that attempt two
  can still release the retired row. The wider retirement regression uses
  replacements with attempts below the maximum, so it checks the actual
  attempt change introduced by revision 22.
- The migration delimiter regression failed on the baseline and passed with
  early validation. The companion test installs and reruns the migrations in
  a schema containing spaces, quotes, a backslash and a single dollar sign.
  All 24 migration tests passed on PostgreSQL 18.7.
- Retry tests simulate acquisition failures, jitter caps, cancellation and
  ambiguous execution errors with a paused clock, and inject lock-unavailable
  failures into real rollback/persistence paths. The startup listener test
  gates a driver subscription with a channel and confirms that shutdown
  cancels it and ends the signal stream.
- On the first PR head, `just lint` and `just test-docker` passed on Rust 1.99.1. The Docker suite
  used PostgreSQL 19.0 and ran 91 suites with 582 passing tests
  and 7 ignored. On PostgreSQL 12.22, all 36 focused migration,
  failure and retirement tests passed, including both revision-20 SQL
  upgrades. No installed migration file changed.
- mdBook 0.4.52, the 14 release-adapter Python tests, the admin UI source-map
  regression under Node 24.22.0, and `git diff --check` passed.

## PR #591 validation follow-up

The following review history records intermediate revisions. The fourth
review section describes the final LISTEN policy and migration classification.

The native driver contract and [Coverage run 50009800143](https://github.com/leo91000/graphile_worker_rs/actions/runs/50009800143)
caught an old expectation for acquisition-time connection resets. The updated
transport test requires structured codes for resets, refusals and unreachable
networks during acquisition and checks immediate propagation during execution.
It verifies the same native cause survives cloning in both cases. Permission
denial remains unclassified. All 22 native database crate tests passed with
rustls, including both listener reconnection scenarios.

A mixed batch of one stale and one current claim initially emitted two failure
hooks. The new statement returns the input positions of changed rows, so the
batch and its per-job fallback now report only persisted outcomes. A direct
failure skipped by a test trigger emits no failure hook. A separate bounded
regression injects two lock timeouts on each of two consecutive completion
batches and two consecutive failure batches. Each batch resumes after its
third write attempt and each job consumes one task attempt. The test waits
for the persistence hook before enqueueing the next job.

The follow-up passed 43 PostgreSQL 12.22 checks across migration, failure,
SQL retry and retirement suites. On PostgreSQL 18.7, focused migration,
failure, retry, queue wakeup, retirement and shutdown tests passed on
async-std/SQLx (55) and Tokio/tokio-postgres with rustls (53). Both skipped
the manual benchmark. Two migration tests require SQLx. The native database
suite also verifies acquisition-only handling for broken pipes and unexpected
end of stream. These are deterministic transport and SQL faults. A live
multi-host restart was outside the tested topologies.

CodeRabbit found that attempts are mutable while a long-running job still
holds its lock. Its two LISTEN findings also reproduced a resource-lifetime
gap during driver setup. Revision 23 adds a claim generation and a handoff
test from revision 22. Existing jobs and migrations are preserved. Tests
exercise per-job and batched failures after permanent failure and rescheduling
of a live lock. They also replay a stale write after resetting the attempt and
reusing the same timestamp. A local TCP relay withholds the LISTEN response in each driver
and observes the socket close when the setup future is dropped. The review's
two documentation findings were addressed by describing acknowledged
non-empty returns and the mode transitions that emit events.

A PostgreSQL 18.7 SQL benchmark processed 6,000 jobs, half in named queues
and half unnamed, in batches of 100. Four interleaved runs per condition
measured a median of 276.82 ms with the claim trigger disabled and 296.10 ms
with it enabled. The benchmark verified all attempts, release of all job
and queue locks, and the expected generation on every row. These timings
measure the SQL claim and release path on one local database.

After the review fixes, `just lint` passed following an update to a Job
conversion fixture. `just test-docker` passed 590 tests across 93 suites
with seven ignored. PostgreSQL 12.22 passed all 46 focused migration,
failure, retry and retirement tests. The PostgreSQL 18.7 reruns passed 57
focused tests with async-std/SQLx and 55 with Tokio/tokio-postgres, each
with one manual benchmark ignored. The combined driver database crate
passed all 27 tests, including the stalled LISTEN fixtures and both-channel
resubscription. The mdBook build passed.

## TLS fixture follow-up

[Test run 50014421256](https://github.com/leo91000/graphile_worker_rs/actions/runs/50014421256)
passed PostgreSQL 14–18 and failed both TLS jobs because the original relay
forced plaintext to inspect the LISTEN request. The TLS-only fixture rejected
the connection before subscription. The revised relay preserves TLS options
and the localhost certificate name. A separate PostgreSQL session observes
the unique LISTEN command in `pg_stat_activity`. The relay withholds the
response and requires the cancelled client to close the socket. This also
exercises cancellation after PostgreSQL has accepted the subscription.

Both TLS scripts passed locally for TLS 1.2 and TLS 1.3, with rustls,
native TLS, and the combined configuration. Each protocol passed 24 checks.

## Second review on PR #591

The review of `c3aef6d` also identified permanent LISTEN errors hidden by
SQLx acquisition retries, callback and pool capacity differences, and a
failure hook missed when PostgreSQL committed a batch but the reply was lost.
The listener now executes LISTEN outside connection initialization and tests
require the original SQLSTATE for invalid primary and additional channels.
The listener child pool borrows a permit from the supplied pool and inherits
its session callbacks. A one-slot test checks the permit and session policy.
A second test removes one channel during session handoff and requires an
explicit setup error.

The new revision 23 in this PR also records the last batched failure receipt
per job. A database wrapper discards the reply after a real batch commit.
The test requires exactly one hook and named-queue wakeup, even after a
second call with the same claim and message loses its reply. The receipt
and delivery limits are in [ADR 0009](../adr/0009-safe-postgresql-retry-and-migration-boundaries.md).

After the second review, `just lint` and mdBook passed. The Docker suite
passed 594 tests with seven ignored across 93 suites. The PostgreSQL 12.22
upgrade and behavior checks passed 46 tests. On PostgreSQL 18.7, the
async-std/SQLx and Tokio/tokio-postgres suites passed 57 and 55 tests
respectively, each skipping the manual benchmark. The combined database
crate suite passed all 30 tests.

## Third review on PR #591

The review of `368b8b2` found two SQLx listener lifetime problems. An
isolated minimum-refill test reproduced three physical database sessions
for a two-connection pool. With a nonzero pool minimum the listener now
checks out a physical connection from the supplied pool. After an idle
session was reaped and replaced, the test observed two database sessions
and received a notification. SQLx owns setup and cleanup for that path.

In the default zero-minimum configuration, the relay also stalled the reply
to the subscription verification query. Cancelling setup previously left
the socket open beyond the five-second bound. Verification now runs on
a close-on-drop lease before the handoff to PgListener. The relay test
checks both the LISTEN and verification phases, waits for socket closure
and requires the parent pool to close within the deadline. The combined
driver contract passed all 16 tests, including both new regressions.

The third review follow-up passed `just lint`, mdBook and `just test-docker`
with 595 passing tests and seven ignored across 93 suites. The combined
database crate passed 31 tests on each of PostgreSQL 12.22 and 18.7.
The async-std/SQLx migration, queue wakeup and shutdown suites passed 36
tests and skipped the manual benchmark. TLS 1.2 and TLS 1.3 each passed
24 connector and driver checks.

## Deterministic minimum refill

[Coverage run 50026131210](https://github.com/leo91000/graphile_worker_rs/actions/runs/50026131210)
timed out waiting for periodic idle reaping and replacement under load.
SQLx 0.9.1 gives that refill the remainder of the reaper's interval, which
the fixture had set to 100 ms. The revised test retires the application
lease with `close_on_drop` to trigger the same minimum-connection maintenance
directly. It requires the old backend to disappear, observes the pool refill
to two, checks a distinct replacement PID, counts physical sessions and
receives a notification. In an isolated checkout of `368b8b2` the revised
test reproduced three sessions against the limit of two. It passed on the
corrected implementation in 40 runs at eight-way concurrency and in the
combined 16-test driver contract suite.

## Fourth review on PR #591

Review of `4876da7` reproduced a missing notification when a second
`after_release` callback cleared a channel, and a retained socket when a
stalled SQLx subscription was dropped with a nonzero pool minimum. The
child pool experiment was removed. All SQLx configurations now subscribe
on the actual receiving session from the application pool, with no release
between subscription and consumption. The regression checks both channels
with callbacks that reset the session on the first or second release. It
also verifies that neither release happens during setup.

**Deferred improvement for SQLx.** The Node double-release callback has
no Rust equivalent. Tokio-postgres can abort pending subscription because
it owns its polling task. In SQLx 0.9.1 the pool connection is private
to `PgListener` and dropping it starts asynchronous UNLISTEN behind the
outstanding command. Draining setup keeps shutdown from abandoning an
unconfirmed subscription, but a stalled server can delay it. An abortable
SQLx LISTEN API or direct handoff of a leased connection would permit
bounded cancellation. The earlier attempts exposed extra physical
connections during minimum refill, loss of subscription across callbacks,
or cleanup waiting on an unresponsive connection. The stalled SQLx
reproducer is preserved separately against `4876da7`. The worker tests
exercise shutdown before startup, cancellable setup, and a late error from
a driver that requires draining.

**Breaking migration.** The revision-22 upgrade fixture prepared a claim
with `RETURNING *` and observed SQLSTATE `0A000` on reuse after revision 23.
Repreparing succeeded. The new revision carries the breaking flag in the
registry, committed ledger and migration notices. Drain workers before the
upgrade and reopen the pools. Revisions 1–22 remain byte-for-byte intact.

The fourth review changes passed `just lint`, `just test-docker` (596 passed,
seven ignored across 93 suites) and both TLS versions (24 checks each).
The combined driver database crate passed 30 tests each on PostgreSQL 12.22
and 18.7. PostgreSQL 12.22 passed 46 migration, failure, retry and retirement
tests. PostgreSQL 18.7 passed 36 focused async-std/SQLx tests and 34 focused
Tokio/tokio-postgres tests, each with the manual benchmark ignored. The
mdBook build passed after restoring the missing 0.4.52 executable.
