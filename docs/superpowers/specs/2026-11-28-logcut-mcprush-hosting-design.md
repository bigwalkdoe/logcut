# logcut on MCPRush managed hosting — short design

Date: 2026-11-28

## Intent / why

Publish `logcut` as a **paid** MCPRush listing under the `bigwalkdoe` publisher profile ($9/mo plus a $0 tier). A paid listing needs either a protected gateway endpoint or MCPRush managed hosting; we chose managed hosting from a repository Dockerfile. That requires a Streamable HTTP entry point and a small container image, which `logcut` does not have today (it is a stdio-only binary).

Repo metadata is already pushed: `server.json`, README badge, `mcp-name` marker.

## Goals

- Add an HTTP transport that serves the **same six tools** as `logcut mcp` at `0.0.0.0:8080/mcp` for MCPRush managed hosting.
- Keep all six tools declared. `slice_container`, `slice_service`, and `get_last_crash` return a clear "requires a local logcut install" error in hosted mode, because the container has no `docker`, `journalctl`, or persistent `.logcut` directory.
- Produce a small, fast-starting container image from a root `Dockerfile`.
- Leave stdio mode, CLI behaviour, and the five architecture invariants unchanged; keep the MCP-only build working.

## Non-goals / anti-goals

- No gateway token check in the container: MCPRush's gateway calls a hosted server without a token, and the server has no public address. Any token check would refuse every call.
- No persistent state, no new runtime services, no changes to tool schemas/contracts.
- No version bump, tag, crates.io publish, or merge as part of this work. Price and plans are Studio settings, not code.

## Constraints

- MCPRush "We host it" + own Dockerfile: Streamable HTTP only (stdio is *not* supported with your own Dockerfile), listening port >= 1024 (use 8080), MCP path `/mcp`, bind `0.0.0.0`; no token check; starter size 0.25 vCPU / 0.5 GB; fresh container per buyer with no persistent disk; first answer within ~90s including cold start.
- `rmcp` 3.12 provides `StreamableHttpService` behind feature `transport-streamable-http-server`; its default Host allowlist is loopback-only and must be relaxed for the gateway.
- Repo rule: pushes/releases/publishes need explicit maintainer approval. (Approval was given for the earlier metadata push; this design is code only.)

## Approaches

1. **Native HTTP in logcut — chosen.** Add a gated `http` feature and `logcut serve-http` using `rmcp`'s `StreamableHttpService` + `axum`; Dockerfile builds a static musl binary. Tradeoff: one extra HTTP dependency, but no extra process and the smallest cold start.
2. **stdio-to-HTTP bridge (supergateway/Node) in the image.** Rejected: MCPRush explicitly does not support stdio with your own Dockerfile; extra process, slower start, less control over Host/session handling.
3. **Studio Node.js or Python build method.** Rejected: `logcut` is Rust; those build methods only fit Node/Python projects.

## How it will be built (builder calls, unless corrected)

- New Cargo feature `http` (implies `mcp`), adding `axum`, `rmcp/transport-streamable-http-server`, and tokio `net`/`signal` features. Default features unchanged, so stdio-only builds stay lean.
- `logcut serve-http` with `--host 0.0.0.0 --port 8080` (also settable via `LOGCUT_HTTP_HOST` / `LOGCUT_HTTP_PORT`); MCP path fixed at `/mcp`.
- `StreamableHttpServerConfig::default().disable_allowed_hosts()` with a code comment: the container has no public address and the gateway is the only client. `LocalSessionManager` is sufficient because each buyer gets their own container.
- `LogcutServer` gains a `host_tools` flag: true for stdio, false for HTTP. The three host-dependent tool handlers check it and return a short, explicit error in hosted mode. Tool schemas stay identical.
- Root `Dockerfile`: `rust:1-alpine` builder targeting `x86_64-unknown-linux-musl`, minimal Alpine runtime, `CMD ["logcut", "serve-http"]`. Target image well under the 1024 MB limit for fast cold starts.
- Tests: HTTP `initialize`/`tools/list` handshake via a oneshot tower service, and assertions that the six tools are listed and the three host-only tools return the hosted error. Stdio tests stay green.
- Docs: README/usage note for `serve-http` and the hosted-tool caveat; CHANGELOG entry under Unreleased.

## Left to the human partner

- Approve this design, then I invoke the planning skill and implement.
- Studio submission (needs your sign-in): New MCP Server → Git repo `bigwalkdoe/logcut` → We host it → Repository Dockerfile, transport Streamable HTTP, port 8080, path `/mcp` → paid plan $9/mo + $0 tier → prove ownership with `server.json` → Review and submit.
