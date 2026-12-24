# Changelog

## [0.6.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.6.0...graphile_worker_migrations-v0.6.1) - 2026-12-24

### Added

- synchronize migration hooks and PostgreSQL connections ([#588](https://github.com/leo91000/graphile_worker_rs/pull/588))

### Fixed

- synchronize upstream PostgreSQL retry and shutdown behavior ([#591](https://github.com/leo91000/graphile_worker_rs/pull/591))

## [0.6.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.5.0...graphile_worker_migrations-v0.6.0) - 2026-11-23

### Added

- port historical migration and cron behavior ([#585](https://github.com/leo91000/graphile_worker_rs/pull/585))

### Other

- [**breaking**] Migration functions accept the database types from the `time` migration ([#587](https://github.com/leo91000/graphile_worker_rs/pull/587))

## [0.5.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.24...graphile_worker_migrations-v0.5.0) - 2026-11-10

### Other

- update Cargo.toml dependencies

## [0.4.24](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.23...graphile_worker_migrations-v0.4.24) - 2026-10-11

### Other

- update Cargo.toml dependencies

## [0.4.23](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.22...graphile_worker_migrations-v0.4.23) - 2026-10-06

### Other

- update Cargo.toml dependencies

## [0.4.22](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.21...graphile_worker_migrations-v0.4.22) - 2026-09-29

### Fixed

- keep retired jobs exhausted during recovery
- synchronize upstream queue and database behavior

## [0.4.21](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.20...graphile_worker_migrations-v0.4.21) - 2026-07-19

### Fixed

- use SPDX license = "MIT" instead of license-file ([#473](https://github.com/leo91000/graphile_worker_rs/pull/473))

## [0.4.20](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.19...graphile_worker_migrations-v0.4.20) - 2026-07-10

### Fixed

- handle concurrent migrations

### Other

- cover concurrent migration branches

## [0.4.19](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.18...graphile_worker_migrations-v0.4.19) - 2026-06-27

### Other

- updated the following local packages: graphile_worker_database, graphile_worker_migrations_macros

## [0.4.18](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.17...graphile_worker_migrations-v0.4.18) - 2026-06-09

### Added

- *(recovery)* add worker heartbeat recovery and shutdown job return

### Fixed

- *(recovery)* harden worker recovery

### Other

- split shutdown config and migration registry
- split migration sql module
- clean up migration loading
- clean worker architecture
- split large modules and tests
- migrate to sqlx 0.9

## [0.4.17](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.16...graphile_worker_migrations-v0.4.17) - 2026-05-23

### Fixed

- accept transaction executors for add_job

## [0.4.16](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.15...graphile_worker_migrations-v0.4.16) - 2026-05-12

### Other

- organize admin UI and workspace deps
- add CLI crate and prefix crate folders

## [0.4.15](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.14...graphile_worker_migrations-v0.4.15) - 2026-05-11

### Added

- support multiple postgres drivers
- add async runtime support

### Fixed

- address postgres driver review feedback
- address throughput PR review comments

### Other

- increase project coverage

## [0.4.14](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.13...graphile_worker_migrations-v0.4.14) - 2026-02-25

### Fixed

- update repository links in all crate manifests

## [0.4.13](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.12...graphile_worker_migrations-v0.4.13) - 2026-02-15

### Fixed

- eliminate add_jobs key race with transaction locks

## [0.4.12](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.11...graphile_worker_migrations-v0.4.12) - 2026-02-04

### Other

- update Cargo.toml dependencies

## [0.4.11](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.10...graphile_worker_migrations-v0.4.11) - 2025-12-22

### Other

- update Cargo.toml dependencies

## [0.4.10](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.9...graphile_worker_migrations-v0.4.10) - 2025-12-06

### Other

- update Cargo.toml dependencies

## [0.4.9](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.8...graphile_worker_migrations-v0.4.9) - 2025-10-31

### Other

- update Cargo.toml dependencies

## [0.4.8](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.7...graphile_worker_migrations-v0.4.8) - 2025-09-19

### Other

- update Cargo.toml dependencies

## [0.4.7](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.6...graphile_worker_migrations-v0.4.7) - 2025-06-10

### Other

- update Cargo.toml dependencies

## [0.4.6](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.5...graphile_worker_migrations-v0.4.6) - 2025-04-17

### Other

- *(deps)* update rust crate nom to v8.0.0

## [0.4.5](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.4...graphile_worker_migrations-v0.4.5) - 2025-04-17

### Other

- update Cargo.toml dependencies

## [0.4.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.3...graphile_worker_migrations-v0.4.4) - 2024-05-28

### Other
- update Cargo.toml dependencies

## [0.4.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.2...graphile_worker_migrations-v0.4.3) - 2024-05-08

### Other
- update Cargo.toml dependencies

## [0.4.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.1...graphile_worker_migrations-v0.4.2) - 2024-02-14

### Other
- update Cargo.toml dependencies

## [0.4.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.4.0...graphile_worker_migrations-v0.4.1) - 2024-02-12

### Other
- Add cron test

## [0.4.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.3.1...graphile_worker_migrations-v0.4.0) - 2024-02-07

### Added
- Make add_job util returns the DbJob
- Add migration 11 locked job error

## [0.3.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_migrations-v0.3.0...graphile_worker_migrations-v0.3.1) - 2024-02-04

### Other
- Add the first integration test

## [0.2.4](https://github.com/leo91000/graphile_worker/releases/tag/archimedes_migrations@0.2.4)


### ✨Features

* feat: Sync with latest graphile worker changes ([ab25f29](https://github.com/leo91000/archimedes/commit/ab25f29))

### 🐛 Fixes

* fix: Rustfmt ([39841ad](https://github.com/leo91000/archimedes/commit/39841ad))

### 🧹 chores

* chore: Fmt ([170ef3c](https://github.com/leo91000/archimedes/commit/170ef3c))
* chore(deps): update all non-major dependencies ([554a4c0](https://github.com/leo91000/archimedes/commit/554a4c0))
* chore(deps): update all non-major dependencies ([3731c13](https://github.com/leo91000/archimedes/commit/3731c13))
* chore(deps): update all non-major dependencies ([60d004e](https://github.com/leo91000/archimedes/commit/60d004e))


## [0.2.3](https://github.com/leo91000/archimedes/releases/tag/archimedes_migrations@0.2.3)


### 🧹 chores

* chore(release): archimedes_migrations@0.2.3 ([4ea2dc3](https://github.com/leo91000/archimedes/commit/4ea2dc3))
* chore(deps): update all non-major dependencies ([85e3b4b](https://github.com/leo91000/archimedes/commit/85e3b4b))

### 🛠 Dev

* dev: Fix release script adding dependencies ([5c7cb61](https://github.com/leo91000/archimedes/commit/5c7cb61))


## 0.2.2


### 🧹 chores

* chore(deps): update all non-major dependencies ([85e3b4b](https://github.com/leo91000/archimedes/commit/85e3b4b))

### 🛠 Dev

* dev: Fix release script adding dependencies ([5c7cb61](https://github.com/leo91000/archimedes/commit/5c7cb61))

## 0.2.1


### 🐛 Fixes

* fix: Add correct feature flag for sqlx dependency ([15f8330](https://github.com/leo91000/archimedes/commit/15f8330))
* fix: Fix typo in Cargo package keywords ([012d4ee](https://github.com/leo91000/archimedes/commit/012d4ee))

### 🧹 chores

* chore(release): archimedes_migrations@0.1.1 ([c10a4d2](https://github.com/leo91000/archimedes/commit/c10a4d2))
* chore(deps): update rust crate tokio to 1.26.0 ([9d8cd06](https://github.com/leo91000/archimedes/commit/9d8cd06))
* chore(deps): update rust crate tokio to 1.25.0 ([b28f180](https://github.com/leo91000/archimedes/commit/b28f180))
* chore(deps): update rust crate tokio to 1.24.2 ([035b7fa](https://github.com/leo91000/archimedes/commit/035b7fa))
* chore(deps): update rust crate tokio to 1.24.1 ([9bc0335](https://github.com/leo91000/archimedes/commit/9bc0335))
* chore(deps): update rust crate tokio to 1.24.0 ([43ebddf](https://github.com/leo91000/archimedes/commit/43ebddf))
* chore(deps): update rust crate tokio to 1.23.1 ([d20c0b6](https://github.com/leo91000/archimedes/commit/d20c0b6))
* chore: Remove keywords and categories from packages metadata ([798bded](https://github.com/leo91000/archimedes/commit/798bded))
* chore: Include https:// in package metadata documentation and homepage ([ebffd12](https://github.com/leo91000/archimedes/commit/ebffd12))
* chore: Prepare packages for publishing ([5d99f5c](https://github.com/leo91000/archimedes/commit/5d99f5c))
* chore: Apply clippy lint ([66e3894](https://github.com/leo91000/archimedes/commit/66e3894))
* chore: Clippy fixes ([506f98c](https://github.com/leo91000/archimedes/commit/506f98c))
* chore: Remove unused test ([5ac1deb](https://github.com/leo91000/archimedes/commit/5ac1deb))
* chore: Refactor folder structure ([ed29cec](https://github.com/leo91000/archimedes/commit/ed29cec))

### 🤖 CI

* ci: Update release script ([3614a76](https://github.com/leo91000/archimedes/commit/3614a76))





