# logcut MCPRush Managed Hosting Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give `logcut` a Streamable HTTP mode and a small Docker image so it can be published as a paid MCPRush listing under managed hosting, with all six tools declared and host-dependent tools returning clear errors in the container.

**Architecture:** A new gated `http` feature adds `logcut serve-http` on top of the existing `rmcp` tool router. `LogcutServer` carries a `host_tools` flag: stdio keeps host access; HTTP mode marks the three host-dependent tools as unavailable. A root multi-stage Dockerfile builds a static musl binary and starts the HTTP server on `0.0.0.0:8080/mcp`.

**Tech Stack:** Rust 2024, `rmcp` 3.12 (`transport-streamable-http-server`), `axum` 0.8, `tower` (dev, oneshot tests), Alpine/musl Docker image.

**Spec:** `docs/superpowers/specs/2026-11-28-logcut-mcprush-hosting-design.md`

## Global Constraints

- Keep crate version `0.3.0`; no version bump, tag, crates.io publish, merge, or push without explicit approval.
- Default Cargo features stay `["cli", "mcp"]`; `http` is opt-in. `cargo check --no-default-features --features mcp` must keep passing.
- stdio mode unchanged: `logcut mcp` writes only JSON-RPC to stdout.
- All six tools stay declared with unchanged schemas; hosted mode errors, never drops, `slice_container`, `slice_service`, `get_last_crash`.
- MCPRush hosted server: Streamable HTTP on `0.0.0.0:8080/mcp`, no token check, no Host-header loopback restriction, image <= 1024 MB, cold start well under 90 s.
- Follow existing test style in `tests/core_tests.rs` (`serde_json::json!`, tokio test runtime) and one commit per task.

## Review Focus

- **Non-loopback `Host` header** (gateway forwards its own host): the router must accept it. Test: Task 2 `http_accepts_gateway_host_header`.
- **Session id** (rmcp legacy session mode): a `tools/call` after `initialize` must carry the returned `Mcp-Session-Id`. Test: Task 2 `http_initialize_then_tools_list_with_session`.
- **Stdio regression** (host tools must not be disabled locally): Task 1 `stdio_tools_keep_host_access`.
- **Hosted host-tool leak** (container must never attempt `docker`/`journalctl`/local file reads): Task 2 `http_hosted_tools_return_host_only_errors`.
- **Feature gating** (axum must not leak into MCP-only builds): Task 4 `cargo check --no-default-features --features mcp`.

---

### Task 1: Host-only tool guard

**Files:**
- Modify: `src/mcp.rs`
- Test: `src/mcp.rs` (`#[cfg(test)] mod tests` at end)

**Interfaces:**
- Consumes: existing `LogcutServer`, `#[tool_router]` handlers, `core::*` functions.
- Produces: `LogcutServer::with_host_tools(host_tools: bool) -> Self`, `LogcutServer::for_hosted() -> Self`, `pub const HOST_ONLY_TOOL_ERROR: &str`; `new()` unchanged and equivalent to `with_host_tools(true)`.

- [ ] **Step 1: Write the failing tests** in `src/mcp.rs` under `#[cfg(test)] mod tests` with `#[tokio::test]`:
  - `stdio_tools_keep_host_access`: `LogcutServer::new().slice_container(...)` with a bogus container name returns an error that is **not** `HOST_ONLY_TOOL_ERROR` (currently it will fail only on the missing `docker` command).
  - `hosted_container_tool_requires_local_install`, `hosted_service_tool_requires_local_install`, `hosted_last_crash_tool_requires_local_install`: `LogcutServer::for_hosted()` handlers return `Err(HOST_ONLY_TOOL_ERROR)` before any external command or file read. Use `SliceContainerRequest`, `SliceServiceRequest`, `LastCrashRequest` from `crate::core::models` with minimal fields; check `Default` in `src/core/models.rs` and use `..Default::default()`.
  - Assert the message contains `requires a local logcut install`.

```rust
let err = LogcutServer::for_hosted()
    .slice_container(Parameters(SliceContainerRequest { container: "anything".into(), ..Default::default() }))
    .await
    .expect_err("hosted container tool must refuse");
assert!(err.contains(HOST_ONLY_TOOL_ERROR), "{err}");
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test --locked host_tool -- --nocapture`
Expected: compile FAIL (`for_hosted`, `HOST_ONLY_TOOL_ERROR` undefined).

