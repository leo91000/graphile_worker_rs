# Graphile Worker upstream audit — 2026-12-10

## Inspection and implementation checkpoints

| Reference | Verified value |
| --- | --- |
| Rust main at inspection | `e8d008dfb932bdbaaa1fac14cdc463a9fc413767` ([Rust #588](https://github.com/leo91000/graphile_worker_rs/pull/588)) |
| Last committed upstream inspection | `097ea4912a0e155814c6da8abc206da4c3f4256f` ([December 3 report](graphile-worker-js-upstream-2026-12-03.md), merged in #588) |
| Weekly inspection range | `097ea4912a0e155814c6da8abc206da4c3f4256f..097ea4912a0e155814c6da8abc206da4c3f4256f`, zero commits and zero file differences |
| Published stable | [v0.18.1](https://github.com/graphile/worker/releases/tag/v0.18.1), published December 1, 2026. The release tag, official main and npm `latest` gitHead each identify `097ea4912a0e155814c6da8abc206da4c3f4256f`. |
| Stable comparison rerun | `4cda192c5df254392a1dff350e5d73f7d2c18a85..097ea4912a0e155814c6da8abc206da4c3f4256f`, five first-parent deltas, 15 reachable commits and 11 changed files |
| Merged but unreleased | `v0.18.1..origin/main`, zero commits |

No local checkpoint or September 5 report was available in the checkout or
fetched history. The December 3 report and its November 26 predecessor are now
both on Rust main. The official main graph still contains 524 first-parent
commits from root `794f3320fc034456798535cd1866ddf08f6fb61d`, including that
root. The `0.13.x`, `0.15.x`, and `0.17.x` maintenance tips are all ancestors
of main. The historical [pre-0.13 ledger](graphile-worker-js-upstream-2026-11-26.md#historical-published-ledger-through-v0130),
[later historical ledger](graphile-worker-js-upstream-2026-11-19.md#historical-published-stable-ledger),
[0.16 ledger](graphile-worker-js-upstream-2026-10-22.md#broadened-published-stable-ledger-v0160v0166),
and [0.18 ledger](graphile-worker-js-upstream-2026-09-17.md#change-ledger)
retain their individual dispositions, including the 0.13.1 bridge and the
tag-only 0.14.0 packaging change. A fresh first-parent enumeration matched
all 524 commit IDs to the five ledger ranges (269, 104, 41, 105, and 5).
This week's source rechecks emphasize the stable patch, the newly landed Rust
ports, and the historical coverage limits.

## Published stable ledger

The v0.18.1 notes describe the named-queue fix. The complete stable tag
comparison also includes documentation, dependency, provisioning and package
maintenance. Side commits are grouped with the first-parent changes that
delivered them.

| Upstream change | Behavior and components | Rust disposition and evidence |
| --- | --- | --- |
| [#634](https://github.com/graphile/worker/pull/634) `7a2405b`, `29b73dc` | Yarn lockfile upgrades Joi from 17.11.0 to 17.13.7 and updates its transitive resolutions. | **Inapplicable.** Cargo resolves worker dependencies. The independent Rust admin UI lockfile contains no Joi. |
| [#652](https://github.com/graphile/worker/pull/652) `c2203f4`, `88434d2` | Node schema-dump CI uses a scoped apt keyring, runner-specific PostgreSQL repository, and pg_dump 14. | **Inapplicable.** Rust Test starts official PostgreSQL service containers for 14–18. Migration regressions load checked-in SQL fixtures and do not call pg_dump. |
| [#653](https://github.com/graphile/worker/pull/653) `b4f1b41`, `e2d84a6`, `d875b75`, `359b600` | Direct and batched completion/failure notify idle workers or pulse LocalQueue after a named queue is released. An inactive or stopping pool ignores nudges. Node tests preload backlogs and use direct and local fetch. | **Already landed.** Rust [#581](https://github.com/leo91000/graphile_worker_rs/pull/581) `9fb97f3` is on main. `src/runner/job_loop/direct.rs`, `src/runner/release`, and `src/batcher` continue direct slots until no ready job remains and count successful persisted named outcomes. `tests/queue_wakeup.rs` and `tests/queue_wakeup/mixed.rs` cover queue serialization, retryable and permanent failures, immediate and batched persistence, backlog priority, and shutdown. |
| [#653 packaging follow-ups](https://github.com/graphile/worker/pull/653) `1a16023`, `4fc9ddc`, `147f458` | Records the changeset, configures depcheck to ignore Changesets packages, and removes an unused import. | **Inapplicable.** Rust uses Cargo, Release-plz and Clippy. The functional wakeup is covered in the preceding row. |
| [#657](https://github.com/graphile/worker/pull/657) `b6d167b`, `7812265` | Documents TLS on Prisma Postgres and the distinction between enqueueing through a transaction pool and receiving LISTEN messages over a dedicated session. | **Already landed in Rust #588.** The [deployment guide](../src/operations/deployment.md#prisma-postgres) describes SQLx `verify-full`, the verifying tokio-postgres connector, direct/session connections for listeners and migration hooks, and polling-only mode. There was no live Prisma connection in this audit. |
| [#654](https://github.com/graphile/worker/pull/654) `097ea49`, `b581bf8` | Publishes the #653 changelog entry and bumps the npm package and compiled version constant. | **Inapplicable.** Rust uses Cargo versions and separate release automation. |

The merged-but-unreleased ledger is empty. The stable patch has no migration
or job-return SQL changes. Rust revisions 1–22 and upstream MIT attribution
were checked against the previous port and are preserved.

## Earlier ports rechecked on Rust main

| Upstream behavior | Current Rust evidence |
| --- | --- |
| Safe lifecycle observation and statement preparation ([#557](https://github.com/graphile/worker/pull/557), [#474](https://github.com/graphile/worker/pull/474)) | The observer implementation contains both construction and polling unwinds. `SqlxDatabase::with_prepared_statements(false)` passes through pooled calls and wrapped transactions. The driver contract inspects server statements. Outcome batchers use bounded channels and follow the failure policy below. |
| Named-queue batch serialization, identity use, and fetch optimization ([#622](https://github.com/graphile/worker/pull/622), [#623](https://github.com/graphile/worker/pull/623), [#627](https://github.com/graphile/worker/pull/627)) | Rust #524 and #547 are ancestors. `batch_get_jobs.rs` claims at most one candidate per named queue. SQL revisions 21–22 filter known identities and retain ordered key locks. `fetch_query_cache.rs` caps cached SQL shapes per thread and keeps job values as binds. `tests/upstream_sync.rs`, `tests/migrate/identity_upgrade.rs`, and `tests/superseded_recovery.rs` cover claim and upgrade behavior. |
| Cron retries and backfill, nested identifiers, and safe cleanup ([#544](https://github.com/graphile/worker/pull/544), [#543](https://github.com/graphile/worker/pull/543), [#463](https://github.com/graphile/worker/pull/463)) | Rust #514 remains on main. The recovery loop repeats registration/backfill with capped backoff and selects against shutdown. Cron parser regressions retain nested labels and whole-input checks. Cleanup tests cover referenced or locked queues and enforce cache freshness across concurrent task registrations. |
| SQL diagnostics, retry, queue names, and worker error forwarding ([#430](https://github.com/graphile/worker/pull/430), [#451](https://github.com/graphile/worker/pull/451), [#474](https://github.com/graphile/worker/pull/474)) | Rust #568, #576 and #582 remain on main. `tests/sql_retry.rs`, `tests/run_once/fetch_errors.rs`, `tests/queue_names.rs`, and the driver tests cover opt-in SQL retries, preservation of native error sources, queue-name results, and claim return after a fetch failure. |
| Live migration notices and programmatic cron ([#361](https://github.com/graphile/worker/pull/361), [#386](https://github.com/graphile/worker/pull/386), [#393](https://github.com/graphile/worker/pull/393), [#272](https://github.com/graphile/worker/pull/272), [#365](https://github.com/graphile/worker/pull/365)) | Rust #585 remains on main after the `time` conversion. `tests/migrate` covers transactional migration notices and concurrent schema install. `tests/cron/recovery.rs` and `tests/cron/timezone.rs` cover matcher/backfill consistency, cancellation, and UTC/local boundaries. |
| Pinned migration callbacks ([#386](https://github.com/graphile/worker/pull/386), [#393](https://github.com/graphile/worker/pull/393)) | **Confirmed landed in Rust #588.** `WorkerOptions`, `WorkerUtils` and the migrator call the same hook implementation. The SQLx pinned lease closes on drop and tokio-postgres detaches the client. `tests/migrate/hooks.rs` exercises backend identity and temporary state across revisions, failure after rollback, cancelled locks, and backend loss. [ADR 0008](../adr/0008-pinned-migration-sessions.md) documents the API. |
| Standard PostgreSQL environment variables for the CLI ([#139](https://github.com/graphile/worker/pull/139)) | **Confirmed landed in Rust #588.** `crates/graphile-worker-cli/src/connection.rs` uses SQLx PG settings when `PGDATABASE` is present and neither the flag nor `DATABASE_URL` supplies a URL. The lifecycle regression checks precedence and the environment-only child. The fixture retains SSL options, startup options, resolved password and the address that SQLx kept separate. The library uses explicit connections. |

The previous PR was approved on final head `c669c7ec52f9635e9a18df6959c9df41f491f74f`.
At the merge SHA, [Check](https://github.com/leo91000/graphile_worker_rs/actions/runs/47086928309),
[Test](https://github.com/leo91000/graphile_worker_rs/actions/runs/47086928295),
[Coverage](https://github.com/leo91000/graphile_worker_rs/actions/runs/47086928232)
and [Docs](https://github.com/leo91000/graphile_worker_rs/actions/runs/47086928371)
each passed. Test includes PostgreSQL 14–18 and TLS 1.2/1.3. All four driver/TLS
coverage configurations passed. These are checks on the baseline for this audit.

## Open upstream proposals

All entries below are open. #667 and #668 are newly tracked. The changed heads
for #648 and #649 were also reviewed. The
[December 3 tracking ledger](graphile-worker-js-upstream-2026-12-03.md#open-upstream-proposals)
retains the previous source comparisons.

| PR and head | Tracking disposition |
| --- | --- |
| [#633](https://github.com/graphile/worker/pull/633) `13679fe` | Explicit Node migration entrypoints and releaser lifetime. Rust worker initialization and the explicit migrator already share session/hook cleanup under ADR 0008. |
| [#637](https://github.com/graphile/worker/pull/637) `3925e59`, [#656](https://github.com/graphile/worker/pull/656) `95cb946` | Rejected task lookup cache entries. Rust awaits results before sharing task details and guards cleanup refresh against concurrent registrations. |
| [#659](https://github.com/graphile/worker/pull/659) `4c87a52`, [#660](https://github.com/graphile/worker/pull/660) `9aaad1f` | Weak keys for the process-global Node task identifier cache. Rust `SharedTaskDetails` is an Arc owned by worker/utility handles. The bounded fetch cache holds SQL text only. |
| [#642](https://github.com/graphile/worker/pull/642) `6c6b578` | Upstream sponsorship content. Rust has independent funding metadata. |
| [#643](https://github.com/graphile/worker/pull/643) `11201b5` | Unbatched outcome errors. Rust awaits direct and closed-channel fallback persistence, forwarding the error after draining active work. |
| [#644](https://github.com/graphile/worker/pull/644) `7db0b5f` | Keyed producer contention. Current Rust SQL serializes keyed producers taking its ordered advisory locks and preserves diagnostics for a missing result. The upstream revision-20 SQL has no corresponding advisory lock. Shared producers calling the installed Rust function use its locks. Arbitrary mixed SQL entrypoints have no verified locking agreement. |
| [#645](https://github.com/graphile/worker/pull/645) `0a77c07` | Node batch-loop retry/reset and fatal-pool policy. Rust uses bounded channels, optional autocommit SQL retries and per-job failure fallback. A final merge or a reproduced independent Rust fault would reopen the policy decision. |
| [#646](https://github.com/graphile/worker/pull/646) `315cff8` | Keyed insert/claim, array retry and superseded-row cleanup semantics. Rust preserves retirement markers, return ownership and explicit rescheduling. A final merge would trigger comparison of partial outcomes and upgrade behavior. |
| [#647](https://github.com/graphile/worker/pull/647) `1bf3da1` | Node dependency updates. The independent Rust UI has the overlapping source-map-js 1.2.2 fix checked by the source-map offset regression. |
| [#648](https://github.com/graphile/worker/pull/648) `e911778` | Runner promise rejection after pool or cron failure. Rust returns worker errors after draining. ADR 0001 defines cron's capped-backoff recovery policy. |
| [#649](https://github.com/graphile/worker/pull/649) `ce8d56e` | Dedicated Node LocalQueue documentation. The Rust guide describes queue count, jitter, claim ownership, delay, and recovery. |
| [#655](https://github.com/graphile/worker/pull/655) `e805e3e` | URL-safe Node task-file loading. Rust registers compiled handlers by identifier and has no corresponding import path. |
| [#664](https://github.com/graphile/worker/pull/664) `f6bb5d7` | More coordinated Node first-install race coverage. Rust tests four concurrent fresh installs plus a controlled migration-ledger insert clash. |
| [#666](https://github.com/graphile/worker/pull/666) `a65c4fd` | Opt-in listener default, new SQL revision and producer/GUC notification selection. Rust has polling-only workers and defaults to listening. A final merge would require rechecking SQL signatures and writer behavior separately from listener options. |
| [#667](https://github.com/graphile/worker/pull/667) `0c38317` | Single and batch enqueue on a caller-owned PostgreSQL transaction. Rust provides both through `WorkerUtils::with_executor`. The driver tests in `tests/sqlx_driver_paths/transactions.rs` and `tests/tokio_postgres_driver_args/job_addition.rs` verify rollback. The cleanup regression in `tests/worker_utils_cleanup/task_races.rs` verifies that the shared database transaction can commit a single enqueue and a batch enqueue, and checks that both jobs persist. |
| [#668](https://github.com/graphile/worker/pull/668) `28a3e1c` | Node shutdown can manually release a client and its in-flight LISTEN error can release the same client again. SQLx owns a `PgListener` through subscribe, and the native driver owns the PostgreSQL client and connection stream. Neither uses Node's explicit pool-release callback. The native driver contract kills a subscribed backend and verifies resubscription. A late initial LISTEN error during shutdown has not been tested with the exact upstream fault fixture. |

#640 and #651 remain closed without merge. The previously deferred braces
advisory remains withdrawn as of October 23, 2026. The independent admin UI
locks braces 3.0.3 as a development dependency. [Advisory record](https://github.com/advisories/GHSA-vfj7-8cjw-p6xm)

## Retained compatibility limits and unblock conditions

- **Cron day fields, weekday stepping and typed payloads.** The upstream
  restricted day-field OR rule can add executions to deployed Rust schedules.
  Rust preserves conjunction and its typed weekday calculation. ADR 0007
  provides per-entry predicates and keeps scalar and array payloads available
  to typed handlers. An opt-in versioned calendar format and typed envelope
  contract would be needed to adopt the upstream defaults.
- **Migration middleware.** The earlier missing session callbacks are now
  covered through #588. Rust controls the ledger, transactions and compatibility
  checks. The upstream continuation can skip the migrator and access mutable
  plugin configuration. Rust callbacks require a direct/session connection,
  or a custom driver implementing the pinned session contract. ADR 0008
  records these requirements.
- **Mixed-runtime writes and retirement.** The revision-20 SQL fixture runs an
  isolated upgrade with real existing jobs. Node v0.18.1 retains the same
  LocalQueue return statement as v0.18.0, which decrements attempts regardless
  of Rust's retirement marker. Current Rust locks rows before reading
  retirement markers in a separate statement. Shared recovery SQL is
  marker-aware, but safe mixed-runtime job returns require every return
  implementation to honor the marker. The differential below reproduces
  the issue on an actual revision-22 schema. Proving compatibility more broadly
  requires agreement on migration ownership, installed producer/return
  functions, and shared-schema fixtures for lock contention, partial writes
  and stale-worker recovery. Historical pre-22 rows still require evidence or
  explicit operator selection to distinguish retirement from final attempts.
  The compatibility guide names the v0.18.1 limitation and requires
  marker-aware return paths for every worker sharing a retirement-enabled
  schema, including Rust workers.
- **Retry and listener policy.** Rust's per-statement retries are opt-in and
  preserve uncertain I/O outcomes for the caller. Cron has its separate
  recoverable-error policy. Batch exits and driver-specific listener
  reconnection have separate contracts. The historical #645 and #646 policy
  gaps remain accurately tracked as open upstream proposals. Testing Prisma,
  Cloud SQL Proxy or a mixed-version deployment would require configured
  isolated instances of each topology. The CI matrix and local database
  fixtures cover the declared configurations recorded here.
- **Capabilities.** ADR 0004's separate capability negotiation needs a public
  taxonomy and rollout contract. Rust already supports accepted labels,
  forbidden labels and an opt-in allowlist as routing predicates.

## Validation

- Ran the pinned npm packages `graphile-worker@0.18.0` and
  `graphile-worker@0.18.1` on Node 24.21.0 in separate PostgreSQL 18.7 databases
  with eight preloaded jobs in one named queue, three worker slots, a 60-second
  poll interval, a five-second observation bound, and no inserts after start.
  With direct fetch and one LocalQueue (size five), respectively, v0.18.0 left
  six and seven rows. v0.18.1 drained all eight in both modes. Peak handler
  concurrency was one and queue locks were clear after stop in all four cases.
- Compiled the Rust main baseline using its Rust 1.99.1 pin. On the same
  PostgreSQL 18.7 instance, the existing Rust named-queue regressions used
  independent databases and the same backlog/poll bounds. They also exercise
  two local queues, batching, backoff, permanent failure, priority, and
  shutdown.
- Compared the actual npm v0.18.1 `returnJobs` function and Rust
  `_private_return_jobs` in two separately migrated revision-22 databases.
  Each case added a keyed job with a maximum of one attempt, set the job and
  queue ownership to a fixture worker, then replaced the job by key. Both
  implementations cleared both locks and left the marker. Rust left attempts
  at one and kept the retired job unavailable. Node decremented attempts to
  zero and made the retired job available. This fixture exercises the return
  boundary without running two workers concurrently.
- `just lint` and `just test-docker` passed. The Docker suite used PostgreSQL
  19.0 and reported 575 passing tests and seven ignored across 91 suites.
  The PostgreSQL 18.7 rerun passed all eight named-queue regressions and all
  five retirement/recovery regressions. All 22 migration tests passed on
  PostgreSQL 12.22, including both revision-20 upgrade paths, pinned-session
  faults, first-install contention and committed notifications.
- mdBook 0.4.52, the admin UI source-map regression, the 14 release-adapter
  Python tests, TLS feature isolation, and `git diff --check` also passed.
- On PostgreSQL 18.7, the focused migration, named-queue, and retirement suites
  passed on async-std/SQLx (35 tests) and Tokio/tokio-postgres (33 tests).
  Both runs skipped the manual backlog benchmark. The tokio-postgres run
  did not include two tests gated on the SQLx feature.
  `migration_execute_supports_sqlx_transaction` checks migration execution
  inside a caller-owned SQLx transaction.
  `running_schema_check_is_bounded_while_waiting_for_a_connection` checks the
  schema-check deadline with a saturated SQLx pool.
