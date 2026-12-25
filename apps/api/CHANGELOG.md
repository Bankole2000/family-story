# Changelog — api

All notable changes to this app are recorded here. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/) and are tagged `api-vX.Y.Z`.

## [Unreleased]
### Added
- `GET /health`: reports whether PostgreSQL and Neo4j answer (200 `ok` or 503 `degraded`).
- `X-Request-Id` on every response, the standard JSON error body for errors (including unknown paths and panics), and CORS for the web and app clients.
- OpenAPI spec generated into `packages/api-contract/openapi.json`.
- Email and password accounts under `/v1`: `POST /v1/auth/signup`, `POST /v1/auth/signin`, `POST /v1/auth/signout` (this session only) and `GET /v1/me`. Sessions are the httpOnly `fs_session` cookie (web, with `X-CSRF: 1` on unsafe requests) or a bearer token (app), and last `SESSION_TTL_DAYS` (30) since last use. Passwords are stored as argon2id hashes and tokens as SHA-256 hashes.
- `GET /v1/meta` (public): the api version, `MIN_APP_VERSION` and the Google OAuth client IDs.
- Settings `PASSWORD_MIN_LENGTH`, `SESSION_TTL_DAYS`, `API_COOKIE_SECURE`, `MIN_APP_VERSION`, `GOOGLE_CLIENT_ID_WEB` and `GOOGLE_CLIENT_ID_ANDROID`; CORS now allows credentials and the `X-CSRF` header.
- Validation errors may carry `fields`, a message for each invalid field.
### Changed
### Fixed
### Removed
