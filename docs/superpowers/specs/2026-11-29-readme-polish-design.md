# README polish design

**Date:** 2026-11-29
**Status:** approved 2026-11-29
**Branch:** `docs/readme-polish`

## Intent

Bring `logcut`'s README up to the presentation level of `treecut`'s README: a centered hero, a badge wall, a punchy pitch, a feature-led "Why" section, install paths, per-host MCP setup, grouped CLI examples, report samples, and an architecture diagram. The README should sell the product without claiming anything the v0.3.0 repository does not ship.

## Goals

- Adopt treecut's visual and structural language: centered header, badges, nav links, bold feature bullets, fenced examples, ASCII architecture.
- Lead with the problem (`grep` + full-file reads + 10,000-line logs) and the two-interface story (MCP + CLI over one core).
- Surface real capabilities that are currently buried: redaction, NDJSON breadcrumbs, test slicing, compiler cascades, `watch`, Docker/systemd, hosted HTTP, treecut pairing.
- Show the exact configs `logcut init` writes, not generic MCP snippets.
- Keep the README self-contained; keep links to `docs/` for depth.

## Non-goals

- No `assets/demo.gif`; no video or image asset is added.
- No cargo-dist shell/PowerShell installers; the README documents Cargo, Homebrew, release archives, and source only.
- No `PRIVACY.md`; a short privacy paragraph stays in the README.
- No code, CLI, MCP, or release-workflow changes.
- No rewrite of `docs/` pages, `CHANGELOG.md`, or `server.json`.

## Anti-goals

- Marketing claims that cannot be traced to source, docs, or the v0.3.0 release.
- Links to files or installers that do not exist.
- Losing the existing "Working with treecut" section, docs index, feature-flag table, or development commands.
- Replacing concrete flags/defaults with vague prose.

## Constraints

- Base every claim on `Cargo.toml`, `src/`, `docs/usage.md`, `docs/mcp.md`, and the v0.3.0 release assets.
- Homebrew is real: `brew install bigwalkdoe/tap/logcut` (formula v0.3.0 exists).
- Prebuilt archives exist for Linux x86_64, macOS x86_64/aarch64, and Windows x86_64, each with `.sha256`.
- No shell/PowerShell one-liner installers exist yet.
- OpenCode config written by `init` uses `mcp.servers.logcut`; Claude/Cursor use `mcpServers` with `type: "stdio"`.
- Target length: roughly 300-350 lines, comparable to treecut's 353.

## Approaches

**A. Full treecut-style rewrite (chosen).** Rebuild the README around treecut's section order and visual grammar, using only logcut's real capabilities. Replaces the current flat document while preserving all substantive content and docs links.

**B. Light restyle (rejected).** Add a hero, badges, and nav, then reorder existing sections. Lower churn, but the body would still read like the old README rather than treecut's.

**C. Rewrite plus missing infrastructure (rejected).** Add a recorded demo GIF, cargo-dist installers, and `PRIVACY.md`. This changes the release pipeline and asset tooling, which is outside "polish the README."

## Design

### Section map

1. **Hero** (`<div align="center">`)
   - Backticked `# logcut`.
   - Bold tagline: local-first stacktrace, runtime log, test, and compiler-error slicing.
   - Badge wall: crates.io, docs.rs, CI, license, built with Rust, MCP compatible, MCP Registry, Homebrew.
   - Existing MCPRush card badge.
   - Two-line pitch: stop pasting huge logs; get the failing frames, root causes, and source lines.
   - Nav: Why logcut? • Quickstart • MCP Setup • CLI Usage • Architecture.
   - `mcp-name: io.github.bigwalkdoe/logcut` marker.
2. **Hero sample**: a compact before/after terminal block (input size → sliced report), built from the existing report sample rather than a GIF.
3. **Why `logcut`?**: bold feature bullets, each naming the command or tool:
   - Stacktrace slicing (`slice_log` / `logcut slice`)
   - Compiler cascade collapsing (`slice_build` / `logcut build`)
   - Test-failure slicing (`slice_test` / `logcut test`)
   - NDJSON detection, `--min-level`, `--where`, breadcrumbs
   - Secret redaction by default
   - Crash capture (`logcut watch` + `get_last_crash`)
   - Docker and systemd sources
   - Hosted Streamable HTTP (`serve-http`)
   - Dual-mode binary over one pure core
   - Pairing with treecut
4. **Quickstart**
   - Cargo install.
   - Homebrew.
   - Prebuilt archives + checksums.
   - Build from source.
   - Minimal MCP-only build.
   - Link to agentcut.
5. **MCP Server Setup**
   - `logcut init --all` table of generated files.
   - Actual OpenCode JSON snippet.
   - Actual Claude Code / Cursor JSON snippet.
   - Six-tool table with inputs/results.
   - Hosted HTTP build/run and the three host-dependent tools.
6. **CLI Usage**
   - Grouped examples: slice, test, watch, build, docker/journal, ask, stats.
   - A short paragraph on `--stats` going to stderr and `--workspace-root` semantics.
7. **Reports**
   - Stacktrace report sample (existing).
   - Compiler report sample (existing).
   - A compact NDJSON entry/breadcrumb sample.
   - A test-failure sample or a one-line description plus flags.
8. **Working with treecut**: keep the four-step workflow and `/debug-log` note.
9. **Architecture**
   - ASCII diagram: binary → MCP stdio / CLI / HTTP → pure core.
   - Core responsibilities and invariants: stdout reserved for JSON-RPC, stderr diagnostics, redaction before rendering, bounded tail reads, structured fields untruncated.
10. **Feature flags** table.
11. **Documentation** index links.
12. **Development** commands.
13. **Contributing**, **Privacy**, **License**.

### Accuracy notes for the builder

- `logcut ask` defaults: `OPENAI_MODEL=gpt-4o-mini`, `OPENAI_BASE_URL=https://api.openai.com/v1`, requires `OPENAI_API_KEY`, max 8 tool rounds.
- `slice` defaults: `tail_lines=5000`, `context_lines=3`, `max_chars=12000`.
- `build` defaults: `max_errors=10`, `context_lines=3`, file tail 5000.
- `docker` defaults: `tail_lines=2000`; `journal` defaults: `lines=1000`.
- `watch` defaults: `ring_lines=500`, writes `.logcut/last-crash.md` and `.logcut/.gitignore`.
- Redaction covers Bearer, `sk-`/`rk-`, GitHub, AWS, credential-bearing DB URLs, and key/value secrets; `snippets` are raw.
- Hosted mode declares all six tools; `slice_container`, `slice_service`, and `get_last_crash` return a local-install error.

## Acceptance checks

- `cargo fmt --all -- --check` still passes (no Rust changes expected).
- Markdown renders cleanly: balanced code fences, no broken relative links, badge URLs valid.
- Every command/flag/default in the README matches `docs/usage.md` and `docs/mcp.md`.
- No reference to a demo GIF, curl installer, PowerShell installer, or `PRIVACY.md`.
- Diff is limited to `README.md` plus this design doc.

## Open items

None. The approach, asset omissions, and section scope were confirmed with the user.
