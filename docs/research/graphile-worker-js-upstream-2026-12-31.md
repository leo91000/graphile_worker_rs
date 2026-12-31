# Graphile Worker upstream audit — 2026-12-31

The weekly upstream range is empty. A recheck of the Local Queue return
loop found a missed part of [#474](https://github.com/graphile/worker/pull/474)
and [#669](https://github.com/graphile/worker/pull/669). Rust retried after
TTL expiry but ignored the reason for the last failure. This change ports
the error-specific delays, preserves shutdown behavior and adds failure
injection. No migration, task retry rule or producer API changes.

## Inspection checkpoint

| Reference | Revision and coverage |
| --- | --- |
| Rust main at inspection | `a6a6b4650955507aee14aff183a64d2ab8e4d628` ([#592](https://github.com/leo91000/graphile_worker_rs/pull/592)) |
| [December 24 checkpoint](graphile-worker-js-upstream-2026-12-24.md) and official upstream main | `14b31469629e40d0071f1fa125a887cdb000af8c` at both ends. GitHub compare reports identical. Zero new commits or merged PRs. |
| Published stable | [v0.18.1](https://github.com/graphile/worker/releases/tag/v0.18.1), December 1. Git tag and npm latest gitHead agree on `097ea4912a0e155814c6da8abc206da4c3f4256f`. |
| [Stable patch rechecked](https://github.com/graphile/worker/compare/v0.18.0...v0.18.1) | From v0.18.0 `4cda192c5df254392a1dff350e5d73f7d2c18a85` exclusive. Five first-parent changes, 15 commits, 11 files. |
| [Merged but unreleased](https://github.com/graphile/worker/compare/v0.18.1...14b31469629e40d0071f1fa125a887cdb000af8c) | From v0.18.1 exclusive through upstream main inclusive. 17 first-parent changes, 89 commits, 37 files. No SQL migration delta. |

Both histories were complete. The state directory and September 5 report
were absent. Rust main includes the December 24 report and its overlap
regression. All three upstream maintenance heads (0.13.x, 0.15.x, 0.17.x)
remain ancestors of main. The merged PR list agrees with Git. All 541
first-parent IDs and all 104 reachable IDs since v0.18.0 occur in committed
reports. Earlier ranges were reconstructed [through 0.13](graphile-worker-js-upstream-2026-11-26.md),
[through 0.16](graphile-worker-js-upstream-2026-11-19.md),
[within 0.16](graphile-worker-js-upstream-2026-10-22.md) and
[through 0.18](graphile-worker-js-upstream-2026-09-17.md). Those checks
establish history continuity. The implementation conclusions below come
from comparing the actual paths and tests. Side commits are grouped with
the first-parent change that brought them into main.

## Published stable ledger

The release note covers the named-queue fix. Rechecking the earlier
`localQueue.ts` implementation at the tag also exposed the timing gap.

| PR and commits | Behavior and affected component | Rust disposition |
| --- | --- | --- |
| #474 `5a305b9`, especially `2b250e9` | On a failed TTL return, use the last error to override generic backoff. | **Implemented here.** `src/local_queue/release.rs` now consults the classifier even with pooled retries off. See the differential below. |
| #634 `7a2405b 29b73dc` | Joi update in Yarn resolutions. | Inapplicable to Cargo. The admin UI npm lockfile has no Joi. |
| #652 `c2203f4 88434d2` | Installs pg_dump for Node schema snapshots. | Inapplicable. Rust migration tests load SQL fixtures. Test uses PostgreSQL 14–18 services, covering #625. |
| #653 `b4f1b41 e2d84a6 1a16023 d875b75 359b600 4fc9ddc 147f458` | Wake idle workers after named completion or failure, tolerate shutdown. Includes Changesets and depcheck housekeeping. | Supported by Rust #581 `9fb97f3`. Direct releases and batchers signal after persistence. `tests/queue_wakeup.rs` covers priority, serial execution, drainage and shutdown. Cargo and Clippy handle Rust packaging and imports. |
| #657 `b6d167b 7812265` | Prisma TLS and listener pooling guidance. | Supported by Rust #588 `e8d008d`. [Deployment](../src/operations/deployment.md#prisma-postgres) distinguishes direct sessions from transaction pooling. |
| #654 `097ea49 b581bf8` | npm version, compiled constant and release notes. | Inapplicable to the independent Cargo and Release-plz version series. |

## Merged but unreleased ledger

| PR and commits | Behavior and affected component | Rust disposition |
| --- | --- | --- |
| #671 `d4b02b4 89a7c1c f6502a0` | Restrict schema names in compiled options. Contributor FAQ. | Rust quotes identifiers and rejects the packaged dollar-body delimiter during bootstrap and direct migration execution. See `tests/migrate/install_schema.rs`. Upstream contribution policy is project-specific. |
| #660 `73dda6c a1e9d59 51fd9e6 016ed35 a1d1794 9aaad1f` | Release task caches with their owning options via WeakMap. | Supported by handle-owned `SharedTaskDetails`. Only SQL text is kept by the bounded fetch cache. Eviction and cleanup refresh races have tests. |
| `85cfa17` | Document task file suffixes. | Inapplicable to compiled `define_job` registrations. |
| `2c9806c` | Website changelog filename. | Inapplicable to the independent mdBook source tree. |
| `399afcb` | Remove a Changesets patch. | Rust versions use Cargo and Release-plz without this patch. |
| #669 `3801ab4 6ed8427 efbd966 fd65160 4bc5a1b b82c53f 0c2bfd5 67bdbe8 bf566bc 411e5ab 63d717d e074f74 ace41cf f36f18c fd191fe eca4ff6 a9c5f77 919cd1c 59c926f` | Restart, disconnect and lock classification for client, batch and local returns. Guard failed writes against a later claim. | **TTL classification implemented here**, including structured I/O sources. Rust #591 `a2e05b6` already guards both failure paths by generation and uses batch receipts. See `tests/fail_job/replayed_outcome.rs`, `tests/sql_retry.rs` and ADRs 0009–0010 for replay limits. |
| #673 `b7d159a b7d4b07 3cee3f8` | Continue batch retries after a failure and reset backpressure for later batches. | Supported with opt-in pooled retries. `src/batcher/shared.rs` uses bounded channels. Consecutive batch faults and per-job fallbacks are tested. No Node promise latch. |
| #674 `d6086d5 2b24ba6 ce0e5f8 1484ee2 655e911 aeda57b 76d0227 fa0933e` | Repair Corepack, Yarn and Docker builds. | Rust binaries use Cargo and the UI uses npm. No shared image or Yarn configuration. |
| #670 `a3be4f8 66d270b 719ed1e e02ebd4 19f6053 b0f252c e087d64 44ddae7` | Wait for unbatched outcome writes before graceful shutdown. | Supported. `runner/release` awaits persistence and lifecycle drains slots and batchers. `tests/shutdown.rs` and `tests/run_once/release_errors.rs` exercise success and errors. |
| #668 `7ee9755 1cd8a16 28a3e1c 9f79bf3 bb2a91b 5488a73 7aaba2e` | Avoid double client release during LISTEN setup. | Single ownership in `streams/job_signal/mod.rs` covers late errors and cancellation. The native driver cancels. SQLx drains setup, with the limit below. |
| #676 `060a095 22e758e 2bb97ab` | Render TSDoc defaults. | TSDoc is inapplicable. Rust builder defaults are documented in Worker Options. |
| #677 `7b5339b 188f088 5e1738e 4cf0136 0594d02` | Generate nested Node options. | Rust uses typed builders and mdBook nested option examples without graphile-config. |
| #678 `2e9a412 2f54e45 3c2f16d` | Clarify idle polling, prefetch, TTL and refetch thresholds. | Supported by `fetch.rs`, `refetch_delay.rs` and the [Local Queue guide](../src/guides/local-queue.md). Rust keeps its own refetch jitter and filtered prefetch. |
| #679 `4bcea7a 4fbda15` | Gate Docker publication on npm release. | No equivalent Changesets image job in the Rust binary workflows. |
| #680 `bdf8c94 d7a788e 1055eb0 b1c4613 47b33a1 2a05d16 3e07215 11aeb03 6c9a0c4` | Correct public events and descriptions, move type declarations. | Rust's hooks guide distinguishes empty fetches and acknowledged returns. The new integration test verifies one return hook. Node emits before the write. |
| #649 `2bb8b73 9b3b596 ce8d56e c6150de 047a613 093e987 d79dccf` | Guide to prefetch fairness, expiry and measurement. | Covered by the Rust guide, including per-queue capacity, priority and recovery. No optimization to benchmark. |
| #683 `14b3146 0b2e72c ae5edbf` | Document overlapping handlers under one key. | Rust #592 `a6a6b46` landed the JobKeyMode and guide changes. Revisions 21–22 distinguish unsafe deduplication from replacement. `tests/superseded_recovery.rs` covers three claims and failure ordering. |

## Differential and compatibility decision

I used PostgreSQL 18.7 and Node 24.24.0 with isolated databases for npm
0.18.1 and upstream main. Both applied the same upstream SQL 1–20. I called
each actual LocalQueue return method in TTL_EXPIRED mode with one named
claim at attempt one. A trigger raised the selected SQLSTATE on the first
two unlocks, using a sequence to count rolled-back writes. The harness
fixed Math.random at 0.5 and recorded requested sleeps before fast-forwarding
them. Each case had a five-second statement deadline.

| Injected error | Node stable delays (ms) | Node main delays (ms) | New Rust TTL base before jitter (ms) |
| --- | ---: | ---: | ---: |
| 40001 serialization | 50, 75 | 50, 75 | 50, 75 |
| 57P03 startup | 3000, 4500 | 3000, 4500 | 3000, 4500 |
| 55P03 lock unavailable | 200, 300 | 50, 75 | 50, 75 |
| 57P01 shutdown | 200, 300 | 3000, 4500 | 3000, 4500 |
| 53300 connection limit | 200, 300 | 3000, 4500 | 3000, 4500 |
| 42601 unclassified control | 200, 300 | 200, 300 | 200, 300 |

All 12 Node cases committed on call three. The job remained at zero
attempts with both job and queue locks cleared. The Rust integration test
uses Rust's migrator, real prefetch and TTL expiry with the equivalent
55P03 trigger. It checks the original ID, one acknowledgement, three calls,
zero attempts and both unlocked rows. No pooled retries are enabled.

I also ran a temporary expansion of the same PostgreSQL test for all six
codes on SQLx and tokio-postgres. Each case had a 20 s deadline. In the
first parallel SQLx run I reused the same worker ID across databases and
the 57P01 case timed out. The server log showed the last first fault
about 19 seconds after the first. Claim coordination is process-wide by
worker ID. Using the database UUID as each worker's ID passed all twelve
cases at the original deadline. The committed regression uses a dedicated
ID with no other producer of work for that ID.

On Rust `a6a6b46` the paused-clock regression failed with 120 ms after
40001. The allowed first delay is 25–75 ms plus timer resolution. The new
test covers all six codes, and deterministic calculator tests cover the
multiplier and post-cap jitter. Before preserving transport information,
SQLx's timeout yielded no timing hint and the native transport fixture also
failed. Both now pass while ambiguous pooled operations still fail without
replay. A separate driver test terminates only its own fixture session and
checks the closed client. This exercises connection loss without simulating
an entire cluster restart.

[ADR 0010](../adr/0010-local-queue-return-backoff.md) and the
[operations guide](../src/guides/local-queue.md#shutdown-and-ttl) explain the
timing and concurrency cost. The pending-return permit prevents a same-ID
reclaim while a reply is uncertain. Longer delays can therefore pause sibling
queues for longer. Shutdown interrupts the timer. Unknown errors and
shutdown retain Rust's 0.5–1.0 jitter and 30 s ceiling. Classified TTL
delays use 0.5–1.5 after capping. The limit of 20 outer attempts, retention
on exhaustion, refetch schedule, job retry counts and task backoff stay
unchanged. Upstream MIT notices remain in both licenses.

## Earlier ports and remaining limits

These items survive the inspection checkpoint. I verified the cited Rust
commits are ancestors of the inspection base.

- **Locking, identifiers and cleanup.** Rust #524 `4d2e979`, #576
  `f22bfd9` and #582 `a6648b3` are present. Batch claims deduplicate
  named queues after locking candidates. Revision 21 avoids identity churn.
  `tests/upstream_sync.rs`, queue-name and cleanup regressions check
  registrations, lock ownership and refresh races. Cleanup excludes locked
  queues and supports keep lists. Stop workers whose cached IDs are outside
  the keep set before task GC. Observer unwind containment cannot recover
  from process abort.
- **Cron.** `fd60d5a`, #547 `fd8411c` and #585 `0986754` retain
  interruptible recovery, registration and eligible backfill. The runner,
  entry predicates and timezone tests cover UTC, opt-in local time, catch-up
  and cancellation. ADRs 0001 and 0007 preserve day-field conjunction and
  typed weekday steps. Switching to OR would introduce executions. Use
  a predicate now or introduce an explicitly versioned calendar contract.
  Wrapping scalar and array payloads needs a compatible typed envelope
  before changing existing deserialization.
- **Migrations.** #585 and #588 preserve transactional notices and
  post-rollback callbacks. Session hooks require a direct or session pool
  and a driver implementing ADR 0008. Mutable JavaScript plugin options and
  a continuation bypassing the ledger do not fit migrator ownership.
  Drain and reconnect across breaking revision 23. The migration tests cover
  both revision-20 histories, prepared plans, concurrent install and rollback.
- **Mixed deployments.** Upstream `returnJobs.ts` still restores attempts
  without consulting retirement markers. Its unreleased `failJobs.ts`
  still tests the mutable attempt. The [December 24 differential](graphile-worker-js-upstream-2026-12-24.md#differential-and-compatibility-decision)
  found a retained lock after replacement. Keep generation checks and
  marker-aware returns. Revisit when every participant agrees on migrations,
  key locks and retirement, then test simultaneous writers, partial outcomes,
  shutdown and stale recovery. Pre-22 retirements require historical evidence
  or operator selection because ordinary final attempts look identical.
- **Replay.** General lost-response replay still needs operation identity and
  fault fixtures before execution, before commit and after commit. Failure
  receipts only confirm matching writes while retained. Transactions stay
  caller-owned. A custom EAI_AGAIN code now gets a TTL delay. Built-in
  temporary DNS detection still needs a portable structured resolver cause.
  Unstructured messages use the fallback without guessing.
- **LISTEN.** SQLx 0.9.1 still hides the lease in PgListener and performs
  asynchronous UNLISTEN on drop. A stalled subscription can delay shutdown.
  The previous child-pool trials failed capacity or callback tests. Revisit
  when SQLx supports cancelling setup or transferring the lease directly.
  The native driver can cancel. Terminal listener errors leave polling.
- **Deployment testing.** Live Prisma and Cloud SQL Proxy require configured
  isolated services. Local tests do not establish every OS, proxy or
  multi-runtime combination.
- **Routing.** #546 `bfb2421` and #562 `bd52b3a` apply accepted flags,
  forbidden veto and optional allowlist before ownership changes. A distinct
  capabilities model still needs a taxonomy, producer protocol and rollout
  under ADR 0004.
- **Tooling.** GitHub's advisory record for GHSA-vfj7-8cjw-p6xm confirms
  withdrawal on October 23. The former braces deferral remains closed.

## Open proposals

All 16 open PR heads match December 24. They have no effect on the merged
ledger. Recompare their final diffs on merge.

| PR and head | Tracking decision |
| --- | --- |
| #633 `13679fe` | Explicit Node migration entry points. Rust uses a shared migrator and pinned session cleanup. |
| #637 `3925e59`, #656 `95cb946` | Rejected JS lookup promises. Rust caches resolved details and guards refresh against registrations. |
| #642 `2a1a701` | Sponsorship content belongs to upstream. |
| #643 `11201b5` | Direct outcome errors. Rust awaits writes and surfaces failures after drain, including #568 `607b218`. |
| #644 `7db0b5f` | Producer contention. Sorted advisory locks and missing-row error remain. Mixed producers need the agreement above. |
| #645 `0a77c07` | Recheck fatal batch behavior against merged #673, bounded channels and fallback. |
| #646 `315cff8` | Compare final locked-array and replacement semantics against retirement, recovery and upgrade tests. |
| #647 `1bf3da1` | Node dependency set. The separate admin UI has its own source-map regression. |
| #648 `3d438b3` | Runner rejection. Rust drains worker errors and independently recovers cron. |
| #655 `e805e3e` | URL-safe imports have no compiled-handler equivalent. |
| #664 `f6bb5d7` | First-install races already have concurrent bootstrap and ledger tests. |
| #666 `a043c41` | Polling defaults and producer notifications. Recheck SQL signatures, cron and session settings before changing listener defaults. |
| #667 `0c38317` | Caller transactions already support single and batch enqueue through `WorkerUtils::with_executor`. |
| #672 `74a22d0` | Proposed npm version remains unpublished. |
| #681 `0335de0` | Connection loss during jobs. The closed-client regression covers transport timing. Full ambiguous-write recovery remains limited as above. |

## Local validation

- Rust 1.99.1 passed `just lint`, OpenTelemetry 0.30/0.31/0.32 checks,
  database rustdoc with broken links denied and runtime-only and SQLx-only
  database builds. mdBook 0.4.52, the Node 24.22.0 source-map regression,
  all 14 release-adapter tests and six TLS dependency checks passed.
- PostgreSQL 12.22 passed 72 focused tests for migrations, failure writes,
  Local Queue, retries, retirement and upstream sync. Existing revisions
  1–23 are unchanged.
- PostgreSQL 18.7 passed 600 tests with seven ignored for
  `just test-runtime runtime-async-std driver-sqlx` and 333 with three
  ignored for serialized `just test-runtime runtime-tokio driver-tokio-postgres`.
  These are feature selections. The integration harness uses Tokio.
  The combined SQLx and tokio-postgres database suite with rustls passed
  32 checks. The existing rustls ring provider deprecation warning remains.
- PostgreSQL 16 passed 27 connector and driver checks per TLS protocol
  (1.2 and 1.3), including cancellation and native connection loss.
- Additional PostgreSQL 18 database suites passed 24 checks with only
  tokio-postgres and no TLS, and 32 with both drivers and both TLS features.
- Required `just test-docker` on PostgreSQL 19.0 passed 597 tests on the
  baseline and 602 on the final code, with seven ignored in each run.
  `git diff --check` passed. Hosted PostgreSQL 14–18, coverage, reviews,
  merge and main results are tracked separately in the delivery checkpoint.
