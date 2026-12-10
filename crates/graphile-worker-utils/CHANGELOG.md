# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.3.0...graphile_worker_utils-v0.3.1) - 2026-12-10

### Added

- synchronize migration hooks and PostgreSQL connections ([#588](https://github.com/leo91000/graphile_worker_rs/pull/588))

## [0.3.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.2.2...graphile_worker_utils-v0.3.0) - 2026-11-23

### Other

- [**breaking**] Replace Chrono with time ([#587](https://github.com/leo91000/graphile_worker_rs/pull/587))

## [0.2.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.2.1...graphile_worker_utils-v0.2.2) - 2026-11-10

### Added

- port upstream SQL retries and maintenance helpers ([#576](https://github.com/leo91000/graphile_worker_rs/pull/576))

## [0.2.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.2.0...graphile_worker_utils-v0.2.1) - 2026-10-11

### Other

- update Cargo.toml dependencies

## [0.2.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.1.6...graphile_worker_utils-v0.2.0) - 2026-10-08

### Fixed

- [**breaking**] make task cleanup safe against concurrent inserts and cache updates ([#554](https://github.com/leo91000/graphile_worker_rs/pull/554))

### Other

- avoid repeated job scans during queue and task cleanup ([#555](https://github.com/leo91000/graphile_worker_rs/pull/555))

## [0.1.6](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.1.5...graphile_worker_utils-v0.1.6) - 2026-10-08

### Fixed

- prevent queue cleanup from stranding newly added jobs ([#548](https://github.com/leo91000/graphile_worker_rs/pull/548))

## [0.1.5](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.1.4...graphile_worker_utils-v0.1.5) - 2026-10-06

### Other

- update Cargo.toml dependencies

## [0.1.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.1.3...graphile_worker_utils-v0.1.4) - 2026-09-29

### Fixed

- backport cron recovery and queue cleanup fixes

## [0.1.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.1.2...graphile_worker_utils-v0.1.3) - 2026-07-19

### Added

- support custom WorkerUtils executors

## [0.1.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.1.1...graphile_worker_utils-v0.1.2) - 2026-07-10

### Other

- updated the following local packages: graphile_worker_migrations

## [0.1.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_utils-v0.1.0...graphile_worker_utils-v0.1.1) - 2026-06-27

### Other

- add mdBook documentation site

## [0.1.0](https://github.com/leo91000/graphile_worker_rs/releases/tag/graphile_worker_utils-v0.1.0) - 2026-06-09

### Added

- support opentelemetry 0.32

### Other

- remove duplicate utility span labels
- move trace injection to query inserts
- split worker utils and recovery crates
