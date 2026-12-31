# Changelog

## [0.15.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.15.0...graphile_worker-v0.15.1) - 2026-12-31

### Added

- synchronize migration hooks and PostgreSQL connections ([#588](https://github.com/leo91000/graphile_worker_rs/pull/588))

### Fixed

- apply PostgreSQL backoff when returning expired local queue jobs ([#594](https://github.com/leo91000/graphile_worker_rs/pull/594))
- synchronize upstream PostgreSQL retry and shutdown behavior ([#591](https://github.com/leo91000/graphile_worker_rs/pull/591))

### Other

- clarify overlapping keyed jobs and record the December 24 upstream audit ([#592](https://github.com/leo91000/graphile_worker_rs/pull/592))
- record upstream synchronization audit for 2026-12-10 ([#590](https://github.com/leo91000/graphile_worker_rs/pull/590))

## [0.15.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.14.2...graphile_worker-v0.15.0) - 2026-11-23

### Added

- port historical migration and cron behavior ([#585](https://github.com/leo91000/graphile_worker_rs/pull/585))

### Other

- [**breaking**] Replace Chrono with time ([#587](https://github.com/leo91000/graphile_worker_rs/pull/587))
- record upstream synchronization audit for 2026-11-12 ([#583](https://github.com/leo91000/graphile_worker_rs/pull/583))

## [0.14.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.14.1...graphile_worker-v0.14.2) - 2026-11-10

### Added

- port upstream SQL retries and maintenance helpers ([#576](https://github.com/leo91000/graphile_worker_rs/pull/576))

### Fixed

- *(database)* Retain native PostgreSQL error sources ([#582](https://github.com/leo91000/graphile_worker_rs/pull/582))
- wake workers after named queue outcomes ([#581](https://github.com/leo91000/graphile_worker_rs/pull/581))
- preserve run-once persistence errors and server diagnostics ([#568](https://github.com/leo91000/graphile_worker_rs/pull/568))

### Other

- record upstream synchronization audit for 2026-10-29 ([#580](https://github.com/leo91000/graphile_worker_rs/pull/580))
- document scheduling jobs without a worker ([#579](https://github.com/leo91000/graphile_worker_rs/pull/579))
- *(deps)* update all non-major dependencies ([#574](https://github.com/leo91000/graphile_worker_rs/pull/574))
- *(deps)* update dependency @iconify-json/lucide to v1.2.146 ([#572](https://github.com/leo91000/graphile_worker_rs/pull/572))
- *(deps)* update dependency @iconify-json/lucide to v1.2.145 ([#571](https://github.com/leo91000/graphile_worker_rs/pull/571))
- *(deps)* update rust to v1.99.1 ([#570](https://github.com/leo91000/graphile_worker_rs/pull/570))
- *(deps)* update dependency node to v24.22.0 ([#567](https://github.com/leo91000/graphile_worker_rs/pull/567))
- *(deps)* update all non-major dependencies ([#566](https://github.com/leo91000/graphile_worker_rs/pull/566))
- *(deps)* update all non-major dependencies ([#565](https://github.com/leo91000/graphile_worker_rs/pull/565))
- *(deps)* update dependency @iconify-json/lucide to v1.2.143 ([#564](https://github.com/leo91000/graphile_worker_rs/pull/564))
- *(deps)* update all non-major dependencies ([#561](https://github.com/leo91000/graphile_worker_rs/pull/561))

## [0.14.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.14.0...graphile_worker-v0.14.1) - 2026-10-11

### Added

- add optional job flag allowlists ([#562](https://github.com/leo91000/graphile_worker_rs/pull/562))

### Other

- *(deps)* update all non-major dependencies ([#560](https://github.com/leo91000/graphile_worker_rs/pull/560))
- *(deps)* update all non-major dependencies ([#558](https://github.com/leo91000/graphile_worker_rs/pull/558))

## [0.14.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.9...graphile_worker-v0.14.0) - 2026-10-08

### Added

- add accepted flag routing ([#546](https://github.com/leo91000/graphile_worker_rs/pull/546))

### Fixed

- [**breaking**] make task cleanup safe against concurrent inserts and cache updates ([#554](https://github.com/leo91000/graphile_worker_rs/pull/554))
- propagate completion errors and reject late batcher requests ([#557](https://github.com/leo91000/graphile_worker_rs/pull/557))

### Other

- avoid repeated job scans during queue and task cleanup ([#555](https://github.com/leo91000/graphile_worker_rs/pull/555))

## [0.13.9](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.8...graphile_worker-v0.13.9) - 2026-10-08

### Fixed

- drain job slots and preserve recovery through shutdown ([#549](https://github.com/leo91000/graphile_worker_rs/pull/549))
- prevent queue cleanup from stranding newly added jobs ([#548](https://github.com/leo91000/graphile_worker_rs/pull/548))

## [0.13.8](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.7...graphile_worker-v0.13.8) - 2026-10-08

### Fixed

- retry failed worker heartbeats ([#545](https://github.com/leo91000/graphile_worker_rs/pull/545))

### Other

- record upstream audit and cron clock compatibility ([#547](https://github.com/leo91000/graphile_worker_rs/pull/547))
- *(deps)* update all non-major dependencies ([#543](https://github.com/leo91000/graphile_worker_rs/pull/543))

## [0.13.7](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.6...graphile_worker-v0.13.7) - 2026-10-06

### Fixed

- honor the configured timezone when matching cron schedules ([#537](https://github.com/leo91000/graphile_worker_rs/pull/537))

### Other

- *(deps)* update rust crate leptos to 0.8.22 ([#540](https://github.com/leo91000/graphile_worker_rs/pull/540))
- *(deps)* update dependency @iconify-json/lucide to v1.2.140 ([#539](https://github.com/leo91000/graphile_worker_rs/pull/539))
- *(deps)* update rust crate tokio to 1.53.2 ([#538](https://github.com/leo91000/graphile_worker_rs/pull/538))
- *(deps)* update all non-major dependencies ([#536](https://github.com/leo91000/graphile_worker_rs/pull/536))
- *(deps)* update all non-major dependencies ([#533](https://github.com/leo91000/graphile_worker_rs/pull/533))

## [0.13.6](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.5...graphile_worker-v0.13.6) - 2026-09-29

### Fixed

- enable TLS for tokio-postgres queries and notifications ([#531](https://github.com/leo91000/graphile_worker_rs/pull/531))
- strengthen release validation and workflow isolation
- validate release APIs across supported feature sets
- yield during cron catch-up and backfill
- backport cron recovery and queue cleanup fixes

### Other

- *(deps)* update dependency @iconify-json/tabler to v1.2.41 ([#530](https://github.com/leo91000/graphile_worker_rs/pull/530))
- *(deps)* update rust crate leptos to 0.8.21 ([#528](https://github.com/leo91000/graphile_worker_rs/pull/528))
- *(deps)* update all non-major dependencies ([#527](https://github.com/leo91000/graphile_worker_rs/pull/527))
- refresh upstream ports with release validation repair
- *(deps)* update dependency @iconify-json/lucide to v1.2.134 ([#525](https://github.com/leo91000/graphile_worker_rs/pull/525))
- *(deps)* update rust crate syn to 3.0.6 ([#523](https://github.com/leo91000/graphile_worker_rs/pull/523))
- *(deps)* update dependency @iconify-json/lucide to v1.2.133 ([#522](https://github.com/leo91000/graphile_worker_rs/pull/522))
- *(deps)* update rust crate clap to 4.6.7 ([#521](https://github.com/leo91000/graphile_worker_rs/pull/521))
- *(deps)* lock file maintenance ([#520](https://github.com/leo91000/graphile_worker_rs/pull/520))
- *(deps)* update dependency @iconify-json/lucide to v1.2.132 ([#519](https://github.com/leo91000/graphile_worker_rs/pull/519))
- *(deps)* update dependency @iconify-json/lucide to v1.2.131 ([#518](https://github.com/leo91000/graphile_worker_rs/pull/518))
- *(deps)* update rust crate uuid to 1.26.1 ([#517](https://github.com/leo91000/graphile_worker_rs/pull/517))
- *(deps)* update dependency node to v24.21.0 ([#516](https://github.com/leo91000/graphile_worker_rs/pull/516))
- *(deps)* update dependency @iconify-json/lucide to v1.2.130 ([#515](https://github.com/leo91000/graphile_worker_rs/pull/515))
- express cron recovery completion invariants
- *(deps)* update all non-major dependencies ([#513](https://github.com/leo91000/graphile_worker_rs/pull/513))
- *(deps)* update rust to v1.98.1 ([#512](https://github.com/leo91000/graphile_worker_rs/pull/512))
- *(deps)* update dependency @iconify-json/lucide to v1.2.129 ([#511](https://github.com/leo91000/graphile_worker_rs/pull/511))
- *(deps)* update dependency @iconify-json/lucide to v1.2.128 ([#510](https://github.com/leo91000/graphile_worker_rs/pull/510))
- *(deps)* update dependency @iconify-json/lucide to v1.2.127 ([#509](https://github.com/leo91000/graphile_worker_rs/pull/509))
- *(deps)* update all non-major dependencies ([#508](https://github.com/leo91000/graphile_worker_rs/pull/508))
- *(deps)* update all non-major dependencies ([#507](https://github.com/leo91000/graphile_worker_rs/pull/507))
- *(deps)* update rust crate uuid to 1.25.0 ([#506](https://github.com/leo91000/graphile_worker_rs/pull/506))
- *(deps)* update dependency @iconify-json/lucide to v1.2.125 ([#505](https://github.com/leo91000/graphile_worker_rs/pull/505))
- *(deps)* update rust to v1.98.0 ([#504](https://github.com/leo91000/graphile_worker_rs/pull/504))
- *(deps)* update dependency @iconify-json/lucide to v1.2.124 ([#503](https://github.com/leo91000/graphile_worker_rs/pull/503))
- *(deps)* update rust crate uuid to 1.24.1 ([#502](https://github.com/leo91000/graphile_worker_rs/pull/502))
- *(deps)* update rust crate futures to 0.3.34 ([#501](https://github.com/leo91000/graphile_worker_rs/pull/501))
- *(deps)* update dependency @iconify-json/lucide to v1.2.123 ([#500](https://github.com/leo91000/graphile_worker_rs/pull/500))
- *(deps)* update all non-major dependencies ([#499](https://github.com/leo91000/graphile_worker_rs/pull/499))
- *(deps)* update all non-major dependencies ([#498](https://github.com/leo91000/graphile_worker_rs/pull/498))
- *(deps)* update all non-major dependencies ([#497](https://github.com/leo91000/graphile_worker_rs/pull/497))
- *(deps)* lock file maintenance ([#496](https://github.com/leo91000/graphile_worker_rs/pull/496))
- *(deps)* update rust crate clap to 4.6.5 ([#495](https://github.com/leo91000/graphile_worker_rs/pull/495))
- *(deps)* update dependency @iconify-json/lucide to v1.2.121 ([#494](https://github.com/leo91000/graphile_worker_rs/pull/494))
- *(deps)* update dependency node to v24.18.1 ([#493](https://github.com/leo91000/graphile_worker_rs/pull/493))
- *(deps)* update dependency @iconify-json/tabler to v1.2.38 ([#492](https://github.com/leo91000/graphile_worker_rs/pull/492))
- *(deps)* update rust crate syn to 3.0.3 ([#491](https://github.com/leo91000/graphile_worker_rs/pull/491))
- *(deps)* update rust crate syn to v3
- *(deps)* update rust crate event-listener to 5.4.2 ([#490](https://github.com/leo91000/graphile_worker_rs/pull/490))
- *(deps)* update dependency @iconify-json/lucide to v1.2.120 ([#489](https://github.com/leo91000/graphile_worker_rs/pull/489))
- *(deps)* update actions/setup-node action to v7
- *(deps)* update dependency @iconify-json/lucide to v1.2.119 ([#487](https://github.com/leo91000/graphile_worker_rs/pull/487))
- *(deps)* update rust crate base64 to 0.23.0 ([#486](https://github.com/leo91000/graphile_worker_rs/pull/486))
- *(deps)* update all non-major dependencies ([#485](https://github.com/leo91000/graphile_worker_rs/pull/485))
- *(deps)* update rust crate tokio-util to 0.7.19 ([#484](https://github.com/leo91000/graphile_worker_rs/pull/484))
- *(deps)* update all non-major dependencies ([#481](https://github.com/leo91000/graphile_worker_rs/pull/481))

## [0.13.5](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.4...graphile_worker-v0.13.5) - 2026-07-19

### Added

- support custom WorkerUtils executors

### Fixed

- use SPDX license = "MIT" instead of license-file ([#473](https://github.com/leo91000/graphile_worker_rs/pull/473))

### Other

- cover WorkerUtils executor paths
- *(deps)* update all non-major dependencies ([#479](https://github.com/leo91000/graphile_worker_rs/pull/479))
- *(deps)* update rust crate futures to 0.3.33 ([#478](https://github.com/leo91000/graphile_worker_rs/pull/478))
- *(deps)* update all non-major dependencies ([#476](https://github.com/leo91000/graphile_worker_rs/pull/476))
- *(deps)* update rust crate tokio to 1.53.0 ([#475](https://github.com/leo91000/graphile_worker_rs/pull/475))
- *(deps)* update all non-major dependencies ([#474](https://github.com/leo91000/graphile_worker_rs/pull/474))
- *(deps)* update all non-major dependencies ([#472](https://github.com/leo91000/graphile_worker_rs/pull/472))
- *(deps)* update dependency @iconify-json/lucide to v1.2.117 ([#471](https://github.com/leo91000/graphile_worker_rs/pull/471))
- *(deps)* update rust crate uuid to 1.23.5 ([#469](https://github.com/leo91000/graphile_worker_rs/pull/469))

## [0.13.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.3...graphile_worker-v0.13.4) - 2026-07-10

### Fixed

- handle concurrent migrations

### Other

- harden local queue shutdown timing
- *(deps)* update rust to v1.97.0 ([#466](https://github.com/leo91000/graphile_worker_rs/pull/466))
- run migration concurrency test on worker threads
- cover concurrent migration branches
- *(deps)* update dependency @iconify-json/lucide to v1.2.116 ([#464](https://github.com/leo91000/graphile_worker_rs/pull/464))
- *(deps)* update rust crate rand to 0.10.2 ([#463](https://github.com/leo91000/graphile_worker_rs/pull/463))
- *(deps)* update rust to v1.96.1 ([#462](https://github.com/leo91000/graphile_worker_rs/pull/462))
- *(deps)* update all non-major dependencies ([#461](https://github.com/leo91000/graphile_worker_rs/pull/461))
- *(deps)* update actions/checkout action to v7

## [0.13.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.2...graphile_worker-v0.13.3) - 2026-06-27

### Added

- support custom worker shutdown signals

### Other

- remove flaky pulse timing cutoff
- coalesce job signal fanout
- cover notification delivery toggle
- Allow disabling LISTEN for notifications
- *(deps)* update rust crate anyhow to 1.0.103 ([#458](https://github.com/leo91000/graphile_worker_rs/pull/458))
- *(deps)* update rust crate leptos to 0.8.20 ([#457](https://github.com/leo91000/graphile_worker_rs/pull/457))
- *(deps)* update all non-major dependencies ([#454](https://github.com/leo91000/graphile_worker_rs/pull/454))
- *(deps)* update all non-major dependencies ([#453](https://github.com/leo91000/graphile_worker_rs/pull/453))
- *(deps)* update all non-major dependencies to 1.0.46 ([#452](https://github.com/leo91000/graphile_worker_rs/pull/452))
- *(deps)* update all non-major dependencies to v1.2.114 ([#451](https://github.com/leo91000/graphile_worker_rs/pull/451))
- *(deps)* update codecov/codecov-action action to v7
- *(deps)* update all non-major dependencies to v24.17.0 ([#450](https://github.com/leo91000/graphile_worker_rs/pull/450))
- fix README badges
- remove stale guide deployment note
- add mdBook documentation site
- *(deps)* update all non-major dependencies to 2.0.118 ([#449](https://github.com/leo91000/graphile_worker_rs/pull/449))
- *(deps)* update all non-major dependencies to v1.2.113 ([#447](https://github.com/leo91000/graphile_worker_rs/pull/447))
- cover worker shutdown config debug output
- *(deps)* lock file maintenance ([#445](https://github.com/leo91000/graphile_worker_rs/pull/445))
- *(deps)* update all non-major dependencies to v1.2.112 ([#443](https://github.com/leo91000/graphile_worker_rs/pull/443))
- *(deps)* update all non-major dependencies ([#441](https://github.com/leo91000/graphile_worker_rs/pull/441))

## [0.13.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.1...graphile_worker-v0.13.2) - 2026-06-09

### Added

- support opentelemetry 0.32
- *(recovery)* add sweep-stale-workers CLI and admin UI panel
- *(recovery)* add worker heartbeat recovery and shutdown job return

### Fixed

- reject mixed opentelemetry feature versions
- accept raw schema inputs in query APIs
- *(recovery)* harden worker recovery

### Other

- harden local queue timing flakes
- *(deps)* update all non-major dependencies to 1.23.3 ([#440](https://github.com/leo91000/graphile_worker_rs/pull/440))
- *(deps)* update all non-major dependencies ([#439](https://github.com/leo91000/graphile_worker_rs/pull/439))
- check opentelemetry 0.32 in CI
- remove duplicate utility span labels
- label query add job spans
- move trace injection to query inserts
- clarify schema input test
- cover schema input compatibility
- add root worker utils example
- split worker utils and recovery crates
- split sql queries crate
- *(deps)* lock file maintenance ([#436](https://github.com/leo91000/graphile_worker_rs/pull/436))
- raise patch coverage for admin cleanup PR
- split shutdown config and migration registry
- split migration sql module
- clean up migration loading
- make throughput benchmark fail fast
- clean worker architecture
- split large modules and tests
- split worker utilities and runner sources
- clean up recovery architecture
- Extract admin API and split recovery modules
- *(recovery)* macroize recovery hook event
- *(recovery)* normalize recovery test SQL
- *(recovery)* address review feedback
- *(recovery)* cover recovery helper paths
- *(ci)* skip Codecov CLI validation
- *(recovery)* document and test recovery behavior
- *(deps)* lock file maintenance ([#431](https://github.com/leo91000/graphile_worker_rs/pull/431))
- *(deps)* update all non-major dependencies to 0.4.45 ([#432](https://github.com/leo91000/graphile_worker_rs/pull/432))
- *(deps)* update dependency @iconify-json/lucide to v1.2.111 ([#430](https://github.com/leo91000/graphile_worker_rs/pull/430))
- *(deps)* update all non-major dependencies ([#429](https://github.com/leo91000/graphile_worker_rs/pull/429))
- *(deps)* lock file maintenance ([#428](https://github.com/leo91000/graphile_worker_rs/pull/428))
- *(deps)* update all non-major dependencies ([#423](https://github.com/leo91000/graphile_worker_rs/pull/423))
- isolate escape identifier parity test
- match listener identifier escaping
- escape identifiers without database query
- address sqlx upgrade review comments
- cover sqlx migration transaction executor
- migrate to sqlx 0.9

## [0.13.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.13.0...graphile_worker-v0.13.1) - 2026-05-23

### Fixed

- stabilize local queue init hook test
- support mutable tokio-postgres transactions
- accept transaction executors for add_job

### Other

- cover native executor argument queries
- remove driver-specific executor probing
- *(deps)* update dependency @iconify-json/lucide to v1.2.109 ([#421](https://github.com/leo91000/graphile_worker_rs/pull/421))
- *(deps)* lock file maintenance ([#420](https://github.com/leo91000/graphile_worker_rs/pull/420))
- *(deps)* update dependency @iconify-json/lucide to v1.2.108 ([#419](https://github.com/leo91000/graphile_worker_rs/pull/419))
- *(deps)* update rust crate serde_qs to 1.1.2 ([#418](https://github.com/leo91000/graphile_worker_rs/pull/418))

## [0.13.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.12.0...graphile_worker-v0.13.0) - 2026-05-12

### Added

- add embedded admin UI
- add batch job processing

### Fixed

- collapse nested else/if in streams.rs select loop
- replace non-existent i-lucide-key-x icon
- address admin UI review feedback
- use prebuilt admin UI assets
- address admin UI review edges
- handle admin job lookup edges
- address admin UI PR feedback
- address PR review feedback
- address batch API review comments

### Other

- Create FUNDING.yml
- *(deps)* update all non-major dependencies
- keep admin UI server out of coverage
- organize admin UI and workspace deps
- split admin UI client modules
- exclude wasm client from coverage export
- make run_once wait deterministic
- cover runner failure test driver
- fix admin UI build script link
- fix coverage gate and PR feedback
- fix Codecov coverage gate
- document branch and PR naming rules
- upload release binaries
- add CLI crate and prefix crate folders
- improve coverage for project gate
- harden cron backfill wait
- improve batch patch coverage
- stabilize CI coverage checks

## [0.12.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.11.4...graphile_worker-v0.12.0) - 2026-05-11

### Added

- add reusable job definitions
- accept crontab text in with_cron
- add typed cron API
- support multiple postgres drivers
- add async runtime support

### Fixed

- reconnect tokio-postgres listener
- drain jobs across local queues
- address postgres driver review feedback
- keep OpenTelemetry dependencies compatible
- address local queue review comments
- address follow-up review comments
- address throughput PR review comments
- address remaining review feedback
- address runtime review follow-ups
- reject zero runtime intervals
- preserve notify broadcast semantics
- preserve runtime task semantics
- remove blocking notify mutex
- make runtime fallback explicit
- address async runtime review feedback
- update rand trait imports for 0.10

### Other

- deflake hook terminal assertions
- reduce workflow runtime
- address cron api review comments
- *(deps)* update all non-major dependencies ([#407](https://github.com/leo91000/graphile_worker_rs/pull/407))
- upload combined coverage report
- restore coverage above 90 percent
- *(deps)* update all non-major dependencies ([#406](https://github.com/leo91000/graphile_worker_rs/pull/406))
- clarify local queue throughput tuning
- support concurrent local queues
- increase project coverage
- improve perf PR coverage
- reuse batcher timeout futures
- dispatch jobs through worker loops
- run task handlers inline
- improve worker throughput
- *(deps)* update all non-major dependencies ([#403](https://github.com/leo91000/graphile_worker_rs/pull/403))
- remove cfg-if dependency
- *(deps)* update rust crate tokio to 1.52.2 ([#401](https://github.com/leo91000/graphile_worker_rs/pull/401))
- *(deps)* update rust crate tokio to 1.52.1 ([#400](https://github.com/leo91000/graphile_worker_rs/pull/400))
- *(deps)* update rust crate uuid to 1.23.1 ([#399](https://github.com/leo91000/graphile_worker_rs/pull/399))
- *(deps)* update rust crate tokio to 1.52.0 ([#398](https://github.com/leo91000/graphile_worker_rs/pull/398))
- *(deps)* update rust crate rand to 0.10.1 ([#397](https://github.com/leo91000/graphile_worker_rs/pull/397))
- *(deps)* update rust crate tokio to 1.51.1 ([#396](https://github.com/leo91000/graphile_worker_rs/pull/396))
- *(deps)* update rust crate serde_qs to 1.1.1 ([#395](https://github.com/leo91000/graphile_worker_rs/pull/395))
- *(deps)* update codecov/codecov-action action to v6
- *(deps)* update rust crate tokio to 1.51.0 ([#394](https://github.com/leo91000/graphile_worker_rs/pull/394))
- *(deps)* update rust crate uuid to 1.23.0 ([#392](https://github.com/leo91000/graphile_worker_rs/pull/392))
- *(deps)* update rust crate serde_qs to 1.1.0 ([#391](https://github.com/leo91000/graphile_worker_rs/pull/391))
- *(deps)* update rust crate tracing-subscriber to 0.3.23 ([#390](https://github.com/leo91000/graphile_worker_rs/pull/390))
- *(deps)* update rust crate once_cell to 1.21.4 ([#389](https://github.com/leo91000/graphile_worker_rs/pull/389))
- *(deps)* update rust crate uuid to 1.22.0 ([#388](https://github.com/leo91000/graphile_worker_rs/pull/388))
- *(deps)* update rust crate quote to 1.0.45 ([#387](https://github.com/leo91000/graphile_worker_rs/pull/387))
- *(deps)* update rust crate tokio to 1.50.0 ([#386](https://github.com/leo91000/graphile_worker_rs/pull/386))
- *(deps)* update all non-major dependencies
- Update LICENSE.md

## [0.11.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.11.3...graphile_worker-v0.11.4) - 2026-02-25

### Fixed

- add missing copyright notice to MIT license
- update repository links in all crate manifests

### Other

- add project copyright notice to license
- Fix repository link

## [0.11.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.11.2...graphile_worker-v0.11.3) - 2026-02-15

### Fixed

- eliminate add_jobs key race with transaction locks

### Other

- *(deps)* update rust crate serde_qs to v1
- *(deps)* update rust crate json5 to 1.3.1 ([#375](https://github.com/leo91000/graphile_worker_rs/pull/375))
- *(deps)* update rust crate anyhow to 1.0.101 ([#374](https://github.com/leo91000/graphile_worker_rs/pull/374))

## [0.11.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.11.1...graphile_worker-v0.11.2) - 2026-02-04

### Fixed

- refresh task identifiers for ctx cleanup

### Other

- stabilize local queue hook checks
- drop gc task identifiers repro example
- *(deps)* update rust crate uuid to 1.20.0 ([#370](https://github.com/leo91000/graphile_worker_rs/pull/370))
- *(deps)* update rust crate quote to 1.0.44 ([#369](https://github.com/leo91000/graphile_worker_rs/pull/369))
- *(deps)* update rust crate thiserror to 2.0.18 ([#368](https://github.com/leo91000/graphile_worker_rs/pull/368))
- *(deps)* update rust crate chrono to 0.4.43 ([#367](https://github.com/leo91000/graphile_worker_rs/pull/367))
- *(deps)* update rust crate tracing-opentelemetry to 0.32.1 ([#366](https://github.com/leo91000/graphile_worker_rs/pull/366))
- *(deps)* update rust crate syn to 2.0.114 ([#365](https://github.com/leo91000/graphile_worker_rs/pull/365))
- *(deps)* update rust crate serde_json to 1.0.149 ([#364](https://github.com/leo91000/graphile_worker_rs/pull/364))
- *(deps)* update rust crate quote to 1.0.43 ([#363](https://github.com/leo91000/graphile_worker_rs/pull/363))
- *(deps)* update all non-major dependencies ([#361](https://github.com/leo91000/graphile_worker_rs/pull/361))
- *(deps)* update rust crate tokio to 1.49.0 ([#360](https://github.com/leo91000/graphile_worker_rs/pull/360))

## [0.11.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.11.0...graphile_worker-v0.11.1) - 2025-12-31

### Other

- *(deps)* update rust crate syn to 2.0.112

## [0.11.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.10.0...graphile_worker-v0.11.0) - 2025-12-25

### Other

- update flake.lock
- rename CLAUDE.md to AGENTS.md with symlink
- add CONTRIBUTING.md
- add CODE_OF_CONDUCT.md and SECURITY.md
- address PR review feedback
- replace manual builders with derive_builder macro

## [0.10.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.9.5...graphile_worker-v0.10.0) - 2025-12-24

### Added

- make release() wait for background tasks to complete
- add retry logic for return_jobs with exponential backoff
- [**breaking**] replace LifecycleHooks trait with Bevy-style observer API
- add Debug derive to LocalQueue context structs
- add LocalQueue for batch job fetching with lifecycle hooks

### Fixed

- trigger immediate fetch on pulse when idle in polling mode
- add validation for config.size in LocalQueue constructor
- remove redundant start_time variable in concurrent workers test
- add StaticCounter::reset and call it at start of each test
- prevent multiple concurrent TTL timers by using AbortHandle
- remove unused AggregateError variant
- use AtomicUsize for last_jobs_count to avoid truncation
- use try_into with fallback for size to i32 conversion
- replace blocking_read with async read in check_refetch_delay_abort

### Other

- add local_queue example
- update README to reflect Bevy-style observer API for hooks
- add helper methods for atomic operations in LocalQueue
- add From<LocalQueueParams> for LocalQueue
- add LocalQueueState::new() for cleaner construction
- use Arc wrapper pattern for LocalQueue
- rename 'this' to 'queue' in LocalQueue for Rust idiom
- create LocalQueue lazily in run() to eliminate Mutex
- add local queue integration tests for pulse and release
- remove unused return value from check_refetch_delay_abort
- unify interceptor API with intercept() method
- Fmt
- extract duplicated helper functions to job_query_helpers module
- remove unnecessary clone on Copy type LocalQueueMode
- add get_identifier method to TaskDetails with warning logging
- use LocalQueueMode enum instead of String in LocalQueueSetModeContext
- replace busy-waiting with Notify in LocalQueue
- move impl blocks to module level to fix non_local_definitions warnings
- use emit methods for all observer hooks with parallel execution
- *(deps)* update rust crate serde_json to 1.0.147 ([#347](https://github.com/leo91000/graphile_worker_rs/pull/347))

## [0.9.5](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.9.4...graphile_worker-v0.9.5) - 2025-12-23

### Fixed

- *(renovate)* use matchDepNames for cargo aliases

### Other

- Use correct version numbers for opentelemetry_0_30 feature

## [0.9.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.9.3...graphile_worker-v0.9.4) - 2025-12-22

### Fixed

- preserve task identifiers for horizontal scaling in GcTaskIdentifiers

## [0.9.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.9.2...graphile_worker-v0.9.3) - 2025-12-22

### Fixed

- make test_observer_hooks_are_called less flaky
- resolve crontab_runner infinite loop on clock skew

### Other

- add cobertura.xml to gitignore
- use let-else for cleaner duration handling
- add integration tests for CronRunner with MockClock
- *(deps)* update rust crate serde_json to 1.0.146 ([#340](https://github.com/leo91000/graphile_worker_rs/pull/340))
- *(deps)* update rust crate tracing to 0.1.44 ([#334](https://github.com/leo91000/graphile_worker_rs/pull/334))

## [0.9.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.9.1...graphile_worker-v0.9.2) - 2025-12-12

### Other

- *(deps)* update all non-major dependencies ([#333](https://github.com/leo91000/graphile_worker_rs/pull/333))

## [0.9.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.9.0...graphile_worker-v0.9.1) - 2025-12-12

### Fixed

- use explicit feature flags in tracing module

### Other

- Add OpenTelemetry tracing

## [0.9.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.8.7...graphile_worker-v0.9.0) - 2025-12-06

### Added

- add before_job_schedule hook for payload transformation
- add lifecycle hooks with native async fn syntax

### Other

- add unit tests to improve patch coverage
- add coverage for HookResult::Retry, after_job_run, on_job_permanently_fail
- *(deps)* update rust crate uuid to 1.19.0 ([#325](https://github.com/leo91000/graphile_worker_rs/pull/325))
- *(deps)* update all non-major dependencies ([#323](https://github.com/leo91000/graphile_worker_rs/pull/323))
- *(deps)* update actions/checkout action to v6
- *(deps)* update rust crate syn to 2.0.111 ([#322](https://github.com/leo91000/graphile_worker_rs/pull/322))
- *(deps)* update rust crate syn to 2.0.110 ([#320](https://github.com/leo91000/graphile_worker_rs/pull/320))
- *(deps)* update rust crate quote to 1.0.42 ([#319](https://github.com/leo91000/graphile_worker_rs/pull/319))
- *(deps)* update rust crate syn to 2.0.109 ([#318](https://github.com/leo91000/graphile_worker_rs/pull/318))
- *(deps)* update rust crate tokio-util to 0.7.17 ([#315](https://github.com/leo91000/graphile_worker_rs/pull/315))

## [0.8.7](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.8.6...graphile_worker-v0.8.7) - 2025-10-31

### Other

- Add derive Clone
- *(deps)* update rust crate syn to 2.0.108 ([#313](https://github.com/leo91000/graphile_worker_rs/pull/313))
- *(deps)* update rust crate indoc to 2.0.7 ([#312](https://github.com/leo91000/graphile_worker_rs/pull/312))
- *(deps)* update postgres docker tag to v18
- *(deps)* update rust crate syn to 2.0.107 ([#310](https://github.com/leo91000/graphile_worker_rs/pull/310))
- *(deps)* update rust crate cfg-if to 1.0.4 ([#309](https://github.com/leo91000/graphile_worker_rs/pull/309))
- *(deps)* update rust crate tokio to 1.48.0 ([#308](https://github.com/leo91000/graphile_worker_rs/pull/308))
- Fix license declaration
- *(deps)* update all non-major dependencies ([#304](https://github.com/leo91000/graphile_worker_rs/pull/304))
- *(deps)* update rust crate serde to 1.0.228 ([#303](https://github.com/leo91000/graphile_worker_rs/pull/303))
- *(deps)* update rust crate serde to 1.0.227 ([#302](https://github.com/leo91000/graphile_worker_rs/pull/302))
- *(deps)* update rust crate serde to 1.0.226 ([#301](https://github.com/leo91000/graphile_worker_rs/pull/301))
- *(deps)* update rust crate anyhow to 1.0.100 ([#300](https://github.com/leo91000/graphile_worker_rs/pull/300))

## [0.8.6](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.8.5...graphile_worker-v0.8.6) - 2025-09-19

### Added

- WorkerContext helpers and schema threading

### Other

- *(deps)* update rust crate serde to 1.0.225 ([#297](https://github.com/leo91000/graphile_worker_rs/pull/297))
- *(deps)* update all non-major dependencies ([#296](https://github.com/leo91000/graphile_worker_rs/pull/296))
- *(deps)* update all non-major dependencies ([#295](https://github.com/leo91000/graphile_worker_rs/pull/295))
- *(deps)* update rust crate chrono to 0.4.42 ([#294](https://github.com/leo91000/graphile_worker_rs/pull/294))
- *(deps)* update rust crate uuid to 1.18.1 ([#292](https://github.com/leo91000/graphile_worker_rs/pull/292))
- *(deps)* update rust crate tracing-subscriber to 0.3.20 ([#291](https://github.com/leo91000/graphile_worker_rs/pull/291))
- *(deps)* update actions/checkout action to v5
- *(deps)* update rust crate thiserror to 2.0.16 ([#290](https://github.com/leo91000/graphile_worker_rs/pull/290))
- *(deps)* update rust crate cfg-if to 1.0.3 ([#289](https://github.com/leo91000/graphile_worker_rs/pull/289))
- *(deps)* update rust crate serde_json to 1.0.143 ([#288](https://github.com/leo91000/graphile_worker_rs/pull/288))
- *(deps)* update rust crate thiserror to 2.0.15 ([#286](https://github.com/leo91000/graphile_worker_rs/pull/286))
- *(deps)* update rust crate syn to 2.0.106 ([#285](https://github.com/leo91000/graphile_worker_rs/pull/285))
- *(deps)* update rust crate syn to 2.0.105 ([#284](https://github.com/leo91000/graphile_worker_rs/pull/284))
- *(deps)* update all non-major dependencies ([#283](https://github.com/leo91000/graphile_worker_rs/pull/283))
- *(deps)* update rust crate uuid to 1.18.0 ([#282](https://github.com/leo91000/graphile_worker_rs/pull/282))
- *(deps)* update all non-major dependencies ([#281](https://github.com/leo91000/graphile_worker_rs/pull/281))
- *(deps)* update rust crate tokio to 1.47.0 ([#280](https://github.com/leo91000/graphile_worker_rs/pull/280))
- *(deps)* update rust crate rand to 0.9.2 ([#278](https://github.com/leo91000/graphile_worker_rs/pull/278))
- *(deps)* update rust crate serde_json to 1.0.141 ([#277](https://github.com/leo91000/graphile_worker_rs/pull/277))
- *(deps)* update rust crate tokio to 1.46.1 ([#276](https://github.com/leo91000/graphile_worker_rs/pull/276))
- *(deps)* update rust crate tokio to 1.46.0 ([#275](https://github.com/leo91000/graphile_worker_rs/pull/275))
- *(deps)* update rust crate syn to 2.0.104 ([#274](https://github.com/leo91000/graphile_worker_rs/pull/274))
- *(deps)* update rust crate getset to 0.1.6 ([#273](https://github.com/leo91000/graphile_worker_rs/pull/273))
- *(deps)* update rust crate syn to 2.0.103 ([#271](https://github.com/leo91000/graphile_worker_rs/pull/271))

## [0.8.5](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.8.4...graphile_worker-v0.8.5) - 2025-06-10

### Added

- make Worker sendable by adding Send + Sync bounds to WorkerFn

### Other

- apply cargo fmt formatting
- *(deps)* update all non-major dependencies ([#270](https://github.com/leo91000/graphile_worker_rs/pull/270))
- *(deps)* update rust crate num_cpus to 1.17.0 ([#267](https://github.com/leo91000/graphile_worker_rs/pull/267))
- *(deps)* update rust crate tokio to 1.45.1 ([#266](https://github.com/leo91000/graphile_worker_rs/pull/266))
- *(deps)* update rust crate uuid to 1.17.0 ([#265](https://github.com/leo91000/graphile_worker_rs/pull/265))
- *(deps)* update rust crate sqlx to 0.8.6 ([#264](https://github.com/leo91000/graphile_worker_rs/pull/264))
- *(deps)* update rust crate tokio to 1.45.0 ([#263](https://github.com/leo91000/graphile_worker_rs/pull/263))
- *(config)* migrate config renovate.json5
- *(deps)* update rust crate chrono to 0.4.41 ([#261](https://github.com/leo91000/graphile_worker_rs/pull/261))
- *(deps)* update rust crate syn to 2.0.101 ([#259](https://github.com/leo91000/graphile_worker_rs/pull/259))

## [0.8.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.8.3...graphile_worker-v0.8.4) - 2025-04-24

### Other

- Improve documentation
- *(deps)* update rust crate tokio-util to 0.7.15 ([#258](https://github.com/leo91000/graphile_worker_rs/pull/258))
- *(deps)* update rust crate serde_qs to 0.15.0 ([#256](https://github.com/leo91000/graphile_worker_rs/pull/256))

## [0.8.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.8.2...graphile_worker-v0.8.3) - 2025-04-21

### Other

- Improve documentation

## [0.8.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.8.1...graphile_worker-v0.8.2) - 2025-04-17

### Other

- Add more tests for the JobSpecBuilder
- *(deps)* update dependency ubuntu to v24
- *(deps)* update rust crate nom to v8.0.0

## [0.8.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.8.0...graphile_worker-v0.8.1) - 2025-04-17

### Other

- *(deps)* update rust crate rand to 0.9.1 ([#253](https://github.com/leo91000/graphile_worker_rs/pull/253))
- *(deps)* update all non-major dependencies ([#252](https://github.com/leo91000/graphile_worker_rs/pull/252))
- *(deps)* update rust crate tokio to 1.44.2 ([#251](https://github.com/leo91000/graphile_worker_rs/pull/251))
- *(deps)* update rust crate once_cell to 1.21.3 ([#250](https://github.com/leo91000/graphile_worker_rs/pull/250))
- *(deps)* update rust crate once_cell to 1.21.2 ([#249](https://github.com/leo91000/graphile_worker_rs/pull/249))
- *(deps)* update rust crate uuid to 1.16.0 ([#248](https://github.com/leo91000/graphile_worker_rs/pull/248))
- *(deps)* update all non-major dependencies ([#247](https://github.com/leo91000/graphile_worker_rs/pull/247))
- *(deps)* update rust crate quote to 1.0.40 ([#246](https://github.com/leo91000/graphile_worker_rs/pull/246))
- *(deps)* update rust crate once_cell to 1.21.0 ([#245](https://github.com/leo91000/graphile_worker_rs/pull/245))
- *(deps)* update all non-major dependencies ([#244](https://github.com/leo91000/graphile_worker_rs/pull/244))
- *(deps)* update rust crate tokio to 1.44.0 ([#243](https://github.com/leo91000/graphile_worker_rs/pull/243))
- *(deps)* update rust crate serde_qs to 0.14.0 ([#242](https://github.com/leo91000/graphile_worker_rs/pull/242))
- *(deps)* update rust crate indoc to 2.0.6 ([#241](https://github.com/leo91000/graphile_worker_rs/pull/241))
- *(deps)* update all non-major dependencies ([#240](https://github.com/leo91000/graphile_worker_rs/pull/240))
- *(deps)* update rust crate getset to 0.1.5 ([#239](https://github.com/leo91000/graphile_worker_rs/pull/239))
- *(deps)* update rust crate uuid to 1.15.1 ([#238](https://github.com/leo91000/graphile_worker_rs/pull/238))
- *(deps)* update all non-major dependencies ([#237](https://github.com/leo91000/graphile_worker_rs/pull/237))
- *(deps)* update rust crate uuid to 1.14.0 ([#236](https://github.com/leo91000/graphile_worker_rs/pull/236))
- *(deps)* update all non-major dependencies ([#235](https://github.com/leo91000/graphile_worker_rs/pull/235))
- *(deps)* update rust crate uuid to 1.13.2 ([#234](https://github.com/leo91000/graphile_worker_rs/pull/234))
- *(deps)* update rust crate once_cell to 1.20.3 ([#233](https://github.com/leo91000/graphile_worker_rs/pull/233))
- *(deps)* update rust crate uuid to 1.13.1 ([#232](https://github.com/leo91000/graphile_worker_rs/pull/232))
- *(deps)* update rust crate syn to 2.0.98 ([#230](https://github.com/leo91000/graphile_worker_rs/pull/230))
- *(deps)* update rust crate syn to 2.0.97 ([#229](https://github.com/leo91000/graphile_worker_rs/pull/229))
- *(deps)* update rust crate serde_json to 1.0.138 ([#228](https://github.com/leo91000/graphile_worker_rs/pull/228))
- *(deps)* update rust crate rand to 0.9.0 ([#227](https://github.com/leo91000/graphile_worker_rs/pull/227))
- *(deps)* update rust crate uuid to 1.12.1 ([#226](https://github.com/leo91000/graphile_worker_rs/pull/226))
- *(deps)* update rust crate getset to 0.1.4 ([#225](https://github.com/leo91000/graphile_worker_rs/pull/225))
- *(deps)* update rust crate serde_json to 1.0.137 ([#224](https://github.com/leo91000/graphile_worker_rs/pull/224))
- *(deps)* update rust crate serde_json to 1.0.136 ([#223](https://github.com/leo91000/graphile_worker_rs/pull/223))
- *(deps)* update all non-major dependencies ([#222](https://github.com/leo91000/graphile_worker_rs/pull/222))
- *(deps)* update all non-major dependencies ([#221](https://github.com/leo91000/graphile_worker_rs/pull/221))
- *(deps)* update all non-major dependencies ([#220](https://github.com/leo91000/graphile_worker_rs/pull/220))
- *(deps)* update rust crate syn to 2.0.95 ([#219](https://github.com/leo91000/graphile_worker_rs/pull/219))
- *(deps)* update rust crate sqlx to 0.8.3 ([#218](https://github.com/leo91000/graphile_worker_rs/pull/218))
- *(deps)* update rust crate syn to 2.0.94 ([#217](https://github.com/leo91000/graphile_worker_rs/pull/217))
- *(deps)* update rust crate syn to 2.0.93 ([#216](https://github.com/leo91000/graphile_worker_rs/pull/216))
- *(deps)* update rust crate serde to 1.0.217 ([#215](https://github.com/leo91000/graphile_worker_rs/pull/215))
- *(deps)* update rust crate syn to 2.0.92 ([#214](https://github.com/leo91000/graphile_worker_rs/pull/214))
- *(deps)* update rust crate quote to 1.0.38 ([#213](https://github.com/leo91000/graphile_worker_rs/pull/213))
- *(deps)* update rust crate anyhow to 1.0.95 ([#212](https://github.com/leo91000/graphile_worker_rs/pull/212))
- *(deps)* update rust crate syn to 2.0.91 ([#211](https://github.com/leo91000/graphile_worker_rs/pull/211))
- *(deps)* update all non-major dependencies ([#210](https://github.com/leo91000/graphile_worker_rs/pull/210))
- *(deps)* update rust crate thiserror to 2.0.8 ([#209](https://github.com/leo91000/graphile_worker_rs/pull/209))
- *(deps)* update all non-major dependencies ([#207](https://github.com/leo91000/graphile_worker_rs/pull/207))
- *(deps)* update codecov/codecov-action action to v5
- *(deps)* update rust crate thiserror to v2
- *(deps)* update rust crate tracing to 0.1.41 ([#205](https://github.com/leo91000/graphile_worker_rs/pull/205))
- *(deps)* update rust crate syn to 2.0.89 ([#204](https://github.com/leo91000/graphile_worker_rs/pull/204))
- *(deps)* update all non-major dependencies ([#202](https://github.com/leo91000/graphile_worker_rs/pull/202))
- *(deps)* update rust crate thiserror to 1.0.69 ([#201](https://github.com/leo91000/graphile_worker_rs/pull/201))
- *(deps)* update rust crate tokio to 1.41.1 ([#200](https://github.com/leo91000/graphile_worker_rs/pull/200))
- *(deps)* update rust crate anyhow to 1.0.93
- *(deps)* update rust crate thiserror to 1.0.68
- *(deps)* update rust crate thiserror to 1.0.67
- Improve readability of RunJobError
- *(deps)* update rust crate syn to 2.0.87
- *(deps)* update rust crate anyhow to 1.0.92
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde to 1.0.214
- *(deps)* update postgres docker tag to v17
- *(deps)* update rust crate syn to 2.0.85
- *(deps)* update all non-major dependencies
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate syn to 2.0.82
- *(deps)* update rust crate syn to 2.0.81
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde_json to 1.0.131
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde_json to 1.0.129
- *(deps)* update rust crate uuid to 1.11.0
- *(deps)* update rust crate derive_builder to 0.20.2
- *(deps)* update rust crate once_cell to 1.20.2
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate anyhow to 1.0.89
- *(deps)* update rust crate once_cell to 1.20.0
- *(deps)* update rust crate anyhow to 1.0.88
- *(deps)* update rust crate getset to 0.1.3
- *(deps)* update all non-major dependencies
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate sqlx to 0.8.2
- *(deps)* update rust crate syn to 2.0.77
- *(deps)* update rust crate tokio to 1.40.0
- *(deps)* update rust crate derive_builder to 0.20.1
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde_json to 1.0.127
- *(deps)* update rust crate quote to 1.0.37
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde to 1.0.208
- *(deps)* update rust crate serde_json to 1.0.125
- *(deps)* update rust crate serde to 1.0.207
- *(deps)* update all non-major dependencies
- Use assert instead of if + panic in case in concurrency equals to
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde to 1.0.205
- *(deps)* update rust crate serde_json to 1.0.122
- *(deps)* update rust crate serde_json to 1.0.121
- Fix new `refining_impl_trait` lint in example
- *(deps)* update rust crate tokio to 1.39.2
- *(deps)* update rust crate tokio to 1.39.1
- *(deps)* update rust crate sqlx to 0.8.0
- *(deps)* update rust crate syn to 2.0.72
- *(deps)* update rust crate thiserror to 1.0.63
- *(deps)* update rust crate tokio to 1.38.1
- *(deps)* update rust crate syn to 2.0.71
- *(deps)* update rust crate thiserror to 1.0.62
- *(deps)* update rust crate uuid to 1.10.0
- *(deps)* update rust crate syn to 2.0.70
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde_json to 1.0.119
- *(deps)* update rust crate serde_json to 1.0.118
- *(deps)* update rust crate uuid to 1.9.1
- *(deps)* update rust crate uuid to 1.9.0
- *(deps)* update rust crate syn to 2.0.68
- *(deps)* update rust crate syn to 2.0.67
- *(deps)* update rust crate tokio to 1.38.0

## [0.8.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.7.2...graphile_worker-v0.8.0) - 2024-05-29

### Added
- Introduce IntoTaskHandlerResult trait
- Job stream now yield as much job as the concurrency option defines
- Add get_ext() helper method on WorkerContext

### Other
- Add app state documentation in README

## [0.7.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.7.1...graphile_worker-v0.7.2) - 2024-05-28

### Added
- Add extensions supports

### Other
- *(deps)* update rust crate serde to 1.0.203
- *(deps)* update rust crate syn to 2.0.66
- *(deps)* update rust crate syn to 2.0.65
- *(deps)* update rust crate anyhow to 1.0.86
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate syn to 2.0.64
- *(deps)* update rust crate serde to 1.0.202
- *(deps)* update rust crate syn to 2.0.63
- *(deps)* update rust crate syn to 2.0.62

## [0.7.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.7.0...graphile_worker-v0.7.1) - 2024-05-08

### Other
- *(deps)* update all non-major dependencies
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate tokio-util to 0.7.11
- *(deps)* update rust crate serde to 1.0.200
- *(deps)* update rust crate serde to 1.0.199
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde to 1.0.198
- *(deps)* update rust crate serde_json to 1.0.116
- *(deps)* update rust crate chrono to 0.4.38
- *(deps)* update rust crate syn to 2.0.59
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde_qs to 0.13.0
- *(deps)* update rust crate syn to 2.0.58
- *(deps)* update rust crate syn to 2.0.57
- *(deps)* update rust crate tokio to 1.37.0
- *(deps)* update rust crate chrono to 0.4.37
- *(deps)* update rust crate serde_json to 1.0.115
- *(deps)* update rust crate syn to 2.0.55
- *(deps)* update rust crate indoc to 2.0.5
- *(deps)* update rust crate uuid to 1.8.0
- *(deps)* update rust crate syn to 2.0.53
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate chrono to 0.4.35
- *(deps)* update rust crate syn to 2.0.52

## [0.7.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.6.2...graphile_worker-v0.7.0) - 2024-02-28

### Added
- Try simplifying TaskHandler trait
- Add more metadata field to job crate
- Extract Job struct into its own crate
- Add JobSpec builder

### Other
- fix README invalid code
- Refactor from macro based to trait based
- *(deps)* update rust crate syn to 2.0.51
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate anyhow to 1.0.80
- Remove unecessary whitespace on queries
- *(deps)* update rust crate syn to 2.0.49
- Exclude macros crate from coverage since coverage can't be

## [0.6.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.6.1...graphile_worker-v0.6.2) - 2024-02-14

### Other
- Include README in rust docs
- Update README
- *(deps)* update rust crate thiserror to 1.0.57
- *(deps)* update codecov/codecov-action action to v4

## [0.6.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.6.0...graphile_worker-v0.6.1) - 2024-02-12

### Other
- Update badge
- Include badge in README
- remove unused file
- Add cron test
- Verbose tarpaulin
- Add codecov token
- Fix coverage path
- Add more time for runs_jobs_in_parallel to process job
- Rename tarpaulin job to coverage
- Split check into multiple files
- Wait more time for jobs to be processed for tarpaulin
- Add `.run()` test
- *(deps)* update rust crate chrono to 0.4.34

## [0.6.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.5.0...graphile_worker-v0.6.0) - 2024-02-07

### Added
- Added cleanup, completed_jobs, force_unlock_workers,
- Make add_job util returns the DbJob
- Add migration 11 locked job error
- Add final run_once tests
- Add remove_job helper

### Other
- [**breaking**] Rename helpers mod to worker_utils
- Make add_job return Job instead of DbJob
- More run_once tests

## [0.5.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker-v0.4.0...graphile_worker-v0.5.0) - 2024-02-04

### Other
- Add more complex test cases for run_once
- Add more run_once test
- Rename test file
- Add more run_once cases & refactor
- simplify job_count code
- Add more integration tests
- *(deps)* update rust crate tokio to 1.36.0
- Add the first integration test
- Rename create_helpers method to create_utils
- Fix ci permissions
- release

## [0.4.0](https://github.com/leo91000/graphile_worker_rs/releases/tag/graphile_worker-v0.4.0) - 2024-01-31

### Added
- Port breaking migration algorithm
- Add pg version checking
- Add initial support for breaking
- Add run_once
- Sync with latest graphile worker changes
- add_job & add_raw_job
- Add helpers
- Make simple macro example working
- Add task macro
- Add task handler definitions
- Abort running tasks 5 seconds after shutdown signal
- Handle job_key & job_key_mode in cron
- Add release xtask ([#32](https://github.com/leo91000/graphile_worker_rs/pull/32))
- Cron runner done ✔️
- Add backfill handling for crontab
- Added utilities for `CrontabFill`
- Handle process job error and stop stream
- Done with parsing crontab
- All parsing done
- Add query parser
- Can now complete jobs !
- First working POC of hashmap of async fns
- Add migration
- first commit

### Fixed
- Rustfmt
- Fix a bug where jobs would block event loop
- Add correct feature flag for sqlx dependency
- Fix typo in Cargo package keywords
- use modulus instead of substraction for duration remaining

### Other
- Remove xtask
- Add release workflow
- Rename lib to graphile_worker
- *(deps)* update rust crate itertools to 0.12.1
- Fix tests
- *(deps)* update rust crate serde_json to 1.0.113
- Add comments
- Update flake dependencies
- Update flake buildInputs
- Add nix flake
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate chrono to 0.4.33
- *(deps)* update rust crate chrono to 0.4.32
- *(deps)* update rust crate regex to 1.10.3
- *(deps)* update rust crate clap to 4.4.18
- *(deps)* update rust crate clap to 4.4.17
- *(deps)* update rust crate clap to 4.4.16
- *(deps)* update rust crate clap to 4.4.15
- *(deps)* update rust crate clap to 4.4.14
- *(deps)* update rust crate serde to 1.0.195
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde_json to 1.0.111
- *(deps)* update rust crate syn to 2.0.47
- Add mroe license
- Add more precision in README.md
- Add license & fix typos in README
- *(deps)* update all non-major dependencies
- Add comments
- *(deps)* update rust crate syn to 2.0.45
- *(release)* archimedes@0.4.0
- *(release)* archimedes_migrations@0.3.0
- *(release)* archimedes_macros@0.2.0
- *(release)* archimedes_crontab_runner@0.5.0
- *(release)* archimedes_crontab_parser@0.5.0
- *(release)* archimedes_task_handler@0.2.0
- *(release)* archimedes_shutdown_signal@0.3.0
- *(release)* archimedes_crontab_types@0.5.0
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate quote to 1.0.34
- Fmt
- Add code comment on WorkerHelpers and add_job
- Fix invalid example in README
- Reduce README.md example
- Remove invalid chunks in README.md
- Update README
- Add comment on the WorkerHelpers::new method
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate clap to 4.4.12
- *(deps)* update actions/checkout action to v4
- *(deps)* update rust crate anyhow to 1.0.77
- Remove unused import
- Remove duration in TaskAbort timeout log
- *(deps)* update rust crate thiserror to 1.0.52
- *(deps)* update all non-major dependencies
- Add comments to crontab_types
- Add more cases in should_run_at doc tests
- *(deps)* update rust crate clap to 4.2.5
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate tracing-subscriber to 0.3.17
- *(deps)* update rust crate regex to 1.8.1
- *(deps)* update rust crate regex to 1.8.0
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate clap to 4.2.3
- *(deps)* update rust crate clap to 4.2.2
- *(deps)* update rust crate serde_json to 1.0.96
- *(deps)* update rust crate serde to 1.0.160
- *(deps)* update rust crate futures to 0.3.28
- *(deps)* update rust crate clap to 4.2.1
- *(deps)* update rust crate clap to 4.2.0
- *(deps)* update rust crate serde to 1.0.159
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde_json to 1.0.95
- *(deps)* update rust crate regex to 1.7.3
- *(deps)* update rust crate clap to 4.1.13
- *(deps)* update rust crate clap to 4.1.12
- *(release)* archimedes@0.3.3
- *(release)* Fix changelog not using latest tag for new changelog
- *(release)* Remove unused import
- *(release)* archimedes@0.3.2
- *(release)* archimedes_migrations@0.2.4
- *(release)* archimedes_crontab_runner@0.4.2
- *(release)* archimedes_crontab_parser@0.4.2
- *(release)* archimedes_shutdown_signal@0.2.4
- *(release)* Add URL to tag release in github
- Print error to STERR instead of STDOUT
- Use `git push --tags` command instead of `git push --follow-tags`
- *(release)* archimedes@0.3.1
- *(release)* archimedes_migrations@0.2.3
- *(release)* archimedes_crontab_runner@0.4.1
- *(release)* archimedes_crontab_parser@0.4.1
- *(release)* archimedes_shutdown_signal@0.2.3
- Fix release script adding dependencies
- *(deps)* update rust crate toml_edit to 0.19.8
- *(deps)* update all non-major dependencies
- Release script now update dependencies version for non updated
- *(release)* archimedes@0.3.0
- *(release)* archimedes_migrations@0.2.2
- *(release)* archimedes_crontab_runner@0.4.0
- *(release)* archimedes_crontab_parser@0.4.0
- *(release)* archimedes_shutdown_signal@0.2.2
- *(release)* archimedes_crontab_types@0.4.0
- Update release script
- *(shutdown_signal)* Use tokio macros features
- *(release)* archimedes@0.1.0
- *(release)* archimedes_migrations@0.1.1
- *(release)* archimedes_crontab_runner@0.2.0
- *(release)* archimedes_crontab_parser@0.2.0
- *(release)* archimedes_shutdown_signal@0.1.1
- *(release)* archimedes_crontab_types@0.2.0
- *(deps)* update rust crate serde to 1.0.158
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate serde to 1.0.156
- *(deps)* update rust crate chrono to 0.4.24
- *(deps)* update rust crate serde to 1.0.155
- *(deps)* update rust crate futures to 0.3.27
- *(deps)* update rust crate serde to 1.0.154
- *(deps)* update rust crate serde to 1.0.153
- *(deps)* update rust crate thiserror to 1.0.39
- *(deps)* update rust crate serde_json to 1.0.94
- *(deps)* update rust crate serde_qs to 0.12.0
- *(deps)* update rust crate tokio to 1.26.0
- *(deps)* update rust crate once_cell to 1.17.1
- *(deps)* update rust crate serde_json to 1.0.93
- *(deps)* update all non-major dependencies
- *(deps)* update rust crate futures to 0.3.26
- *(deps)* update rust crate tokio to 1.25.0
- *(deps)* update rust crate tokio to 1.24.2
- *(deps)* update rust crate nom to 7.1.3
- *(deps)* update rust crate serde_qs to 0.11.0
- *(deps)* update rust crate tokio to 1.24.1
- *(deps)* update rust crate tokio to 1.24.0
- *(deps)* update rust crate tokio to 1.23.1
- *(deps)* update rust crate nom to 7.1.2
- *(deps)* update rust crate once_cell to 1.17.0
- *(deps)* update rust crate serde to 1.0.152
- Adds signal handling
- *(deps)* update rust crate num_cpus to 1.15.0
- Fix error in code block in README
- Add differences with graphile-worker in README
- Add crontab runner to the worker main run function
- Add license field for crontab_runner toml file
- Specify version for workspace packages
- Remove keywords and categories from packages metadata
- Include https:// in package metadata documentation and homepage
- Add license to crontab_types
- Prepare packages for publishing
- Apply clippy lint
- *(deps)* update all non-major dependencies
- Remove unused deps
- Add renovate
- Remove all features flags on clippy check
- Remove nightly flag
- Allow dead code for temporarly unused function
- Clippy fixes
- Add CI
- Remove unused test
- Improve README
- Fix typo
- Add README
- Refactor folder structure
- first attempts at crontab_runner
- Use u32 for crontab value
- Update schedule_crontab_jobs_at signature
- Added should_run_at documentation
- Add CrontabTimer tests
- Refactor folder structure
- reexport error kind
- Remove unused regexes module
- Replace manual digit parsing with character::complete::u8
- attempt at nom parsing crontab
- cleanup
- Remove empty file
- Refactor folder structure
- Remove unused Error
- Refactor worker
- Added example
- dynamic fn map
- Clippy fixes
- extract escape_identifier
- Remove .env file
- Gitignore .env file

## [0.3.3](https://github.com/leo91000/archimedes/releases/tag/archimedes@0.3.3)


### ✨Features

* feat: Sync with latest graphile worker changes ([ab25f29](https://github.com/leo91000/archimedes/commit/ab25f29))
* feat: add_job & add_raw_job ([97133ae](https://github.com/leo91000/archimedes/commit/97133ae))
* feat: Add helpers ([0af898b](https://github.com/leo91000/archimedes/commit/0af898b))
* feat: Make simple macro example working ([5ceb9b1](https://github.com/leo91000/archimedes/commit/5ceb9b1))
* feat: Add task macro ([e5106f7](https://github.com/leo91000/archimedes/commit/e5106f7))
* feat: Add task handler definitions ([3c38898](https://github.com/leo91000/archimedes/commit/3c38898))
* feat: Abort running tasks 5 seconds after shutdown signal ([adfb5a8](https://github.com/leo91000/archimedes/commit/adfb5a8))
* feat: Handle job_key & job_key_mode in cron ([faa9d12](https://github.com/leo91000/archimedes/commit/faa9d12))
* feat: Add release xtask (#32) ([f7fee4d](https://github.com/leo91000/archimedes/commit/f7fee4d))
* feat: Cron runner done ✔️ ([361906e](https://github.com/leo91000/archimedes/commit/361906e))
* feat: Add backfill handling for crontab ([3775f4f](https://github.com/leo91000/archimedes/commit/3775f4f))
* feat: Added utilities for `CrontabFill` ([59bb0cf](https://github.com/leo91000/archimedes/commit/59bb0cf))
* feat: Handle process job error and stop stream ([6301761](https://github.com/leo91000/archimedes/commit/6301761))
* feat: Done with parsing crontab ([39fba1a](https://github.com/leo91000/archimedes/commit/39fba1a))
* feat: All parsing done ([75c5429](https://github.com/leo91000/archimedes/commit/75c5429))
* feat: Add query parser ([579e34d](https://github.com/leo91000/archimedes/commit/579e34d))
* feat: Can now complete jobs ! ([efd829a](https://github.com/leo91000/archimedes/commit/efd829a))
* feat: First working POC of hashmap of async fns ([e2e30dc](https://github.com/leo91000/archimedes/commit/e2e30dc))
* feat: Add migration ([26492a1](https://github.com/leo91000/archimedes/commit/26492a1))
* feat: first commit ([0cd3b97](https://github.com/leo91000/archimedes/commit/0cd3b97))

### 🐛 Fixes

* fix: Rustfmt ([39841ad](https://github.com/leo91000/archimedes/commit/39841ad))
* fix: Fix a bug where jobs would block event loop ([4861dd4](https://github.com/leo91000/archimedes/commit/4861dd4))
* fix: Add correct feature flag for sqlx dependency ([15f8330](https://github.com/leo91000/archimedes/commit/15f8330))
* fix: Fix typo in Cargo package keywords ([012d4ee](https://github.com/leo91000/archimedes/commit/012d4ee))
* fix: use modulus instead of substraction for duration remaining ([9ea0a52](https://github.com/leo91000/archimedes/commit/9ea0a52))

### 🧹 chores

* chore(release): archimedes_migrations@0.3.0 ([74223cd](https://github.com/leo91000/archimedes/commit/74223cd))
* chore(release): archimedes_macros@0.2.0 ([f908de2](https://github.com/leo91000/archimedes/commit/f908de2))
* chore(release): archimedes_crontab_runner@0.5.0 ([3c8c54a](https://github.com/leo91000/archimedes/commit/3c8c54a))
* chore(release): archimedes_crontab_parser@0.5.0 ([76b56e8](https://github.com/leo91000/archimedes/commit/76b56e8))
* chore(release): archimedes_task_handler@0.2.0 ([8e62139](https://github.com/leo91000/archimedes/commit/8e62139))
* chore(release): archimedes_shutdown_signal@0.3.0 ([8a213aa](https://github.com/leo91000/archimedes/commit/8a213aa))
* chore(release): archimedes_crontab_types@0.5.0 ([29146b9](https://github.com/leo91000/archimedes/commit/29146b9))
* chore(deps): update all non-major dependencies ([0411732](https://github.com/leo91000/archimedes/commit/0411732))
* chore(deps): update rust crate quote to 1.0.34 ([5866514](https://github.com/leo91000/archimedes/commit/5866514))
* chore: Fmt ([170ef3c](https://github.com/leo91000/archimedes/commit/170ef3c))
* chore: Fix invalid example in README ([9ec5689](https://github.com/leo91000/archimedes/commit/9ec5689))
* chore: Reduce README.md example ([2098c1c](https://github.com/leo91000/archimedes/commit/2098c1c))
* chore: Remove invalid chunks in README.md ([0d31457](https://github.com/leo91000/archimedes/commit/0d31457))
* chore: Update README ([ca53165](https://github.com/leo91000/archimedes/commit/ca53165))
* chore: Add comment on the WorkerHelpers::new method ([422a1b2](https://github.com/leo91000/archimedes/commit/422a1b2))
* chore(deps): update all non-major dependencies ([b1a96b6](https://github.com/leo91000/archimedes/commit/b1a96b6))
* chore(deps): update rust crate clap to 4.4.12 ([1ecbcb1](https://github.com/leo91000/archimedes/commit/1ecbcb1))
* chore(deps): update actions/checkout action to v4 ([588dd60](https://github.com/leo91000/archimedes/commit/588dd60))
* chore(deps): update rust crate anyhow to 1.0.77 ([163c92a](https://github.com/leo91000/archimedes/commit/163c92a))
* chore: Remove unused import ([31706a8](https://github.com/leo91000/archimedes/commit/31706a8))
* chore: Remove duration in TaskAbort timeout log ([5afcbdd](https://github.com/leo91000/archimedes/commit/5afcbdd))
* chore(deps): update rust crate thiserror to 1.0.52 ([139f870](https://github.com/leo91000/archimedes/commit/139f870))
* chore(deps): update all non-major dependencies ([554a4c0](https://github.com/leo91000/archimedes/commit/554a4c0))
* chore: Add comments to crontab_types ([8aebeed](https://github.com/leo91000/archimedes/commit/8aebeed))
* chore: Add more cases in should_run_at doc tests ([a3465cc](https://github.com/leo91000/archimedes/commit/a3465cc))
* chore(deps): update rust crate clap to 4.2.5 ([985cc77](https://github.com/leo91000/archimedes/commit/985cc77))
* chore(deps): update all non-major dependencies ([3731c13](https://github.com/leo91000/archimedes/commit/3731c13))
* chore(deps): update rust crate tracing-subscriber to 0.3.17 ([df8531c](https://github.com/leo91000/archimedes/commit/df8531c))
* chore(deps): update rust crate regex to 1.8.1 ([800dbd8](https://github.com/leo91000/archimedes/commit/800dbd8))
* chore(deps): update rust crate regex to 1.8.0 ([fc8eb93](https://github.com/leo91000/archimedes/commit/fc8eb93))
* chore(deps): update all non-major dependencies ([e27c5f0](https://github.com/leo91000/archimedes/commit/e27c5f0))
* chore(deps): update rust crate clap to 4.2.3 ([9ec1634](https://github.com/leo91000/archimedes/commit/9ec1634))
* chore(deps): update rust crate clap to 4.2.2 ([1842e2f](https://github.com/leo91000/archimedes/commit/1842e2f))
* chore(deps): update rust crate serde_json to 1.0.96 ([d5ad5ce](https://github.com/leo91000/archimedes/commit/d5ad5ce))
* chore(deps): update rust crate serde to 1.0.160 ([1b17a9e](https://github.com/leo91000/archimedes/commit/1b17a9e))
* chore(deps): update rust crate futures to 0.3.28 ([9a59868](https://github.com/leo91000/archimedes/commit/9a59868))
* chore(deps): update rust crate clap to 4.2.1 ([e6faa49](https://github.com/leo91000/archimedes/commit/e6faa49))
* chore(deps): update rust crate clap to 4.2.0 ([6b66566](https://github.com/leo91000/archimedes/commit/6b66566))
* chore(deps): update rust crate serde to 1.0.159 ([4691d72](https://github.com/leo91000/archimedes/commit/4691d72))
* chore(deps): update all non-major dependencies ([60d004e](https://github.com/leo91000/archimedes/commit/60d004e))
* chore(deps): update rust crate serde_json to 1.0.95 ([10772ac](https://github.com/leo91000/archimedes/commit/10772ac))
* chore(deps): update rust crate regex to 1.7.3 ([5a9dc65](https://github.com/leo91000/archimedes/commit/5a9dc65))
* chore(deps): update rust crate clap to 4.1.13 ([515e6d6](https://github.com/leo91000/archimedes/commit/515e6d6))
* chore(deps): update rust crate clap to 4.1.12 ([41d544a](https://github.com/leo91000/archimedes/commit/41d544a))
* chore(release): archimedes@0.3.3 ([cf407df](https://github.com/leo91000/archimedes/commit/cf407df))
* chore(release): archimedes@0.3.2 ([bb5ab58](https://github.com/leo91000/archimedes/commit/bb5ab58))
* chore(release): archimedes_migrations@0.2.4 ([ad5a70d](https://github.com/leo91000/archimedes/commit/ad5a70d))
* chore(release): archimedes_crontab_runner@0.4.2 ([06bca65](https://github.com/leo91000/archimedes/commit/06bca65))
* chore(release): archimedes_crontab_parser@0.4.2 ([eff739d](https://github.com/leo91000/archimedes/commit/eff739d))
* chore(release): archimedes_shutdown_signal@0.2.4 ([0ca921b](https://github.com/leo91000/archimedes/commit/0ca921b))
* chore(release): archimedes@0.3.1 ([4316b3d](https://github.com/leo91000/archimedes/commit/4316b3d))
* chore(release): archimedes_migrations@0.2.3 ([4ea2dc3](https://github.com/leo91000/archimedes/commit/4ea2dc3))
* chore(release): archimedes_crontab_runner@0.4.1 ([3a5f858](https://github.com/leo91000/archimedes/commit/3a5f858))
* chore(release): archimedes_crontab_parser@0.4.1 ([c5cec18](https://github.com/leo91000/archimedes/commit/c5cec18))
* chore(release): archimedes_shutdown_signal@0.2.3 ([08fc8d7](https://github.com/leo91000/archimedes/commit/08fc8d7))
* chore(deps): update rust crate toml_edit to 0.19.8 ([828339d](https://github.com/leo91000/archimedes/commit/828339d))
* chore(deps): update all non-major dependencies ([85e3b4b](https://github.com/leo91000/archimedes/commit/85e3b4b))
* chore: Release script now update dependencies version for non updated packages ([25c97a0](https://github.com/leo91000/archimedes/commit/25c97a0))
* chore(release): archimedes@0.3.0 ([5911eee](https://github.com/leo91000/archimedes/commit/5911eee))
* chore(release): archimedes_migrations@0.2.2 ([d3ec037](https://github.com/leo91000/archimedes/commit/d3ec037))
* chore(release): archimedes_crontab_runner@0.4.0 ([6ec53f6](https://github.com/leo91000/archimedes/commit/6ec53f6))
* chore(release): archimedes_crontab_parser@0.4.0 ([be084df](https://github.com/leo91000/archimedes/commit/be084df))
* chore(release): archimedes_shutdown_signal@0.2.2 ([d894609](https://github.com/leo91000/archimedes/commit/d894609))
* chore(release): archimedes_crontab_types@0.4.0 ([e82bf12](https://github.com/leo91000/archimedes/commit/e82bf12))
* chore(shutdown_signal): Use tokio macros features ([674f1ec](https://github.com/leo91000/archimedes/commit/674f1ec))
* chore(release): archimedes@0.1.0 ([4b2b809](https://github.com/leo91000/archimedes/commit/4b2b809))
* chore(release): archimedes_migrations@0.1.1 ([c10a4d2](https://github.com/leo91000/archimedes/commit/c10a4d2))
* chore(release): archimedes_crontab_runner@0.2.0 ([7d03c47](https://github.com/leo91000/archimedes/commit/7d03c47))
* chore(release): archimedes_crontab_parser@0.2.0 ([06f7db2](https://github.com/leo91000/archimedes/commit/06f7db2))
* chore(release): archimedes_shutdown_signal@0.1.1 ([a1c332a](https://github.com/leo91000/archimedes/commit/a1c332a))
* chore(release): archimedes_crontab_types@0.2.0 ([a910b4f](https://github.com/leo91000/archimedes/commit/a910b4f))
* chore(deps): update rust crate serde to 1.0.158 ([4643dcb](https://github.com/leo91000/archimedes/commit/4643dcb))
* chore(deps): update all non-major dependencies ([629a3dd](https://github.com/leo91000/archimedes/commit/629a3dd))
* chore(deps): update rust crate serde to 1.0.156 ([86685ec](https://github.com/leo91000/archimedes/commit/86685ec))
* chore(deps): update rust crate chrono to 0.4.24 ([5676a7c](https://github.com/leo91000/archimedes/commit/5676a7c))
* chore(deps): update rust crate serde to 1.0.155 ([f98fde2](https://github.com/leo91000/archimedes/commit/f98fde2))
* chore(deps): update rust crate futures to 0.3.27 ([2163377](https://github.com/leo91000/archimedes/commit/2163377))
* chore(deps): update rust crate serde to 1.0.154 ([abddcf5](https://github.com/leo91000/archimedes/commit/abddcf5))
* chore(deps): update rust crate serde to 1.0.153 ([374f207](https://github.com/leo91000/archimedes/commit/374f207))
* chore(deps): update rust crate thiserror to 1.0.39 ([0790a3f](https://github.com/leo91000/archimedes/commit/0790a3f))
* chore(deps): update rust crate serde_json to 1.0.94 ([a969360](https://github.com/leo91000/archimedes/commit/a969360))
* chore(deps): update rust crate serde_qs to 0.12.0 ([94df8c9](https://github.com/leo91000/archimedes/commit/94df8c9))
* chore(deps): update rust crate tokio to 1.26.0 ([9d8cd06](https://github.com/leo91000/archimedes/commit/9d8cd06))
* chore(deps): update rust crate once_cell to 1.17.1 ([9e9d8aa](https://github.com/leo91000/archimedes/commit/9e9d8aa))
* chore(deps): update rust crate serde_json to 1.0.93 ([7eb2054](https://github.com/leo91000/archimedes/commit/7eb2054))
* chore(deps): update all non-major dependencies ([3ecb31d](https://github.com/leo91000/archimedes/commit/3ecb31d))
* chore(deps): update rust crate futures to 0.3.26 ([8a89947](https://github.com/leo91000/archimedes/commit/8a89947))
* chore(deps): update rust crate tokio to 1.25.0 ([b28f180](https://github.com/leo91000/archimedes/commit/b28f180))
* chore(deps): update rust crate tokio to 1.24.2 ([035b7fa](https://github.com/leo91000/archimedes/commit/035b7fa))
* chore(deps): update rust crate nom to 7.1.3 ([5833efd](https://github.com/leo91000/archimedes/commit/5833efd))
* chore(deps): update rust crate serde_qs to 0.11.0 ([e6700bc](https://github.com/leo91000/archimedes/commit/e6700bc))
* chore(deps): update rust crate tokio to 1.24.1 ([9bc0335](https://github.com/leo91000/archimedes/commit/9bc0335))
* chore(deps): update rust crate tokio to 1.24.0 ([43ebddf](https://github.com/leo91000/archimedes/commit/43ebddf))
* chore(deps): update rust crate tokio to 1.23.1 ([d20c0b6](https://github.com/leo91000/archimedes/commit/d20c0b6))
* chore(deps): update rust crate nom to 7.1.2 ([038f4d2](https://github.com/leo91000/archimedes/commit/038f4d2))
* chore(deps): update rust crate once_cell to 1.17.0 ([c52bb61](https://github.com/leo91000/archimedes/commit/c52bb61))
* chore(deps): update rust crate serde to 1.0.152 ([a6115cb](https://github.com/leo91000/archimedes/commit/a6115cb))
* chore(deps): update rust crate num_cpus to 1.15.0 ([2a7ef10](https://github.com/leo91000/archimedes/commit/2a7ef10))
* chore: Fix error in code block in README ([3bf9f51](https://github.com/leo91000/archimedes/commit/3bf9f51))
* chore: Add differences with graphile-worker in README ([bce3367](https://github.com/leo91000/archimedes/commit/bce3367))
* chore: Add crontab runner to the worker main run function ([340445a](https://github.com/leo91000/archimedes/commit/340445a))
* chore: Add license field for crontab_runner toml file ([9266308](https://github.com/leo91000/archimedes/commit/9266308))
* chore: Specify version for workspace packages ([8e03f22](https://github.com/leo91000/archimedes/commit/8e03f22))
* chore: Remove keywords and categories from packages metadata ([798bded](https://github.com/leo91000/archimedes/commit/798bded))
* chore: Include https:// in package metadata documentation and homepage ([ebffd12](https://github.com/leo91000/archimedes/commit/ebffd12))
* chore: Add license to crontab_types ([3cd31cb](https://github.com/leo91000/archimedes/commit/3cd31cb))
* chore: Prepare packages for publishing ([5d99f5c](https://github.com/leo91000/archimedes/commit/5d99f5c))
* chore: Apply clippy lint ([66e3894](https://github.com/leo91000/archimedes/commit/66e3894))
* chore(deps): update all non-major dependencies ([bdb33af](https://github.com/leo91000/archimedes/commit/bdb33af))
* chore: Remove unused deps ([bb09685](https://github.com/leo91000/archimedes/commit/bb09685))
* chore: Remove nightly flag ([05b4c63](https://github.com/leo91000/archimedes/commit/05b4c63))
* chore: Allow dead code for temporarly unused function ([e5b4329](https://github.com/leo91000/archimedes/commit/e5b4329))
* chore: Clippy fixes ([506f98c](https://github.com/leo91000/archimedes/commit/506f98c))
* chore: Remove unused test ([5ac1deb](https://github.com/leo91000/archimedes/commit/5ac1deb))
* chore: Improve README ([d0434ce](https://github.com/leo91000/archimedes/commit/d0434ce))
* chore: Fix typo ([6557171](https://github.com/leo91000/archimedes/commit/6557171))
* chore: Add README ([5ab6f7f](https://github.com/leo91000/archimedes/commit/5ab6f7f))
* chore: Refactor folder structure ([ed29cec](https://github.com/leo91000/archimedes/commit/ed29cec))
* chore: Use u32 for crontab value ([956937e](https://github.com/leo91000/archimedes/commit/956937e))
* chore: Update schedule_crontab_jobs_at signature ([8d5e1e3](https://github.com/leo91000/archimedes/commit/8d5e1e3))
* chore: Refactor folder structure ([df41490](https://github.com/leo91000/archimedes/commit/df41490))
* chore: reexport error kind ([f6921a8](https://github.com/leo91000/archimedes/commit/f6921a8))
* chore: Remove unused regexes module ([c9cdf04](https://github.com/leo91000/archimedes/commit/c9cdf04))
* chore: Replace manual digit parsing with character::complete::u8 ([f5d680d](https://github.com/leo91000/archimedes/commit/f5d680d))
* chore: cleanup ([f7647a6](https://github.com/leo91000/archimedes/commit/f7647a6))
* chore: Remove empty file ([e748520](https://github.com/leo91000/archimedes/commit/e748520))
* chore: Refactor folder structure ([fdb0fc8](https://github.com/leo91000/archimedes/commit/fdb0fc8))
* chore: Remove unused Error ([ea794e6](https://github.com/leo91000/archimedes/commit/ea794e6))
* chore: Refactor worker ([2e06b42](https://github.com/leo91000/archimedes/commit/2e06b42))
* chore: Added example ([4273672](https://github.com/leo91000/archimedes/commit/4273672))
* chore: Clippy fixes ([db5ec81](https://github.com/leo91000/archimedes/commit/db5ec81))
* chore: extract escape_identifier ([cb423aa](https://github.com/leo91000/archimedes/commit/cb423aa))
* chore: Remove .env file ([edfc81c](https://github.com/leo91000/archimedes/commit/edfc81c))
* chore: Gitignore .env file ([4a61b9a](https://github.com/leo91000/archimedes/commit/4a61b9a))

### 🧪 Tests

* test: Add CrontabTimer tests ([a432ad8](https://github.com/leo91000/archimedes/commit/a432ad8))

### 📝 Docs

* docs: Add code comment on WorkerHelpers and add_job ([ddb97a8](https://github.com/leo91000/archimedes/commit/ddb97a8))
* docs: Added should_run_at documentation ([3b9fe96](https://github.com/leo91000/archimedes/commit/3b9fe96))

### 🤖 CI

* ci: Update release script ([3614a76](https://github.com/leo91000/archimedes/commit/3614a76))
* ci: Add renovate ([a78ffcf](https://github.com/leo91000/archimedes/commit/a78ffcf))
* ci: Remove all features flags on clippy check ([fb20e9b](https://github.com/leo91000/archimedes/commit/fb20e9b))
* ci: Add CI ([80d7fb5](https://github.com/leo91000/archimedes/commit/80d7fb5))

### 🛠 Dev

* dev(release): Fix changelog not using latest tag for new changelog ([eae80d6](https://github.com/leo91000/archimedes/commit/eae80d6))
* dev(release): Remove unused import ([04cd052](https://github.com/leo91000/archimedes/commit/04cd052))
* dev(release): Add URL to tag release in github ([6266cc2](https://github.com/leo91000/archimedes/commit/6266cc2))
* dev: Print error to STERR instead of STDOUT ([8fe3ecd](https://github.com/leo91000/archimedes/commit/8fe3ecd))
* dev: Use `git push --tags` command instead of `git push --follow-tags` ([625fd10](https://github.com/leo91000/archimedes/commit/625fd10))
* dev: Fix release script adding dependencies ([5c7cb61](https://github.com/leo91000/archimedes/commit/5c7cb61))

### 🚧 WIP

* wip: Adds signal handling ([a8d11b2](https://github.com/leo91000/archimedes/commit/a8d11b2))
* wip: first attempts at crontab_runner ([4c59b2e](https://github.com/leo91000/archimedes/commit/4c59b2e))
* wip: attempt at nom parsing crontab ([c48e972](https://github.com/leo91000/archimedes/commit/c48e972))
* wip: dynamic fn map ([8464613](https://github.com/leo91000/archimedes/commit/8464613))


## [0.3.2](https://github.com/leo91000/archimedes/releases/tag/archimedes@0.3.2)


### 🛠 Dev

* dev(release): Fix changelog not using latest tag for new changelog ([eae80d6](https://github.com/leo91000/archimedes/commit/eae80d6))
* dev(release): Remove unused import ([04cd052](https://github.com/leo91000/archimedes/commit/04cd052))


## [0.3.1](https://github.com/leo91000/archimedes/releases/tag/archimedes@0.3.1)


### 🧹 chores

* chore(release): archimedes_migrations@0.2.4 ([ad5a70d](https://github.com/leo91000/archimedes/commit/ad5a70d))
* chore(release): archimedes_crontab_runner@0.4.2 ([06bca65](https://github.com/leo91000/archimedes/commit/06bca65))
* chore(release): archimedes_crontab_parser@0.4.2 ([eff739d](https://github.com/leo91000/archimedes/commit/eff739d))
* chore(release): archimedes_shutdown_signal@0.2.4 ([0ca921b](https://github.com/leo91000/archimedes/commit/0ca921b))
* chore(release): archimedes@0.3.1 ([4316b3d](https://github.com/leo91000/archimedes/commit/4316b3d))
* chore(release): archimedes_migrations@0.2.3 ([4ea2dc3](https://github.com/leo91000/archimedes/commit/4ea2dc3))
* chore(release): archimedes_crontab_runner@0.4.1 ([3a5f858](https://github.com/leo91000/archimedes/commit/3a5f858))
* chore(release): archimedes_crontab_parser@0.4.1 ([c5cec18](https://github.com/leo91000/archimedes/commit/c5cec18))
* chore(release): archimedes_shutdown_signal@0.2.3 ([08fc8d7](https://github.com/leo91000/archimedes/commit/08fc8d7))
* chore(deps): update rust crate toml_edit to 0.19.8 ([828339d](https://github.com/leo91000/archimedes/commit/828339d))
* chore(deps): update all non-major dependencies ([85e3b4b](https://github.com/leo91000/archimedes/commit/85e3b4b))
* chore: Release script now update dependencies version for non updated packages ([25c97a0](https://github.com/leo91000/archimedes/commit/25c97a0))

### 🛠 Dev

* dev(release): Add URL to tag release in github ([6266cc2](https://github.com/leo91000/archimedes/commit/6266cc2))
* dev: Print error to STERR instead of STDOUT ([8fe3ecd](https://github.com/leo91000/archimedes/commit/8fe3ecd))
* dev: Use `git push --tags` command instead of `git push --follow-tags` ([625fd10](https://github.com/leo91000/archimedes/commit/625fd10))
* dev: Fix release script adding dependencies ([5c7cb61](https://github.com/leo91000/archimedes/commit/5c7cb61))


## 0.3.0


### 🧹 chores

* chore(release): archimedes_migrations@0.2.3 ([4ea2dc3](https://github.com/leo91000/archimedes/commit/4ea2dc3))
* chore(release): archimedes_crontab_runner@0.4.1 ([3a5f858](https://github.com/leo91000/archimedes/commit/3a5f858))
* chore(release): archimedes_crontab_parser@0.4.1 ([c5cec18](https://github.com/leo91000/archimedes/commit/c5cec18))
* chore(release): archimedes_shutdown_signal@0.2.3 ([08fc8d7](https://github.com/leo91000/archimedes/commit/08fc8d7))
* chore(deps): update rust crate toml_edit to 0.19.8 ([828339d](https://github.com/leo91000/archimedes/commit/828339d))
* chore(deps): update all non-major dependencies ([85e3b4b](https://github.com/leo91000/archimedes/commit/85e3b4b))
* chore: Release script now update dependencies version for non updated packages ([25c97a0](https://github.com/leo91000/archimedes/commit/25c97a0))

### 🛠 Dev

* dev: Fix release script adding dependencies ([5c7cb61](https://github.com/leo91000/archimedes/commit/5c7cb61))

## 0.2.0


### ✨Features

* feat: Add release xtask (#32) ([f7fee4d](https://github.com/leo91000/archimedes/commit/f7fee4d))
* feat: Cron runner done ✔️ ([361906e](https://github.com/leo91000/archimedes/commit/361906e))
* feat: Add backfill handling for crontab ([3775f4f](https://github.com/leo91000/archimedes/commit/3775f4f))
* feat: Added utilities for `CrontabFill` ([59bb0cf](https://github.com/leo91000/archimedes/commit/59bb0cf))
* feat: Handle process job error and stop stream ([6301761](https://github.com/leo91000/archimedes/commit/6301761))
* feat: Done with parsing crontab ([39fba1a](https://github.com/leo91000/archimedes/commit/39fba1a))
* feat: All parsing done ([75c5429](https://github.com/leo91000/archimedes/commit/75c5429))
* feat: Add query parser ([579e34d](https://github.com/leo91000/archimedes/commit/579e34d))
* feat: Can now complete jobs ! ([efd829a](https://github.com/leo91000/archimedes/commit/efd829a))
* feat: First working POC of hashmap of async fns ([e2e30dc](https://github.com/leo91000/archimedes/commit/e2e30dc))
* feat: Add migration ([26492a1](https://github.com/leo91000/archimedes/commit/26492a1))
* feat: first commit ([0cd3b97](https://github.com/leo91000/archimedes/commit/0cd3b97))

### 🐛 Fixes

* fix: Add correct feature flag for sqlx dependency ([15f8330](https://github.com/leo91000/archimedes/commit/15f8330))
* fix: Fix typo in Cargo package keywords ([012d4ee](https://github.com/leo91000/archimedes/commit/012d4ee))
* fix: use modulus instead of substraction for duration remaining ([9ea0a52](https://github.com/leo91000/archimedes/commit/9ea0a52))

### 🧹 chores

* chore(release): archimedes_migrations@0.2.2 ([d3ec037](https://github.com/leo91000/archimedes/commit/d3ec037))
* chore(release): archimedes_crontab_runner@0.4.0 ([6ec53f6](https://github.com/leo91000/archimedes/commit/6ec53f6))
* chore(release): archimedes_crontab_parser@0.4.0 ([be084df](https://github.com/leo91000/archimedes/commit/be084df))
* chore(release): archimedes_shutdown_signal@0.2.2 ([d894609](https://github.com/leo91000/archimedes/commit/d894609))
* chore(release): archimedes_crontab_types@0.4.0 ([e82bf12](https://github.com/leo91000/archimedes/commit/e82bf12))
* chore(shutdown_signal): Use tokio macros features ([674f1ec](https://github.com/leo91000/archimedes/commit/674f1ec))
* chore(release): archimedes@0.1.0 ([4b2b809](https://github.com/leo91000/archimedes/commit/4b2b809))
* chore(release): archimedes_migrations@0.1.1 ([c10a4d2](https://github.com/leo91000/archimedes/commit/c10a4d2))
* chore(release): archimedes_crontab_runner@0.2.0 ([7d03c47](https://github.com/leo91000/archimedes/commit/7d03c47))
* chore(release): archimedes_crontab_parser@0.2.0 ([06f7db2](https://github.com/leo91000/archimedes/commit/06f7db2))
* chore(release): archimedes_shutdown_signal@0.1.1 ([a1c332a](https://github.com/leo91000/archimedes/commit/a1c332a))
* chore(release): archimedes_crontab_types@0.2.0 ([a910b4f](https://github.com/leo91000/archimedes/commit/a910b4f))
* chore(deps): update rust crate serde to 1.0.158 ([4643dcb](https://github.com/leo91000/archimedes/commit/4643dcb))
* chore(deps): update all non-major dependencies ([629a3dd](https://github.com/leo91000/archimedes/commit/629a3dd))
* chore(deps): update rust crate serde to 1.0.156 ([86685ec](https://github.com/leo91000/archimedes/commit/86685ec))
* chore(deps): update rust crate chrono to 0.4.24 ([5676a7c](https://github.com/leo91000/archimedes/commit/5676a7c))
* chore(deps): update rust crate serde to 1.0.155 ([f98fde2](https://github.com/leo91000/archimedes/commit/f98fde2))
* chore(deps): update rust crate futures to 0.3.27 ([2163377](https://github.com/leo91000/archimedes/commit/2163377))
* chore(deps): update rust crate serde to 1.0.154 ([abddcf5](https://github.com/leo91000/archimedes/commit/abddcf5))
* chore(deps): update rust crate serde to 1.0.153 ([374f207](https://github.com/leo91000/archimedes/commit/374f207))
* chore(deps): update rust crate thiserror to 1.0.39 ([0790a3f](https://github.com/leo91000/archimedes/commit/0790a3f))
* chore(deps): update rust crate serde_json to 1.0.94 ([a969360](https://github.com/leo91000/archimedes/commit/a969360))
* chore(deps): update rust crate serde_qs to 0.12.0 ([94df8c9](https://github.com/leo91000/archimedes/commit/94df8c9))
* chore(deps): update rust crate tokio to 1.26.0 ([9d8cd06](https://github.com/leo91000/archimedes/commit/9d8cd06))
* chore(deps): update rust crate once_cell to 1.17.1 ([9e9d8aa](https://github.com/leo91000/archimedes/commit/9e9d8aa))
* chore(deps): update rust crate serde_json to 1.0.93 ([7eb2054](https://github.com/leo91000/archimedes/commit/7eb2054))
* chore(deps): update all non-major dependencies ([3ecb31d](https://github.com/leo91000/archimedes/commit/3ecb31d))
* chore(deps): update rust crate futures to 0.3.26 ([8a89947](https://github.com/leo91000/archimedes/commit/8a89947))
* chore(deps): update rust crate tokio to 1.25.0 ([b28f180](https://github.com/leo91000/archimedes/commit/b28f180))
* chore(deps): update rust crate tokio to 1.24.2 ([035b7fa](https://github.com/leo91000/archimedes/commit/035b7fa))
* chore(deps): update rust crate nom to 7.1.3 ([5833efd](https://github.com/leo91000/archimedes/commit/5833efd))
* chore(deps): update rust crate serde_qs to 0.11.0 ([e6700bc](https://github.com/leo91000/archimedes/commit/e6700bc))
* chore(deps): update rust crate tokio to 1.24.1 ([9bc0335](https://github.com/leo91000/archimedes/commit/9bc0335))
* chore(deps): update rust crate tokio to 1.24.0 ([43ebddf](https://github.com/leo91000/archimedes/commit/43ebddf))
* chore(deps): update rust crate tokio to 1.23.1 ([d20c0b6](https://github.com/leo91000/archimedes/commit/d20c0b6))
* chore(deps): update rust crate nom to 7.1.2 ([038f4d2](https://github.com/leo91000/archimedes/commit/038f4d2))
* chore(deps): update rust crate once_cell to 1.17.0 ([c52bb61](https://github.com/leo91000/archimedes/commit/c52bb61))
* chore(deps): update rust crate serde to 1.0.152 ([a6115cb](https://github.com/leo91000/archimedes/commit/a6115cb))
* chore(deps): update rust crate num_cpus to 1.15.0 ([2a7ef10](https://github.com/leo91000/archimedes/commit/2a7ef10))
* chore: Fix error in code block in README ([3bf9f51](https://github.com/leo91000/archimedes/commit/3bf9f51))
* chore: Add differences with graphile-worker in README ([bce3367](https://github.com/leo91000/archimedes/commit/bce3367))
* chore: Add crontab runner to the worker main run function ([340445a](https://github.com/leo91000/archimedes/commit/340445a))
* chore: Add license field for crontab_runner toml file ([9266308](https://github.com/leo91000/archimedes/commit/9266308))
* chore: Specify version for workspace packages ([8e03f22](https://github.com/leo91000/archimedes/commit/8e03f22))
* chore: Remove keywords and categories from packages metadata ([798bded](https://github.com/leo91000/archimedes/commit/798bded))
* chore: Include https:// in package metadata documentation and homepage ([ebffd12](https://github.com/leo91000/archimedes/commit/ebffd12))
* chore: Add license to crontab_types ([3cd31cb](https://github.com/leo91000/archimedes/commit/3cd31cb))
* chore: Prepare packages for publishing ([5d99f5c](https://github.com/leo91000/archimedes/commit/5d99f5c))
* chore: Apply clippy lint ([66e3894](https://github.com/leo91000/archimedes/commit/66e3894))
* chore(deps): update all non-major dependencies ([bdb33af](https://github.com/leo91000/archimedes/commit/bdb33af))
* chore: Remove unused deps ([bb09685](https://github.com/leo91000/archimedes/commit/bb09685))
* chore: Remove nightly flag ([05b4c63](https://github.com/leo91000/archimedes/commit/05b4c63))
* chore: Allow dead code for temporarly unused function ([e5b4329](https://github.com/leo91000/archimedes/commit/e5b4329))
* chore: Clippy fixes ([506f98c](https://github.com/leo91000/archimedes/commit/506f98c))
* chore: Remove unused test ([5ac1deb](https://github.com/leo91000/archimedes/commit/5ac1deb))
* chore: Improve README ([d0434ce](https://github.com/leo91000/archimedes/commit/d0434ce))
* chore: Fix typo ([6557171](https://github.com/leo91000/archimedes/commit/6557171))
* chore: Add README ([5ab6f7f](https://github.com/leo91000/archimedes/commit/5ab6f7f))
* chore: Refactor folder structure ([ed29cec](https://github.com/leo91000/archimedes/commit/ed29cec))
* chore: Use u32 for crontab value ([956937e](https://github.com/leo91000/archimedes/commit/956937e))
* chore: Update schedule_crontab_jobs_at signature ([8d5e1e3](https://github.com/leo91000/archimedes/commit/8d5e1e3))
* chore: Refactor folder structure ([df41490](https://github.com/leo91000/archimedes/commit/df41490))
* chore: reexport error kind ([f6921a8](https://github.com/leo91000/archimedes/commit/f6921a8))
* chore: Remove unused regexes module ([c9cdf04](https://github.com/leo91000/archimedes/commit/c9cdf04))
* chore: Replace manual digit parsing with character::complete::u8 ([f5d680d](https://github.com/leo91000/archimedes/commit/f5d680d))
* chore: cleanup ([f7647a6](https://github.com/leo91000/archimedes/commit/f7647a6))
* chore: Remove empty file ([e748520](https://github.com/leo91000/archimedes/commit/e748520))
* chore: Refactor folder structure ([fdb0fc8](https://github.com/leo91000/archimedes/commit/fdb0fc8))
* chore: Remove unused Error ([ea794e6](https://github.com/leo91000/archimedes/commit/ea794e6))
* chore: Refactor worker ([2e06b42](https://github.com/leo91000/archimedes/commit/2e06b42))
* chore: Added example ([4273672](https://github.com/leo91000/archimedes/commit/4273672))
* chore: Clippy fixes ([db5ec81](https://github.com/leo91000/archimedes/commit/db5ec81))
* chore: extract escape_identifier ([cb423aa](https://github.com/leo91000/archimedes/commit/cb423aa))
* chore: Remove .env file ([edfc81c](https://github.com/leo91000/archimedes/commit/edfc81c))
* chore: Gitignore .env file ([4a61b9a](https://github.com/leo91000/archimedes/commit/4a61b9a))

### 🧪 Tests

* test: Add CrontabTimer tests ([a432ad8](https://github.com/leo91000/archimedes/commit/a432ad8))

### 📝 Docs

* docs: Added should_run_at documentation ([3b9fe96](https://github.com/leo91000/archimedes/commit/3b9fe96))

### 🤖 CI

* ci: Update release script ([3614a76](https://github.com/leo91000/archimedes/commit/3614a76))
* ci: Add renovate ([a78ffcf](https://github.com/leo91000/archimedes/commit/a78ffcf))
* ci: Remove all features flags on clippy check ([fb20e9b](https://github.com/leo91000/archimedes/commit/fb20e9b))
* ci: Add CI ([80d7fb5](https://github.com/leo91000/archimedes/commit/80d7fb5))

### 🚧 WIP

* wip: Adds signal handling ([a8d11b2](https://github.com/leo91000/archimedes/commit/a8d11b2))
* wip: first attempts at crontab_runner ([4c59b2e](https://github.com/leo91000/archimedes/commit/4c59b2e))
* wip: attempt at nom parsing crontab ([c48e972](https://github.com/leo91000/archimedes/commit/c48e972))
* wip: dynamic fn map ([8464613](https://github.com/leo91000/archimedes/commit/8464613))






