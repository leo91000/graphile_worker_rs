# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.2.0...graphile_worker_cli-v0.2.1) - 2026-12-10

### Added

- synchronize migration hooks and PostgreSQL connections ([#588](https://github.com/leo91000/graphile_worker_rs/pull/588))

## [0.2.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.13...graphile_worker_cli-v0.2.0) - 2026-11-23

### Other

- [**breaking**] Replace Chrono with time ([#587](https://github.com/leo91000/graphile_worker_rs/pull/587))

## [0.1.13](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.12...graphile_worker_cli-v0.1.13) - 2026-11-10

### Added

- port upstream SQL retries and maintenance helpers ([#576](https://github.com/leo91000/graphile_worker_rs/pull/576))

## [0.1.12](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.11...graphile_worker_cli-v0.1.12) - 2026-10-11

### Other

- update Cargo.toml dependencies

## [0.1.11](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.10...graphile_worker_cli-v0.1.11) - 2026-10-08

### Other

- updated the following local packages: graphile_worker, graphile_worker_admin_ui

## [0.1.10](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.9...graphile_worker_cli-v0.1.10) - 2026-10-08

### Other

- updated the following local packages: graphile_worker, graphile_worker_admin_ui

## [0.1.9](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.8...graphile_worker_cli-v0.1.9) - 2026-10-08

### Other

- updated the following local packages: graphile_worker, graphile_worker_admin_ui

## [0.1.8](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.7...graphile_worker_cli-v0.1.8) - 2026-10-06

### Other

- update Cargo.toml dependencies

## [0.1.7](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.6...graphile_worker_cli-v0.1.7) - 2026-09-29

### Fixed

- retain pending job returns through cancellation
- finish local queue release before shutdown

### Other

- explain queue and recovery contracts

## [0.1.6](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.5...graphile_worker_cli-v0.1.6) - 2026-07-19

### Other

- update Cargo.toml dependencies

## [0.1.5](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.4...graphile_worker_cli-v0.1.5) - 2026-07-10

### Other

- updated the following local packages: graphile_worker, graphile_worker_admin_ui

## [0.1.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.3...graphile_worker_cli-v0.1.4) - 2026-06-27

### Other

- update Cargo.toml dependencies

## [0.1.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.2...graphile_worker_cli-v0.1.3) - 2026-06-09

### Added

- *(recovery)* add sweep-stale-workers CLI and admin UI panel

### Other

- raise patch coverage for admin cleanup PR
- clean worker architecture
- split worker utilities and runner sources
- clean up recovery architecture
- Extract admin API and split recovery modules
- *(recovery)* document and test recovery behavior
- escape identifiers without database query
- address sqlx upgrade review comments
- migrate to sqlx 0.9

## [0.1.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.1...graphile_worker_cli-v0.1.2) - 2026-05-23

### Other

- updated the following local packages: graphile_worker, graphile_worker_admin_ui

## [0.1.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_cli-v0.1.0...graphile_worker_cli-v0.1.1) - 2026-05-12

### Other

- updated the following local packages: graphile_worker, graphile_worker_admin_ui