- [ ] **Step 3: Implement**

In `src/mcp.rs`: add field `host_tools: bool` to `LogcutServer`; add `with_host_tools(bool)`, `for_hosted()`, and keep `new()` as `with_host_tools(true)`; define `pub const HOST_ONLY_TOOL_ERROR: &str = "requires a local logcut install; this tool needs host access and is unavailable in the hosted server";`. At the top of `slice_container`, `slice_service`, and `get_last_crash`, return `Err(HOST_ONLY_TOOL_ERROR.to_string())` when `!self.host_tools`. Do not change any `#[tool]` name, description, or parameter struct.

- [ ] **Step 4: Run to verify pass**

Run: `cargo test --locked` then `cargo check --no-default-features --features mcp`
Expected: PASS; MCP-only build still compiles.

- [ ] **Step 5: Commit**

```bash
git add src/mcp.rs
git commit -m "Add host-only guard to logcut MCP tools"
```

---

### Task 2: Streamable HTTP transport and CLI

**Files:**
- Modify: `Cargo.toml`, `src/lib.rs`, `src/main.rs`, `.github/workflows/ci.yml`
- Create: `src/http.rs`, `tests/http_tests.rs`

**Interfaces:**
- Consumes: `LogcutServer::for_hosted()` and `HOST_ONLY_TOOL_ERROR` from Task 1.
- Produces: `logcut::http::router() -> axum::Router`, `logcut::http::serve_http(host: &str, port: u16) -> anyhow::Result<()>`, CLI `logcut serve-http --host <HOST> --port <PORT>` (env `LOGCUT_HTTP_HOST`, `LOGCUT_HTTP_PORT`; defaults `0.0.0.0`, `8080`).

- [ ] **Step 1: Add dependencies and wire the feature (scaffolding)**

In `Cargo.toml`: add `http = ["mcp", "dep:axum", "rmcp/transport-streamable-http-server", "tokio/net", "tokio/signal"]` to `[features]`; add `axum = { version = "0.8", optional = true }` to `[dependencies]`; add `tower = { version = "0.5", features = ["util"] }` to `[dev-dependencies]`. In `src/lib.rs`, add `#[cfg(feature = "http")] pub mod http;`.

