# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_queries-v0.3.0...graphile_worker_queries-v0.3.1) - 2026-12-17

### Fixed

- synchronize upstream PostgreSQL retry and shutdown behavior ([#591](https://github.com/leo91000/graphile_worker_rs/pull/591))

## [0.3.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_queries-v0.2.2...graphile_worker_queries-v0.3.0) - 2026-11-23

### Other

- [**breaking**] Replace Chrono with time ([#587](https://github.com/leo91000/graphile_worker_rs/pull/587))

## [0.2.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_queries-v0.2.1...graphile_worker_queries-v0.2.2) - 2026-11-10

### Added

- port upstream SQL retries and maintenance helpers ([#576](https://github.com/leo91000/graphile_worker_rs/pull/576))

## [0.2.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_queries-v0.2.0...graphile_worker_queries-v0.2.1) - 2026-10-11

### Added

- add optional job flag allowlists ([#562](https://github.com/leo91000/graphile_worker_rs/pull/562))

## [0.2.0](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_queries-v0.1.4...graphile_worker_queries-v0.2.0) - 2026-10-08

### Added

- add accepted flag routing ([#546](https://github.com/leo91000/graphile_worker_rs/pull/546))

### Fixed

- [**breaking**] make task cleanup safe against concurrent inserts and cache updates ([#554](https://github.com/leo91000/graphile_worker_rs/pull/554))

## [0.1.4](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_queries-v0.1.3...graphile_worker_queries-v0.1.4) - 2026-10-06

### Other

- update Cargo.toml dependencies

## [0.1.3](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_queries-v0.1.2...graphile_worker_queries-v0.1.3) - 2026-09-29

### Fixed

- keep retired jobs exhausted during recovery
- synchronize upstream queue and database behavior

### Other

- explain queue and recovery contracts

## [0.1.2](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_queries-v0.1.1...graphile_worker_queries-v0.1.2) - 2026-07-19

### Other

- update Cargo.toml dependencies

## [0.1.1](https://github.com/leo91000/graphile_worker_rs/compare/graphile_worker_queries-v0.1.0...graphile_worker_queries-v0.1.1) - 2026-06-27

### Other

- updated the following local packages: graphile_worker_database, graphile_worker_job, graphile_worker_job_spec

## [0.1.0](https://github.com/leo91000/graphile_worker_rs/releases/tag/graphile_worker_queries-v0.1.0) - 2026-06-09

### Added

- support opentelemetry 0.32

### Fixed

- reject mixed opentelemetry feature versions
- accept raw schema inputs in query APIs

### Other

- label query add job spans
- move trace injection to query inserts
- clarify schema input test
- cover schema input compatibility
- split sql queries crate
