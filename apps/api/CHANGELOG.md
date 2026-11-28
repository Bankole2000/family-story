# Changelog — api

All notable changes to this app are recorded here. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/) and are tagged `api-vX.Y.Z`.

## [Unreleased]
### Added
- `GET /health`: reports whether PostgreSQL and Neo4j answer (200 `ok` or 503 `degraded`).
- `X-Request-Id` on every response, the standard JSON error body for errors (including unknown paths and panics), and CORS for the web and app clients.
- OpenAPI spec generated into `packages/api-contract/openapi.json`.
### Changed
### Fixed
### Removed