- [ ] **Step 2: Write failing HTTP tests** in `tests/http_tests.rs` (file starts `#![cfg(feature = "http")]`). Build requests through `tower::ServiceExt::oneshot` against `logcut::http::router()`, POST to `/mcp`, headers `content-type: application/json`, `accept: application/json, text/event-stream`. Parse JSON from the body (strip SSE `data: ` lines if present). Protocol version `2025-06-18`; client info `logcut-http-test/0.1.0`.

  - `http_initialize_then_tools_list_with_session`: initialize returns 200 and a JSON-RPC result with `serverInfo`; capture the `mcp-session-id` response header; send `tools/list` with that header and assert the result contains exactly the six names `slice_log`, `slice_test`, `slice_build`, `slice_container`, `slice_service`, `get_last_crash`.
  - `http_accepts_gateway_host_header`: repeat initialize with `host: mcprush.com` and assert 200 (rmcp's default loopback allowlist must be disabled).
  - `http_hosted_tools_return_host_only_errors`: with the session header, call `slice_container` and `get_last_crash`; assert the response is an error whose text contains `requires a local logcut install`.

- [ ] **Step 3: Run to verify failure**

Run: `cargo test --locked --features http --test http_tests`
Expected: compile FAIL (`logcut::http` missing).

- [ ] **Step 4: Implement `src/http.rs`**

`pub fn router() -> axum::Router`: build `StreamableHttpService::new(|| Ok(LogcutServer::for_hosted()), LocalSessionManager::default().into(), StreamableHttpServerConfig::default().disable_allowed_hosts().with_json_response(true))`; return `axum::Router::new().route_service("/mcp", service)`. Add a code comment explaining why allowed hosts are disabled (gateway-only, no public address).

`pub async fn serve_http(host: &str, port: u16) -> anyhow::Result<()>`: bind `tokio::net::TcpListener::bind((host, port)).await?`, then `axum::serve(listener, router()).with_graceful_shutdown(async { tokio::signal::ctrl_c().await... }).await?`. Log the bound address to stderr, never stdout.

In `src/main.rs`: add `#[cfg(feature = "http")] ServeHttp(ServeHttpArgs)` variant with `host`/`port` fields using clap `env`; dispatch to `logcut::http::serve_http(&args.host, args.port).await` under `#[cfg(feature = "http")]`; keep the `Commands::Mcp` branch untouched.

In `.github/workflows/ci.yml`: add `cargo test --locked --all-features` to the `check` job after the existing default-feature test run.

- [ ] **Step 5: Run to verify pass**

Run: `cargo test --locked --features http --test http_tests`
Expected: PASS for all three tests. Then `cargo test --locked --all-features` PASS.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml Cargo.lock src/http.rs src/lib.rs src/main.rs tests/http_tests.rs .github/workflows/ci.yml
git commit -m "Add streamable HTTP server for hosted MCPRush deployments"
```

---

### Task 3: Container image

**Files:**
- Create: `Dockerfile`, `.dockerignore`

**Interfaces:**
- Consumes: `logcut serve-http` from Task 2; binds `0.0.0.0:8080`, path `/mcp`.

- [ ] **Step 1: Write the Dockerfile**

Multi-stage, build from repo root with default features plus `http`:

```dockerfile
FROM rust:1-alpine AS builder
WORKDIR /app
COPY . .
RUN cargo build --locked --release --features http

FROM alpine:3.21
COPY --from=builder /app/target/release/logcut /usr/local/bin/logcut
USER nobody
EXPOSE 8080
CMD ["logcut", "serve-http"]
```

`rust:1-alpine` targets musl by default, so the copied binary is statically linked. No `MCPRUSH_TOKEN` handling — the gateway calls the hosted container without a token.

- [ ] **Step 2: Write `.dockerignore`**

Exclude `.git`, `target`, `.playwright-mcp`, `.treecut`, `docs/superpowers`, `.claude`, `.cursor`, `.opencode`.

- [ ] **Step 3: Verify the build command the image uses**

Run: `cargo build --locked --release --features http`
Expected: PASS, binary at `target/release/logcut`. Then `./target/release/logcut serve-http --help` shows `--host`/`--port` with defaults `0.0.0.0`/`8080`.
Note: `docker build` cannot run here (no Docker daemon; see `DOCKER_DAEMON_ISSUE.md`). The user must run `docker build -t logcut-mcp .` on a machine with Docker before the Studio build; MCPRush will build it from the repo itself.

- [ ] **Step 4: Commit**

```bash
git add Dockerfile .dockerignore
git commit -m "Add Alpine container image for hosted logcut MCP server"
```

---

### Task 4: Docs, changelog, and full verification

**Files:**
- Modify: `README.md`, `docs/usage.md`, `docs/mcp.md`, `CHANGELOG.md`

**Interfaces:**
- Consumes: `logcut serve-http`, hosted tool caveat from Tasks 1–3.

- [ ] **Step 1: Document hosted mode**

In `README.md` MCP/setup section: add `logcut serve-http` (defaults `0.0.0.0:8080`, path `/mcp`) as the MCPRush managed-hosting entry point; note that the hosted listing declares all six tools but `slice_container`, `slice_service`, and `get_last_crash` return a host-only error there. In `docs/usage.md` and `docs/mcp.md`: add the same command, flags/env, and caveat. In `CHANGELOG.md` add an `## [Unreleased]` subsection `### Added` with the HTTP transport, Dockerfile, and hosted tool errors.

- [ ] **Step 2: Run the full verification suite**

Run in order:
`cargo fmt --all -- --check`
`cargo clippy --all-targets --all-features -- -D warnings`
`cargo test --locked`
`cargo test --locked --all-features`
`cargo check --locked --no-default-features --features mcp`
`git diff --check`
Expected: all PASS. (Review Focus item 5 is covered by the MCP-only check.)

- [ ] **Step 3: Commit**

```bash
git add README.md docs/usage.md docs/mcp.md CHANGELOG.md
git commit -m "Document hosted HTTP mode and host-only tool caveat"
```
