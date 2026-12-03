# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.7.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.7.0...graphile_worker_ctx-v0.7.1) - 2026-12-03

### Other

- updated the following local packages: graphile_worker_database, graphile_worker_job

## [0.7.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.6.6...graphile_worker_ctx-v0.7.0) - 2026-11-23

### Other

- [**breaking**] `WorkerContext` exposes the new `Job` and database types from the `time` migration ([#587](https://github.com/leo91000/graphile_worker_rs/pull/587))

## [0.6.6](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.6.5...graphile_worker_ctx-v0.6.6) - 2026-11-10

### Other

- update Cargo.toml dependencies

## [0.6.5](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.6.4...graphile_worker_ctx-v0.6.5) - 2026-10-08

### Other

- updated the following local packages: graphile_worker_task_details

## [0.6.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.6.3...graphile_worker_ctx-v0.6.4) - 2026-10-06

### Other

- update Cargo.toml dependencies

## [0.6.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.6.2...graphile_worker_ctx-v0.6.3) - 2026-09-29

### Other

- update Cargo.toml dependencies

## [0.6.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.6.1...graphile_worker_ctx-v0.6.2) - 2026-07-19

### Fixed

- use SPDX license = "MIT" instead of license-file ([#473](https://github.com/leo91000/graphile_worker_rs/pull/473))

## [0.6.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.6.0...graphile_worker_ctx-v0.6.1) - 2026-06-27

### Other

- update Cargo.toml dependencies

## [0.6.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.5.2...graphile_worker_ctx-v0.6.0) - 2026-06-09

### Other

- clean worker architecture

## [0.5.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.5.1...graphile_worker_ctx-v0.5.2) - 2026-05-23

### Other

- updated the following local packages: graphile_worker_database

## [0.5.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.5.0...graphile_worker_ctx-v0.5.1) - 2026-05-12

### Other

- organize admin UI and workspace deps
- add CLI crate and prefix crate folders

## [0.5.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.4.2...graphile_worker_ctx-v0.5.0) - 2026-05-11

### Added

- support multiple postgres drivers
- add async runtime support

### Fixed

- address postgres driver review feedback
- address follow-up review comments
- address throughput PR review comments

### Other

- improve perf PR coverage
- improve worker throughput

## [0.4.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.4.1...graphile_worker_ctx-v0.4.2) - 2026-02-25

### Fixed

- update repository links in all crate manifests

## [0.4.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.4.0...graphile_worker_ctx-v0.4.1) - 2026-02-04

### Other

- update Cargo.toml dependencies

## [0.4.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.3.2...graphile_worker_ctx-v0.4.0) - 2025-12-25

### Other

- replace manual builders with derive_builder macro

## [0.3.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.3.1...graphile_worker_ctx-v0.3.2) - 2025-12-24

### Other

- update Cargo.toml dependencies

## [0.3.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.3.0...graphile_worker_ctx-v0.3.1) - 2025-12-22

### Other

- update Cargo.toml dependencies

## [0.3.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.2.5...graphile_worker_ctx-v0.3.0) - 2025-09-19

### Added

- WorkerContext helpers and schema threading

## [0.2.5](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.2.4...graphile_worker_ctx-v0.2.5) - 2025-06-10

### Other

- update Cargo.toml dependencies

## [0.2.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.2.3...graphile_worker_ctx-v0.2.4) - 2025-04-24

### Other

- Improve documentation

## [0.2.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.2.2...graphile_worker_ctx-v0.2.3) - 2025-04-17

### Other

- update Cargo.toml dependencies

## [0.2.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.2.1...graphile_worker_ctx-v0.2.2) - 2025-04-17

### Other

- update Cargo.toml dependencies

## [0.2.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.2.0...graphile_worker_ctx-v0.2.1) - 2024-05-29

### Added
- Add get_ext() helper method on WorkerContext

## [0.2.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.1.2...graphile_worker_ctx-v0.2.0) - 2024-05-28

### Added
- Add extensions supports

## [0.1.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.1.1...graphile_worker_ctx-v0.1.2) - 2024-05-08

### Other
- update Cargo.toml dependencies

## [0.1.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_ctx-v0.1.0...graphile_worker_ctx-v0.1.1) - 2024-02-28

### Other
- updated the following local packages: graphile_worker_job
