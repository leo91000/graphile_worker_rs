# Graphile Worker upstream audit — 2026-12-24

A job key identifies one row at a time. Several handlers that acquired that
key in succession can still be running. This week ports the documentation
change and adds a PostgreSQL regression. Existing Rust claim and retirement
logic already supports the behavior. No runtime, signature, migration,
license notice or performance change was needed.

## Inspection checkpoint

| Reference | Verified revision |
| --- | --- |
| Rust main at inspection | `a2e05b6bf463af189a79516959218c293ab824eb` ([#591](https://github.com/leo91000/graphile_worker_rs/pull/591)) |
| Previous upstream main | `2bb8b735e8ceb652161956577e893a7cb5cad399` ([December 17](graphile-worker-js-upstream-2026-12-17.md)) |
| Current official upstream main | `14b31469629e40d0071f1fa125a887cdb000af8c` |
| [Weekly range](https://github.com/graphile/worker/compare/2bb8b735e8ceb652161956577e893a7cb5cad399...14b31469629e40d0071f1fa125a887cdb000af8c) | Previous SHA exclusive through current SHA inclusive. One first-parent merge, three reachable commits, one file. |
| [Published stable](https://github.com/graphile/worker/releases/tag/v0.18.1) | v0.18.1, December 1. Official tag and npm latest gitHead both resolve to `097ea4912a0e155814c6da8abc206da4c3f4256f`. |
| [Merged since stable](https://github.com/graphile/worker/compare/v0.18.1...14b31469629e40d0071f1fa125a887cdb000af8c) | 17 first-parent changes, 89 reachable commits. All three new commits are unreleased. |

The local checkpoint and September 5 report were absent. The committed
December 17 checkpoint is on Rust main. The upstream checkpoint and the
0.13.x, 0.15.x and 0.17.x tips are ancestors of upstream main. GitHub's
merged PR list and compare agree with the fetched history. I matched all
540 prior first-parent IDs and all 101 reachable commits from v0.18.0
exclusive through the checkpoint against committed ledgers. Earlier
reconstruction covers [through 0.13](graphile-worker-js-upstream-2026-11-26.md),
[0.13–0.16](graphile-worker-js-upstream-2026-11-19.md),
[0.16](graphile-worker-js-upstream-2026-10-22.md) and
[later releases](graphile-worker-js-upstream-2026-09-17.md). Those
identifiers establish continuity only. The source checks, differential and
remaining limits below track implementation coverage independently.

## Published stable ledger

No new release. The last patch range starts at v0.18.0
(`4cda192c5df254392a1dff350e5d73f7d2c18a85`). The release note highlights
#653. The [full patch ledger](graphile-worker-js-upstream-2026-12-10.md#published-stable-ledger)
also accounts for side commits. Rechecking the tag diff against Rust main gave
the following results.

| Change | Behavior and Rust disposition |
| --- | --- |
| #634 `7a2405b` | Joi update. Inapplicable to the Cargo worker and separate admin UI lockfile, which contains no Joi. |
| #652 `c2203f4` | PostgreSQL tooling for Node CI dumps. Rust uses service containers, migration SQL and checked-in fixtures. No matching dump setup. The older #625 matrix gap is closed in `.github/workflows/test.yml` (14–18). |
| #653 `b4f1b41` | Wake idle slots after named completion or failure. Supported by Rust #581 `9fb97f3`. Direct releases and batchers signal after persistence. `tests/queue_wakeup.rs` and its mixed backlog cases check drainage, priority, serialization and shutdown. |
| #657 `b6d167b` | Prisma Postgres TLS and pool guidance. Supported by #588 `e8d008d` and the [deployment guide](../src/operations/deployment.md#prisma-postgres), including listener session requirements. |
| #654 `097ea49` | npm version, source version and changelog. Cargo and Release-plz own the independent Rust release process. |

## Merged but unreleased ledger

[Upstream #683](https://github.com/graphile/worker/pull/683) changes only
`website/docs/job-key.md`. The two side diffs and the merge were inspected
separately.

| Commit | Change and affected component | Disposition |
| --- | --- | --- |
| `0b2e72c067aa97e6681b6ac9d7f9dae683f3e503` | Clarifies that scheduling a replacement can overlap an active handler. | **Documentation ported.** `JobKeyMode` rustdoc and the scheduling and management guides distinguish keys from named queues. `get_job.rs` gates on availability, time and queue ownership. It does not serialize by key. |
| `ae5edbf2666d6a029e2aaf9e1009db1bb438ce18` | Separates unsafe deduplication from retirement and describes repeated overlap, due time and failure. | **Runtime already supported, documentation ported.** Rust revisions 21 and 22 implement the two branches. The compatibility page identifies the original lock owner. The hooks guide records the claim-time attempt snapshot used by `src/runner/release/failure.rs`. |
| `14b31469629e40d0071f1fa125a887cdb000af8c` | Merges the final wording unchanged. No upstream source, SQL or test delta. | **Regression added** in `tests/superseded_recovery.rs`, covering three live claims, discarded input, schedule boundaries, arrays and failures in reverse order. |

Upstream [revision 20](https://github.com/graphile/worker/blob/14b31469629e40d0071f1fa125a887cdb000af8c/sql/000020.sql)
and Rust `m000021.sql` both increment revision and write `updated_at` on
an unsafe conflict. The existing job keeps its payload, schedule and lock.
Upstream `workerUtils.addJob.test.ts` and Rust
`tests/worker_utils_add_job/job_key_mode.rs` already check pending updates.
Rust `m000022.sql` takes ordered advisory locks for replacement, retires
unavailable rows, and concatenates arrays only on an in-place update.
`UnsafeDedupe` uses its own conflict path and is rejected for Rust bulk
calls. The existing concurrent bulk test covers competing replacements.

### Differential and compatibility decision

On PostgreSQL 19.0, Node 24.24.0 loaded the actual `batchGetJobs` and
`batchFailJobs` functions from npm 0.18.1 and from the pinned upstream main
TypeScript. Both used the same revision 1–20 SQL (no tag-to-main SQL diff)
in separate fresh databases per version and queue mode. The Node fixture
ran the callbacks on one client with a five-second statement deadline.
Rust used isolated databases with its own migrator, `get_job` and `fail_jobs`
on the baseline implementation. The fixture tests claim and persistence
boundaries directly, without depending on handler duration.

1. Schedule `[1]` with a key, three attempts and a fixed midnight UTC clock
   on January 1, 2020. Claim it. Submit `[9]` with unsafe deduplication and
   a time one minute later. The same row returns at revision one with
   `[1]` and the original schedule.
2. Submit `[2]` using preserve-run-at, due one minute later. A claim at
   midnight finds nothing. At the next minute, claim it and replace again
   with `[3]` due immediately. Without a named queue all three claims
   coexist under the same worker ID. Only the third row has the key.
3. Persist batched failures for the second and then first claims. In the
   named variant the queue lock excludes the second claim. Check
   both ownership and eligibility after failure. Rust's existing named
   regression also exercises completion, direct failure, shutdown, return
   and dead-worker recovery.

| Implementation | Unnamed retired rows after failure | Same named queue |
| --- | --- | --- |
| Node v0.18.1 | Both unlocked at three attempts with error recorded | First unlocks, replacement claim succeeds |
| Node `14b3146` | Both still locked at three attempts with no error recorded | First retains queue lock, replacement claim still blocked |
| Rust `a2e05b6` | Both unlocked, exhausted and unavailable. Third claim intact | First unlocks, replacement claim succeeds |

The unreleased [failure query](https://github.com/graphile/worker/blob/14b31469629e40d0071f1fa125a887cdb000af8c/src/sql/failJobs.ts)
checks the original attempt (one) against the stored value (three after
replacement). Repeating with distinct worker IDs also left the retired
locks in place. Keep [ADR 0009](../adr/0009-safe-postgresql-retry-and-migration-boundaries.md).
Revision 23's generation survives retirement while still rejecting stale
failures after a reclaim. `fail_job/shared.rs` supplies the predicate to both
Rust paths. Recheck the upstream outcome when the guard or replacement SQL
changes. This experiment establishes the immediate post-failure state only.

### Previously inspected unreleased changes

The [December 17 ledger](graphile-worker-js-upstream-2026-12-17.md#merged-but-unreleased-ledger)
retains the commit mapping for all 86 prior commits. Rust #591 is the current
baseline. These dispositions reflect its final implementation after review.

| Change | Current Rust evidence and disposition |
| --- | --- |
| #671 `d4b02b4` | Schema handling supported with quoted identifiers and a dollar-body delimiter check in migration execution and bootstrap. `tests/migrate/install_schema.rs` checks rejection and quoted names. Upstream contributor policy is repository-specific. |
| #660 `73dda6c` | Worker-owned shared task details have no process-global strong cache. Fetch SQL caching is bounded and tested in `fetch_query_cache.rs`. |
| `85cfa17`, `2c9806c`, `399afcb` | Node loader extensions, website changelog filename and Changesets patch removal respectively. Rust registers compiled handlers, uses mdBook and versions with Cargo. |
| #669 `3801ab4`, #673 `b7d159a` | Retry classes and batch loop supported within ADRs 0005 and 0009. `database/src/retry.rs` bounds attempts and jitter, `src/batcher/shared.rs` uses bounded channels, and failure receipts distinguish acknowledged writes from stale claims. See the differential above and replay limits below. |
| #674 `d6086d5`, #679 `4bcea7a` | Corepack installation and Docker image publication are Node packaging changes. Rust uses Cargo, npm for the UI, and separate binary workflows. |
| #670 `a3be4f8` | Unbatched releases await persistence. Lifecycle and dispatcher drain slots and batchers. `tests/shutdown.rs` and `tests/run_once/release_errors.rs` exercise outcomes and errors. |
| #668 `7ee9755` | Single listener ownership and shutdown coordination in `src/streams/job_signal/mod.rs`. Native cancellation and late errors on draining drivers are covered. SQLx limit below. |
| #676 `060a095`, #677 `7b5339b`, #678 `2e9a412` | TSDoc defaults and nested Node generator have no Rust tooling target. Worker Options and Local Queue describe Rust builder defaults, fallback polling and refetch thresholds. |
| #680 `bdf8c94`, #649 `2bb8b73` | Event and prefetch guidance supported by the hooks and Local Queue guides, including fetch, return, expiry and fairness. Rust exposes typed hooks. No new event runtime or optimization. |

## Earlier ports and unresolved limits

- **Locking, identifiers and cleanup.** Rust #514 `fd60d5a`, #524
  `4d2e979`, #576 `f22bfd9` and #582 `a6648b3` are ancestors.
  `batch_get_jobs.rs` limits claims to one per named queue. Registration
  avoids consuming identities for existing names. Queue lookup, native
  error sources and explicit cleanup keep lists remain available.
  `graphile-worker-utils/src/types.rs` excludes locked queues and null
  references. See `tests/upstream_sync.rs`, `tests/worker_utils_cleanup`
  and the driver contracts. Stop workers with unprotected cached task IDs
  before task GC. Observer panic containment excludes aborting panics.
- **Calendar and payloads.** Rust #547 `fd8411c` and #585 `0986754` are
  ancestors. Cron retries registration and eligible backfill with capped
  backoff and interruptible waits. `runner/entries.rs` and the timezone
  and shutdown tests cover matching, local vs UTC boundaries and cancellation.
  ADRs 0001 and 0007 preserve conjunction of restricted days, typed weekday
  steps and Rust scalar/array payloads. Switching existing schedules to OR
  could add executions. Use per-entry predicates today. A versioned calendar
  choice and typed envelope contract would allow closer matching without
  changing existing handlers.
- **Migrations.** #585 and #588 preserve committed migration notices,
  session callbacks and rollback diagnostics. Pinned hooks need a direct
  or session connection and a driver implementing ADR 0008. Mutable Node
  plugin state and a continuation that skips the ledger do not fit Rust
  migrator ownership. Drain before breaking revision 23 and reopen pools.
- **Shared schemas.** The December 10 retirement differential remains
  relevant. Upstream `returnJobs.ts` still decrements attempts without the
  retirement marker. Neither concurrent mixed writers nor return paths
  with different lock protocols are certified. They require agreement on
  migration ownership, producer locking and marker-aware returns, then
  concurrent partial-outcome, shutdown and stale-worker fixtures. Pre-22
  retirement cannot be inferred from exhausted attempts. Historical event
  evidence or explicit operator selection is necessary for backfill.
- **Retry safety.** Rust's pooled policy stays opt-in. A lost execution
  response can follow a committed write. General replay requires operation
  identity and independent pre-execution, pre-commit and lost-acknowledgment
  fault tests. Batch failure receipts address only their own writes.
  Caller transactions retain caller-owned retry. LocalQueue keeps pending
  returns and suspends conflicting claims. Temporary DNS classification
  still needs a portable structured driver error for EAI_AGAIN.
- **Listener cancellation.** Resolved SQLx 0.9.1 still keeps the lease
  private in `PgListener` and starts asynchronous UNLISTEN on drop. Rust
  drains setup, so a stalled server can delay shutdown. The previous child
  pool attempts failed physical limits or callback reset tests. Revisit
  with abortable subscription or direct lease transfer. Tokio-postgres
  can cancel its owned task. Terminal listener errors retain polling.
- **Deployment coverage.** Prisma and Cloud SQL Proxy need configured
  isolated endpoints. Local Linux and CI fixtures cannot establish all
  host, proxy or mixed-version combinations.
- **Capabilities.** Rust #546 and #562 implement accepted flags, forbidden
  veto and a closed allowlist before claiming. A separate capability model
  still needs a taxonomy, public protocol and rollout plan under ADR 0004.
- **Tooling.** GitHub still records withdrawal of
  [GHSA-vfj7-8cjw-p6xm](https://github.com/advisories/GHSA-vfj7-8cjw-p6xm)
  on October 23. The former braces deferral remains closed by withdrawal.

## Open proposals

The following heads are tracking information only. Recompare final diffs
on merge or investigate independently reproduced Rust defects.

| PR and head | Current boundary |
| --- | --- |
| #633 `13679fe` | Explicit Node migration entrypoints. Rust uses the shared migrator and pinned callback cleanup. |
| #637 `3925e59`, #656 `95cb946` | Rejected task lookup promises. Rust shares resolved task details and guards refresh against registrations. |
| #642 `2a1a701` | Upstream sponsorship content is specific to its funding metadata. |
| #643 `11201b5` | Direct outcome errors. Rust awaits persistence and propagates errors after draining. |
| #644 `7db0b5f` | Producer contention. Rust replacement SQL takes ordered locks and the single wrapper reports missing rows. Mixed protocols remain open above. |
| #645 `0a77c07` | Batch backpressure and fatal-pool policy. Compare against merged #673 and Rust bounded channels and fallback if adopted. |
| #646 `315cff8` | Key races and locked array attempts. Reassess partial failures, recovery and upgrades against the retirement differential above. |
| #647 `1bf3da1` | Node dependency set. Rust UI has its own lockfile and source-map offset regression. |
| #648 `3d438b3` | Runner rejection. Rust returns worker errors after drain and independently recovers cron under ADR 0001. |
| #655 `e805e3e` | URL-safe task imports. Rust registers compiled handlers. |
| #664 `f6bb5d7` | First-install races. Rust migration tests cover concurrent installation and controlled ledger clashes. |
| #666 `a043c41` | Polling default and producer notification controls. Rust defaults to listening with polling fallback. Recheck installed signatures, cron and GUC behavior on merge. |
| #667 `0c38317` | Caller transactions. Rust `WorkerUtils::with_executor` supports single and batch enqueue with both drivers. |
| #672 `74a22d0` | Changesets now proposes 0.18.2. No published version change. |
| #681 `0335de0` | Node connection-cut fixture and error wrapping. Rust retains native sources. Broad ambiguous replay remains unsafe as discussed above. |

## Validation

- The new overlap regression passed against unchanged Rust runtime code on
  PostgreSQL 19.0. The discrepancy was in the guidance. There was no Rust
  runtime failure to repair in this range.
- PostgreSQL 12.22 passed all 56 migration, failure, retirement, single and
  bulk enqueue tests after waiting for the fixture to accept connections.
  They include both revision-20 upgrade paths, final-attempt preservation,
  revision-23 prepared-plan invalidation and reclaim, concurrent bootstrap,
  rollback, cancellation and lost migration sessions.
- PostgreSQL 18.7 focused runs added named wakeups and upstream sync tests.
  Async-std/SQLx passed 69 and Tokio/tokio-postgres passed 67. Each skipped
  the manual queue benchmark. Two SQLx-only migration tests cover transaction
  execution and a saturated-pool deadline. These counts describe feature
  configurations. The integration harness itself uses Tokio.
- TLS 1.2 and 1.3 each passed 24 PostgreSQL 16 connector and driver checks.
  The initial fixture exited during startup. Using a workspace temporary
  directory and a process-local 022 umask made the mounted initialization
  script readable by PostgreSQL. The six TLS isolation cases passed with
  the toolchain's Cargo after inconsistent dependency output through the
  host wrapper.
- Rust 1.99.1 `just lint`, OpenTelemetry 0.30/0.31/0.32 checks, rustdoc with
  broken links denied for the job-spec crate, mdBook 0.4.52, Node 24.22.0
  source-map regression and 14 release-adapter tests passed.
- Required `just test-docker` on PostgreSQL 19.0 passed 597 tests with
  seven ignored. PostgreSQL 18.7 `just test-runtime` passed 595 with seven
  ignored for async-std/SQLx and 329 with three ignored for the serialized
  Tokio/tokio-postgres library and integration suite. Feature builds emitted
  an existing rustls ring provider deprecation warning. No existing assertions,
  fixtures, migration files or driver defaults were changed.
- `git diff --check` passed. PR review, the hosted PostgreSQL 14–18,
  coverage and documentation jobs, and post-merge results are tracked
  separately from this inspection checkpoint.
