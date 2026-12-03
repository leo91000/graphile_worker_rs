# Graphile Worker upstream audit — 2026-12-03

## Inspection and delivery checkpoints

| Reference | Verified value |
| --- | --- |
| Rust main at inspection | `bec15005d0052958956f95630ba9e67095bb01b4` (0.15.0) |
| Last inspection verified on Rust main | `b4f1b41c7abd747586879bf68a46a5a22897fa96` ([November 19 report](graphile-worker-js-upstream-2026-11-19.md), landed via [Rust #585](https://github.com/leo91000/graphile_worker_rs/pull/585)) |
| Reconstructed later inspection | `b6d167b00eadb1c2c717fa058df36ebebf5b31cd` ([November 26 report](graphile-worker-js-upstream-2026-11-26.md), previously available only on [Rust #588](https://github.com/leo91000/graphile_worker_rs/pull/588) at `c580cea0b557d025af65e1e4068cbc680b79e5d7)) |
| Weekly upstream range | `b6d167b00eadb1c2c717fa058df36ebebf5b31cd..097ea4912a0e155814c6da8abc206da4c3f4256f`, one first-parent delta and two reachable commits |
| Verified again from the last checkpoint on Rust main | `b4f1b41c7abd747586879bf68a46a5a22897fa96..097ea4912a0e155814c6da8abc206da4c3f4256f`, two first-parent deltas and four reachable commits |
| Published stable | `v0.18.1`, `097ea4912a0e155814c6da8abc206da4c3f4256f`, released December 1, 2026. npm gitHead and upstream main agree. |
| Merged but unreleased | `v0.18.1..origin/main`, zero commits |
| Cumulative first-parent inspection | 524 deltas including root `794f3320fc034456798535cd1866ddf08f6fb61d`. The historical ledgers include the v0.13.1 bridge and the v0.14.0 tag-only packaging delta `a79531444f1c80bc962f0dc0fd7efc8528bd85f8`. |

No local checkpoint was available when the audit started. The official Git
history, peeled tags, merged PRs, GitHub releases and npm publication
metadata agree on the new range. The upstream maintenance tips `0.13.x`
(`bf3d2f5214c31627b34f5c5a40a8d881ea81ce8e`), `0.15.x`
(`3c6c5a56f3f17074d3d21a4f9f00cd513f63c156`) and `0.17.x`
(`ca2cef1c8c6bf9d9c818d19f194f596971c212df`) remain ancestors of main.
No September 5 report was found in the worktree or fetched history. The
November 26 report reconstructs the missing pre-v0.13.0 range from official
history, and the previous [historical published ledger](graphile-worker-js-upstream-2026-11-19.md#historical-published-stable-ledger),
[0.16 ledger](graphile-worker-js-upstream-2026-10-22.md#broadened-published-stable-ledger-v0160v0166)
and [0.18 ledger](graphile-worker-js-upstream-2026-09-17.md#change-ledger)
retain the intervening individual dispositions. First-parent merge deltas
cover the side commits' surviving changes. The implementation and
compatibility findings below are separate from the inspected SHA.

## Published stable ledger

The range `4cda192c5df254392a1dff350e5d73f7d2c18a85..097ea4912a0e155814c6da8abc206da4c3f4256f`
contains five first-parent deltas, representing 15 reachable commits.
The [v0.18.1 release notes](https://github.com/graphile/worker/releases/tag/v0.18.1)
highlight the named-queue fix. The complete tag diff includes the following
additional documentation, dependency, provisioning and package changes.

| Upstream change | Behavior and components | Rust disposition and evidence |
| --- | --- | --- |
| [#634](https://github.com/graphile/worker/pull/634) `7a2405bdd3b6322fb6b0d48dc0543bcc89166930` | Updates Joi and its resolved transitive dependencies in Yarn's lockfile. | **Inapplicable.** Cargo owns the worker dependency graph. The separate admin UI's npm lockfile does not include Joi. |
| [#652](https://github.com/graphile/worker/pull/652) `c2203f4d13ddadca1e88607c3c38245b2fa3769c` | Changes PostgreSQL provisioning in Node's schema-dump CI. | **Inapplicable provisioning change.** Rust Test starts official PostgreSQL service containers for 14–18 and has its own schema-upgrade tests. |
| [#653](https://github.com/graphile/worker/pull/653) `b4f1b41c7abd747586879bf68a46a5a22897fa96` | Wakes idle slots or pulses LocalQueue after completion or failure SQL releases a named queue. Suppresses new work during shutdown. | **Already landed.** Rust [#581](https://github.com/leo91000/graphile_worker_rs/pull/581), `9fb97f3e356b810d86491cecc4a18264efd61eab`, is an ancestor of current main. Direct and batched releases wake from persisted outcomes. Direct slots drain ready claims and LocalQueue consumes counted hints. Shutdown stops new claims. `tests/queue_wakeup.rs`, `tests/queue_wakeup/mixed.rs` and runner fault tests cover the queue ownership boundary, progress before the poll, retry backoff and failed persistence. |
| [#657](https://github.com/graphile/worker/pull/657) `b6d167b00eadb1c2c717fa058df36ebebf5b31cd`, side commit `7812265` | Documents Prisma Postgres TLS and the direct/session endpoint necessary for LISTEN. A transaction-mode pool can enqueue while the direct session receives the notification. | **Implemented in Rust #588.** The deployment guide uses SQLx `verify-full` or tokio-postgres `require` with its verifying TLS connector. It covers polling-only workers and the direct/session requirement for migration callbacks. No cloud endpoint was used for local validation. |
| [#654](https://github.com/graphile/worker/pull/654) `097ea4912a0e155814c6da8abc206da4c3f4256f`, side commit `b581bf8` | Bumps npm and the version constant to 0.18.1, consumes the #653 changeset and adds the changelog entry. | **Inapplicable package metadata.** Rust has separate Cargo releases. The previously merged #653 behavior is accounted for in its own row. |

There is no SQL migration delta in the upstream stable tag diff. There is
no merged-but-unreleased behavior in the live ref range. Neither this
follow-up nor #588 changes Rust's applied SQL revisions 1–22 or the MIT
attribution.

## Earlier ports and unfinished work

| Prior upstream behavior | Evidence on current Rust main or delivery branch |
| --- | --- |
| Cron error recovery and safe unused-queue cleanup | Rust #514 `4e5b1cc` remains in main. `tests/cron/recovery.rs` covers database retries and backfill recovery. Cleanup tests retain referenced or still-locked queues. |
| Named-queue batch serialization, identity sequence use, keyed races and retirement | Rust #524 `4d2e979` and #547 `fd8411c` remain in main. Batch fetch still excludes extra candidates from claimed named queues. Revisions 21–22 retain identity filtering, ordered key locks and retirement markers. Database regressions cover concurrent claims, revision-20 upgrades, explicit rescheduling and recovery. |
| SQL diagnostics, retry, queue names and worker failure forwarding | Rust #568 `607b218`, #576 `f22bfd9` and #582 `a6648b3` remain in main. Direct errors and one-shot claim return, opt-in and pre-execution retry, queue-mapping results and native driver sources are covered by the release, run-once, SQL retry and queue-name suites. |
| Live migration notices and programmatic cron | Rust #585 `0986754825f9b39a708f86b341058489527d166b` remains in main after #587's transition to `time`. Transactional migration notifications, running-schema checks, legacy breaking flag repair, cron predicate/backfill and shutdown guards still have source and regression coverage. |
| [#386](https://github.com/graphile/worker/pull/386) `3acfb34`, [#393](https://github.com/graphile/worker/pull/393) `eebab6c` migration callbacks | **Implemented in Rust #588, pending at inspection.** `MigrationHooks` is exposed through WorkerOptions, WorkerUtils and the migration crate. A nonempty registry pins one backend, keeps a scratchpad per invocation, and runs a failure callback after acknowledged rollback. SQLx closes the lease and tokio-postgres detaches the client on drop. Cancellation and backend loss are exercised in `tests/migrate/hooks.rs`. ADR 0008 records the Rust session and middleware contract. |
| [#139](https://github.com/graphile/worker/pull/139) `6edb981` CLI PG environment | **Implemented in Rust #588, pending at inspection.** The admin CLI reads SQLx PG settings when `PGDATABASE` is supplied and there is no explicit URL. The lifecycle test exercises migration through PG settings and verifies flag and `DATABASE_URL` precedence. Worker libraries still take explicit configuration. |

Rust #588 already had green checks on the inspected branch head and a
blocking changes-requested decision. The earlier password override, TLS
certificate transfer, worker startup guidance and separate cancellation
observer are present. The remaining review finding was valid for SQLx
0.9.0. That version folds URL host and hostaddr into a single resolved host.
Replaying the displaced address through `PGHOSTADDR` silently changed the
child's endpoint. SQLx 0.9.1 represents hostaddr separately from host,
including when TLS verifies the hostname. Removing address support would
therefore break valid fixtures on the newer release. The fixture now
propagates the resolved hostname and only an address SQLx still represents
separately. The regression checks both query orders. Production CLI
connection parsing uses SQLx directly.

## Open upstream proposals

Live PR status was checked independently from the merge range. Existing
proposal heads and individual evidence are also preserved in the
[November 26 ledger](graphile-worker-js-upstream-2026-11-26.md#proposals-tracked-outside-the-inspected-merge-range).
#654 and #657 are now published and appear above.

| Upstream PR | Tracking disposition |
| --- | --- |
| [#633](https://github.com/graphile/worker/pull/633) `13679fe` | Explicit Node migration entrypoints. Rust initializes through WorkerOptions and exposes an explicit utility migrator. #588 shares the hook and session implementation across both entrypoints. |
| [#637](https://github.com/graphile/worker/pull/637) `3925e59`, [#656](https://github.com/graphile/worker/pull/656) `95cb946` | Retry and freshness for rejected task-identifier lookups. Rust awaits results before publishing details and guards cleanup refresh against racing registrations. |
| [#659](https://github.com/graphile/worker/pull/659) `4c87a52`, [#660](https://github.com/graphile/worker/pull/660) `9aaad1f` | Replace Node's process-wide strong cache keys with weak keys. Rust's `SharedTaskDetails` wraps an Arc owned by worker handles and utilities, and a process-global cache does not retain compiled options. No Rust memory-retention mechanism matches the proposal. |
| [#642](https://github.com/graphile/worker/pull/642) `6c6b578` | Upstream sponsorship content. Rust has independent funding metadata. |
| [#643](https://github.com/graphile/worker/pull/643) `11201b5` | Unbatched outcome errors. Rust awaits and forwards direct and fallback persistence errors while draining active work. |
| [#644](https://github.com/graphile/worker/pull/644) `7db0b5f` | Keyed producer contention. Ordered Rust advisory locks, row locking and missing-result diagnostics already cover Rust's keyed producers. Mixed-runtime lock coordination remains unverified. |
| [#645](https://github.com/graphile/worker/pull/645) `0a77c07` | Batch-loop retry/reset and fatal-pool policy. Rust uses bounded channels, optional statement retries and per-job fallback. Recheck final merged behavior or a reproduced Rust fault. |
| [#646](https://github.com/graphile/worker/pull/646) `315cff8` | Keyed insert/claim, array retry and superseded-row cleanup semantics. Rust retains markers and explicit rescheduling. A merge triggers review of partial failures, recovery ownership and isolated upgrades. |
| [#647](https://github.com/graphile/worker/pull/647) `1bf3da1` | Node dependency updates. Rust's independent UI already contains the overlapping source-map-js 1.2.2 fix and Check verifies the offset regression. |
| [#648](https://github.com/graphile/worker/pull/648) `91ef572` | Node runner promise error propagation. Rust forwards worker errors via Result after draining. ADR 0001 keeps the separate recoverable cron policy. |
| [#649](https://github.com/graphile/worker/pull/649) `9b3b596` | LocalQueue guide proposal. Rust's guide covers its own size, queue count, jitter, ownership and recovery rules. |
| [#655](https://github.com/graphile/worker/pull/655) `e805e3e` | URL-safe Node task-file loading. Rust registers compiled handlers with explicit task identifiers and has no matching import path. |
| [#664](https://github.com/graphile/worker/pull/664) `f6bb5d7` | Adds a coordinated fresh-schema race fixture and ten concurrent callers in Node. Rust already runs four concurrent first installs and an injected insert clash in `tests/migrate/install_schema.rs`. Rust bounds bootstrap-state retries and recovers from ledger insertion clashes. |
| [#666](https://github.com/graphile/worker/pull/666) `a65c4fd` | Proposes an opt-in listener default plus a new SQL revision and per-write/GUC notification selection. Rust already offers worker-side polling-only mode and currently defaults to listening. The producer SQL and API proposal is a distinct change. Recheck its final default, SQL signatures, notices and mixed-runtime upgrade behavior if it merges. |

#640 and #651 remain closed without merge. The live advisory still records
withdrawal of [GHSA-vfj7-8cjw-p6xm](https://github.com/advisories/GHSA-vfj7-8cjw-p6xm)
on October 23, 2026. The earlier braces deferral remains closed by withdrawal.

## Retained compatibility limits

- Text cron day-field conjunction and typed weekday stepping remain as
  documented in ADR 0007. Upstream calendar OR behavior can create additional
  scheduled executions. A separately versioned format would be needed to change
  default interpretation of deployed schedules. Callers can opt into a
  different matcher per entry. Typed scalar and array payloads remain intact.
  An upstream payload envelope needs its own typed compatibility contract.
- ADR 0008 exposes phase callbacks on a pinned session. The Node continuation
  can bypass migration or mutate compiled plugin state. Rust's callbacks keep
  ledger and compatibility checks under the migrator's control. Custom drivers
  need to implement the pinned session contract for hooks. A transaction-mode
  proxy cannot preserve session state across revision commits.
- Rust and Node have distinct migration histories and advisory-lock namespaces.
  Cross-runtime producer locking, legacy-worker return paths and retirement
  recovery need a shared ownership design and a dedicated two-runtime fixture.
  Pre-22 jobs cannot be reliably classified from missing keys or exhausted
  attempts. Marker backfill needs historical evidence or explicit operator
  selection. Revision-20 upgrade fixtures establish the tested migration path,
  with queue records retained, under ADR 0002.
- Rust's native and SQLx listener reconnection, opt-in SQL retries, batch
  failure policy, local-calendar cron and job return contracts remain
  driver-specific or Rust-specific. Both Rust runtimes were considered.
  Prisma, Cloud SQL Proxy, arbitrary mixed-version deployments and every
  supported host OS were outside the isolated fixture coverage.
- ADR 0004's separate capabilities proposal still requires a public taxonomy,
  negotiation protocol and rollout contract. Accepted flags, forbidden flags
  and the optional allowlist retain their existing semantics.

## Validation

- Pinned npm packages 0.18.0 and 0.18.1 ran in separate PostgreSQL 18.7
  databases. With eight preloaded jobs, three workers and a 60-second polling
  interval, 0.18.0 left six direct and seven local-queue jobs after 1.2
  seconds in the recorded run. Both 0.18.1 modes drained all eight with no
  overlapping named handlers. The Rust queue tests add multiple LocalQueues,
  retryable failures, permanent failures, immediate and batched persistence,
  mixed backlog and shutdown.
- The 0.18.1 migration differential saw one backend across bootstrap, all 20
  revisions and completion. A forced revision-2 SQLSTATE P0001 reached the
  failure hook after rollback with only the revision-1 row visible. The next
  run resumed to revision 20. Rust's analogous migration tests verify its own
  revision 22, same-session scratchpad and temporary table, rollback,
  cancelled sessions, backend loss and retry. The revision totals reflect the
  different histories.
- The extracted CLI regression failed with the previous fixture on pinned
  SQLx 0.9.0 and passed with the correction. The current workspace resolves
  SQLx 0.9.1.
- On PostgreSQL 18.7, all six CLI tests passed with SQLx 0.9.1 and a
  URL that supplied a nonresolving hostname plus a valid address override.
  This confirms the child receives the separate address where the driver
  supports it.
- Rust 1.99.1 passed `just lint` and `just test-docker`. The latter ran
  against PostgreSQL 19.0 (Docker Hub image digest
  `sha256:4ea94de574c17f0372722806c949757050fbb1cd7648410fe45d6bba275cc00e`)
  and reported 574 passed, seven ignored and zero failures across 93
  test and doc-test suites. The 22 migration regressions also passed on
  PostgreSQL 12.22 using SQLx, including the two revision-20 upgrade paths,
  legacy metadata repair, concurrent fresh installs and pinned-session faults.
- The admin UI source map offset guard, 14 release-adapter tests, TLS
  dependency isolation and mdBook build passed.

## TLS matrix follow-up

The first TLS 1.2 PR job received `before-reconnect` again where it expected
`after-reconnect`. Both reconnect regressions send the same initial payload
with channel names derived independently from the current wall-clock time.
An equal clock reading allows the parallel fixtures to share a channel.
The driver contract fixture now uses a process ID and atomic sequence for
its channels and listener application names. The reconnect assertions, TLS
verification and production drivers retain their original behavior.

## CLI startup and passfile follow-up

Resolved `PGOPTIONS` and passwords now reach the environment-only child.
SQLx resolves connection-string settings and passfile credentials before the
fixture builds the child command. Reusing the resolved password also preserves
connection-string precedence and avoids a second passfile lookup under a socket
path. TLS certificate settings still use their original values. The regression
failed before the change and passed with the correction on SQLx 0.9.0 and 0.9.1,
including a password with percent-encoded characters and a read-write startup
override.

The CLI lifecycle also passed against isolated PostgreSQL 18.7 over a Unix
socket with password authentication. Its only password source was a passfile
entry for the URL hostname, and its role defaulted to read-only transactions
until the URL startup override. After the review fixes, `just lint`,
`just test-docker` and mdBook passed. The Docker suite reported 575 passed
and seven ignored. The separate local runtime/driver matrix passed for
Tokio/SQLx, async-std/SQLx, and Tokio/tokio-postgres with 1,462 passing tests
and 17 ignored across the three configurations. Both TLS protocols passed
the isolated PostgreSQL 16 driver contract and connector tests with Rustls,
native TLS, and both features selected together.
