# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.2] - 2026-12-05

### Changed
- MCP tool surface: annotations on all six tools, explicit output schema for `get_last_crash`, TDQS-oriented tool descriptions.

## [0.3.1] - 2026-12-03

### Added

- `logcut serve-http` (feature `http`): serves the MCP tools over Streamable HTTP at `/mcp` for hosted deployments, with `--host` / `--port` and `LOGCUT_HTTP_HOST` / `LOGCUT_HTTP_PORT`.
- Root `Dockerfile` and `.dockerignore` for a small Alpine container running the HTTP server.
- MCP Registry metadata (`server.json`), README badge, and `mcp-name` marker for MCPRush listing and ownership verification.

### Changed

- MCP `initialize` now reports `logcut` and the crate version in `serverInfo` instead of the `rmcp` SDK defaults.
- Shortened MCP Registry `server.json` description to meet the 100-character limit.

## [0.3.0] - 2026-11-28

### Added

- `slice_log` now detects NDJSON automatically, strips `pid`/`hostname`/`v`, supports `min_level` and repeatable `where_filters`, and attaches up to five correlated `INFO`/`WARN` breadcrumbs to errors sharing a `trace_id` or `request_id`.
- `slice_test` and `logcut test [FILE]` strip passing lines from cargo, pytest, jest/vitest, and go test output while preserving assertion diffs and mapping failures to `path:line` source snippets.
- `logcut watch -- <COMMAND...>` streams a child command, keeps a 500-line ring buffer, and atomically writes `.logcut/last-crash.md` plus a `.logcut/.gitignore` containing `*` on a detected crash or non-zero exit.
- MCP tools `slice_test` and `get_last_crash`, exposed through the same `JsonSchema` contracts as the Rust core.

### Fixed

- Unknown `--min-level` values and malformed `--where` filters now fail with clear core-level validation errors for CLI, MCP, and direct callers.
- `.logcut/.gitignore` is now written atomically alongside crash reports. `--ring-lines 0` is rejected, invalid `min_level` diagnostics list the accepted `warning` alias, and `logcut test --raw-text` no longer reads piped stdin.

## [0.2.0] - 2026-11-27

### Added

- `slice_build`: compiler error cascade slicing for `rustc`/`cargo`, `tsc`, `go build`, and `gcc`/`clang`, exposed through MCP, the agent loop, and `logcut build [FILE]` (or piped stdin). Repeated cascades collapse into root causes with occurrence counts and `path:line` source snippets.
- `.github/workflows/ci.yml`: fmt, clippy, and tests on Linux, macOS, and Windows; an MCP-only build check; and tagged release archives with SHA-256 checksums.
- Integration fixtures for Rust, TypeScript, Go, and clang compiler errors.
- README updates for compiler slicing and bounded build-log tailing.

### Changed

- Broadened the product description from stacktrace/runtime log slicing to include compiler errors. Existing tool contracts and the five architectural invariants are unchanged.

### Fixed

- Made log statistics assertions CRLF-safe so the test suite passes on Windows.

## [0.1.0] - 2026-11-27

### Added

- First release: a pure-Rust core with secret/PII redaction, error-burst deduplication, multi-language stacktrace parsing (Rust, Python, JS/TS, Go, Java/JVM), vendor-frame collapsing, and crash-line source context.
- MCP stdio server (`logcut mcp`) with `slice_log`, `slice_container`, and `slice_service` tools, plus the agentic `logcut ask` loop.
- CLI commands `slice`, `docker`, `journal`, `ask`, `mcp`, and `init`; `--stats` writes size/token statistics to stderr so stdout stays pipe-safe.
- `logcut init` server configs and `/debug-log` slash commands for OpenCode, Claude Code, and Cursor.
- Dual licensing under MIT or Apache-2.0, at your option.
