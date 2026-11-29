# README Polish Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rewrite `logcut`'s README in `treecut`'s presentation style using only verified v0.3.0 capabilities.

**Architecture:** One `README.md` rewrite in three contiguous passes: hero/why/install/MCP, then CLI/reports/treecut, then architecture/flags/docs/legal. Each pass ends with a claim-and-render check and a commit; the last pass audits links, fences, forbidden references, and diff scope.

**Tech Stack:** GitHub-flavored Markdown, shields.io badges, existing Rust CLI/MCP contracts.

**Spec:** `docs/superpowers/specs/2026-11-29-readme-polish-design.md`

## Global Constraints

- Modify only `README.md` (plus this plan and the approved design doc). No source, workflow, `Cargo.toml`, `server.json`, `CHANGELOG.md`, or `docs/` changes.
- Do not reference `assets/demo.gif`, `installer.sh`, `installer.ps1`, or `PRIVACY.md`; none exist.
- Every command, flag, and default must match `docs/usage.md`, `docs/mcp.md`, and `src/main.rs`.
- Use the actual `logcut init` config shapes: OpenCode `mcp.servers.logcut`; Claude/Cursor `mcpServers` with `"type": "stdio"`.
- Keep the MCP Registry marker (`mcp-name: io.github.bigwalkdoe/logcut`) and the MCPRush card badge.
- Keep the docs index, "Working with treecut", feature-flag table, development commands, and dual-license section.
- `--stats` goes to stderr; reports go to stdout. Never imply otherwise.
- Target 300-350 lines.
- No new dependencies, scripts, or assets.

## Review Focus

1. **Install paths.** A reader on macOS/Linux/Windows must not follow a curl, PowerShell, or Homebrew command that the v0.3.0 release cannot satisfy. Only Cargo, `brew install bigwalkdoe/tap/logcut`, the four release archives, and source builds are real.
2. **MCP configs.** A reader copies a config that `logcut init` does not generate. Snippets must match `src/main.rs:212-242` exactly in shape.
3. **Defaults.** A reader trusts a flag/default that differs from the shipped binary. Pin `tail-lines=5000`, `context-lines=3`, `max-chars=12000`, `max-errors=10`, `ring-lines=500`, `lines=1000`, `tail-lines=2000`, and `ask` defaults.
4. **Links and badges.** A relative link or badge target 404s. Check every relative target and every badge URL.
5. **Pipe safety.** A terminal user pipes a report and gets diagnostics on stdout. Every `--stats` mention and example must keep stdout clean.

---

### Task 1: Hero, Why, Quickstart, MCP Setup

**Files:**
- Modify: `README.md:1-139` (replace the current header through the MCP setup section)

**Interfaces:**
- Consumes: verified facts from `Cargo.toml` (v0.3.0), `docs/usage.md`, `docs/mcp.md`, `src/main.rs:211-245`, and the v0.3.0 release assets.
- Produces: headings `## Why logcut?`, `## Quickstart`, `## MCP Server Setup`; anchors `#why-logcut`, `#quickstart`, `#mcp-server-setup`; the hero badge block that Task 3 links to from `#license`.

- [ ] **Step 0: Commit the approved design and this plan**

```bash
git add docs/superpowers/specs/2026-11-29-readme-polish-design.md docs/superpowers/plans/2026-11-29-readme-polish.md
git commit -m "docs: plan README polish"
```

- [ ] **Step 1: Replace the top of the README with the centered hero**

Use this exact structure and badge set (adjust alt text only if needed):

```markdown
<div align="center">

# `logcut`

**Local-First Stacktrace, Runtime Log, Test & Compiler-Error Slicing for AI Coding Agents**

[![Crates.io](https://img.shields.io/crates/v/logcut.svg)](https://crates.io/crates/logcut)
[![docs.rs](https://docs.rs/logcut/badge.svg)](https://docs.rs/logcut)
[![CI](https://github.com/bigwalkdoe/logcut/actions/workflows/ci.yml/badge.svg)](https://github.com/bigwalkdoe/logcut/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Built With Rust](https://img.shields.io/badge/built_with-Rust-CE422B.svg)](https://rust-lang.org)
[![MCP Compatible](https://img.shields.io/badge/MCP-compatible-8A2BE2.svg)](https://modelcontextprotocol.io)
[![MCP Registry](https://img.shields.io/badge/MCP_Registry-listed-4B5563.svg)](https://registry.modelcontextprotocol.io)
[![Homebrew](https://img.shields.io/badge/Homebrew-bigwalkdoe%2Ftap-FBB040.svg)](https://github.com/bigwalkdoe/homebrew-tap)

<a href="https://mcprush.com/to/logcut-mcp?ref=badge"><img width="380" height="200" src="https://mcprush.com/badge/logcut-mcp/card.svg" alt="logcut MCP server" /></a>

Stop pasting 10,000-line logs and compiler walls into your LLM.<br/>
`logcut` keeps the crashing frames, root causes, failing assertions, and exact source lines—and drops the rest.

[Why logcut?](#why-logcut) • [Quickstart](#quickstart) • [MCP Setup](#mcp-server-setup) • [CLI Usage](#cli-usage) • [Architecture](#architecture)

MCP Registry: `mcp-name: io.github.bigwalkdoe/logcut`

</div>
```

- [ ] **Step 2: Add the hero terminal sample**

Insert a compact fenced `text` block after the hero and before `## Why logcut?`. Use the existing stacktrace sample, prefixed with a size line and the slice command:

```text
$ wc -l app.log
10482 app.log

$ logcut slice app.log --stats
== Error bursts ==
[x3 | first: 02:14:02 | last: 02:14:58] ERROR Connection refused to <UUID>

== Stacktrace ==
thread 'main' panicked at src/handler.rs:42:9:
... [3 framework/runtime frames hidden] ...
at logcut::handler::process (src/handler.rs:42:9)

== Source context ==
--- src/handler.rs (39:45) ---
  39 | // line 39
> 42 | let conn = connect();
```

Follow it with one sentence: `--stats` writes JSON size/token savings to stderr, so the report on stdout stays pipe-safe.

- [ ] **Step 3: Write `## Why logcut?` with ten bold feature bullets**

Each bullet starts with a bold capability and names the command or tool. Use these leads:

1. **Stacktrace Slicing (`slice_log` / `logcut slice`)** — redacts, deduplicates error bursts, collapses vendor frames, inlines `path:line` source.
2. **Compiler Cascade Collapsing (`slice_build` / `logcut build`)** — `rustc`/`cargo`, `tsc`, `go build`, `gcc`/`clang`; repeated cascades become root causes with counts.
3. **Test-Failure Slicing (`slice_test` / `logcut test`)** — cargo, pytest, jest/vitest, go test; passing lines stripped, assertion diffs and source kept.
4. **Structured NDJSON (`--min-level`, `--where`)** — auto-detected; drops static `pid`/`hostname`/`v`; up to five correlated `INFO`/`WARN` breadcrumbs per error.
5. **Redaction by Default** — Bearer, `sk-`/`rk-`, GitHub, AWS, credential-bearing DB URLs, and key/value secrets.
6. **Crash Capture (`logcut watch` / `get_last_crash`)** — streams a command, keeps a 500-line ring buffer, atomically writes `.logcut/last-crash.md`.
7. **Docker & systemd Sources (`slice_container` / `slice_service`)** — same engine over `docker logs` and `journalctl`.
8. **Hosted Streamable HTTP (`serve-http`)** — same six tools at `/mcp` behind the `http` feature.
9. **One Core, Two Interfaces** — MCP stdio and CLI share the same Rust core and `schemars` contracts.
10. **Built to Pair with treecut** — treecut maps the codebase; logcut explains what broke at runtime.

- [ ] **Step 4: Write `## Quickstart`**

Include these install paths, in this order:

```bash
cargo install logcut
```

```bash
brew install bigwalkdoe/tap/logcut
```

Then a sentence linking the [v0.3.0 release](https://github.com/bigwalkdoe/logcut/releases/tag/v0.3.0) and naming the four archives: Linux x86_64, macOS x86_64, macOS aarch64, Windows x86_64; each has a `.sha256` checksum.

Then source install:

```bash
git clone https://github.com/bigwalkdoe/logcut.git
cd logcut
cargo install --path .
```

Then the MCP-only build:

```bash
cargo install --path . --no-default-features --features mcp
```

Add the agentcut line: for a one-command install of both `logcut` and `treecut` with shared agent setup, see [agentcut](https://github.com/bigwalkdoe/agentcut).

- [ ] **Step 5: Write `## MCP Server Setup`**

Start with `logcut mcp` over stdio, zero daemons, no API keys. Then the init block:

```bash
logcut init --all          # or --opencode / --claude / --cursor
```

Include the host table:

| Host | Server config | Slash command |
| --- | --- | --- |
| OpenCode | `opencode.json` | `.opencode/commands/debug-log.md` |
| Claude Code | `.mcp.json` | `.claude/commands/debug-log.md` |
| Cursor | `.cursor/mcp.json` | `.cursor/rules/debug-log.mdc` |

Then the exact OpenCode snippet:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "logcut": {
        "type": "local",
        "command": ["logcut", "mcp"]
      }
    }
  }
}
```

Then the exact Claude Code / Cursor snippet (both use the same generated server object):

```json
{
  "mcpServers": {
    "logcut": {
      "type": "stdio",
      "command": "logcut",
      "args": ["mcp"],
      "description": "Run logcut mcp over stdio"
    }
  }
}
```

Add: existing files are kept untouched, so rerunning `init` is safe.

Then the six-tool table:

| Tool | Purpose | Key arguments |
| :--- | :--- | :--- |
| `slice_log` | Redacted, deduplicated logs with frames and source | `path`, `raw_text`, `workspace_root`, `tail_lines`, `context_lines`, `include_vendor_frames`, `max_chars`, `min_level`, `where_filters` |
| `slice_test` | Failing tests with assertion diffs and source | `path`, `raw_text`, `workspace_root`, `tail_lines`, `context_lines`, `max_chars` |
| `slice_build` | Compiler root causes and collapsed cascades | `path`, `raw_text`, `workspace_root`, `tail_lines`, `max_errors`, `context_lines`, `max_chars` |
| `slice_container` | Docker logs through the same engine | `container`, `tail_lines`, `since`, `workspace_root`, `max_chars` |
| `slice_service` | systemd journal through the same engine | `unit`, `lines`, `workspace_root`, `max_chars` |
| `get_last_crash` | Report written by `logcut watch` | `workspace_root` |

Then hosted HTTP:

```bash
cargo build --release --features http
logcut serve-http --host 0.0.0.0 --port 8080   # MCP at /mcp
```

Note `LOGCUT_HTTP_HOST` / `LOGCUT_HTTP_PORT`; note all six tools are declared but `slice_container`, `slice_service`, and `get_last_crash` return a "requires a local logcut install" error in hosted mode.

- [ ] **Step 6: Verify install paths, configs, and fences**

Run:

```bash
rg -n 'cargo install logcut|brew install bigwalkdoe/tap/logcut|v0.3.0' README.md
rg -n '"mcp"|"servers"|"mcpServers"|"type": "stdio"' README.md
gh release view v0.3.0 --repo bigwalkdoe/logcut --json assets --jq '.assets[].name'
```

Expected: all three install paths present; both config shapes present; eight release assets (four archives + four `.sha256`).

Then check fences:

```bash
python3 - <<'PY'
from pathlib import Path
text = Path("README.md").read_text()
fences = [line for line in text.splitlines() if line.startswith("```")]
assert len(fences) % 2 == 0, f"unbalanced fences: {len(fences)}"
print(f"{len(fences)//2} fenced blocks, balanced")
PY
```

- [ ] **Step 7: Commit Task 1**

```bash
git add README.md
git commit -m "docs: rebuild README hero, quickstart, and MCP setup"
```

---

### Task 2: CLI Usage, Reports, Working with treecut

**Files:**
- Modify: `README.md` from `## CLI` through the end of the current `## Working with treecut` section

**Interfaces:**
- Consumes: anchors and hero from Task 1; exact report headings from `src/core/mod.rs`, `src/core/json_log.rs`, and `src/core/test_runner.rs`.
- Produces: `## CLI Usage`, `## Reports`, `## Working with treecut` headings; samples Task 3 references from the architecture invariants.

- [ ] **Step 1: Replace `## CLI` with `## CLI Usage`**

Group examples under short comments. Include exactly these commands:

```bash
# Slice a file, piped output, or inline text
logcut slice /var/log/app.log --context-lines 10 --stats
cargo test 2>&1 | logcut slice --stats

# Filter structured NDJSON by severity and fields
logcut slice app.ndjson --min-level warn --where 'status>=500' --where 'service=auth'

# Keep only failing tests with source context
cargo test 2>&1 | logcut test --stats
logcut test pytest-output.txt --workspace-root /path/to/repo

# Watch a command and save its last crash
logcut watch --workspace-root /path/to/repo -- cargo test

# Collapse compiler error walls into root causes
cargo build 2>&1 | logcut build --stats
logcut build compiler.log --workspace-root /path/to/repo --max-errors 5

# Container and systemd sources
logcut docker my-api --tail-lines 2000 --since 1h
logcut journal api.service --lines 1000

# Agentic loop (needs OPENAI_API_KEY; optional OPENAI_BASE_URL / OPENAI_MODEL)
logcut ask "why does the worker panic on startup?"
```

After the block, state: `--stats` writes JSON size/token statistics to **stderr**, so stdout stays pipe-safe; `--workspace-root` controls app-frame classification and `path:line` snippet lookup; `build` defaults to 10 root causes and 3 context lines, and tails the last 5,000 lines when reading a file.

- [ ] **Step 2: Add `## Reports` with four samples**

Use exact section headings from the renderers.

Stacktrace sample (existing):

```text
== Error bursts ==
[x3 | first: 02:14:02 | last: 02:14:58] ERROR Connection refused to <UUID>

== Stacktrace ==
thread 'main' panicked at src/handler.rs:42:9:
... [3 framework/runtime frames hidden] ...
at logcut::handler::process (src/handler.rs:42:9)

== Source context ==
--- src/handler.rs (39:45) ---
  39 | // line 39
> 42 | let conn = connect();
```

Compiler sample (existing):

```text
== Compiler errors ==
[1] E0277 src/api.rs:42:18 — the trait bound `User: Serialize` is not satisfied
    [+3 trait/note lines collapsed]
    | serde_json::to_string(user)

== Source context ==
--- src/api.rs (39:45) ---
  39 | // line 39
> 42 | serde_json::to_string(user)
```

NDJSON sample:

```text
== Structured logs ==
02:14:58 ERROR Connection refused
  fields: service=auth status=500
  breadcrumbs:
  02:14:57 INFO retrying request
```

Test sample:

```text
== Test failures ==
--- failure 1 ---
name: checkout_rejects_expired_card
location: tests/checkout.rs:88
message:
assertion `left == right` failed
  left: 402
 right: 200

== Source context ==
--- tests/checkout.rs (85:91) ---
  85 | // line 85
> 88 | assert_eq!(status, 200);

[passing lines stripped: 1204 | failures: 1]
```

Add one sentence: `slice` keeps the last 5,000 lines by default; `--max-chars` truncates rendered text only, while structured fields stay complete.

- [ ] **Step 3: Keep `## Working with treecut`**

Retain the four-step workflow and the `/debug-log` note. Wording can tighten, but the steps stay: map with treecut, reproduce and slice with logcut, use the redacted report, navigate back with treecut.

- [ ] **Step 4: Verify defaults, report headings, and pipe-safety prose**

Run:

```bash
rg -n 'tail-lines.*5000|context-lines.*3|max-chars.*12000|max-errors.*10|ring-lines.*500|lines.*1000|tail-lines.*2000' README.md
rg -n 'gpt-4o-mini|api.openai.com/v1|OPENAI_API_KEY|OPENAI_BASE_URL|OPENAI_MODEL' README.md
rg -n '== Error bursts ==|== Stacktrace ==|== Compiler errors ==|== Structured logs ==|== Test failures ==|passing lines stripped' README.md
rg -n 'stderr|stdout|pipe-safe' README.md
```

Expected: every pinned default appears; all five report headings appear; the stderr/stdout sentence is present.

- [ ] **Step 5: Commit Task 2**

```bash
git add README.md
git commit -m "docs: add grouped CLI examples and verified report samples"
```

---

### Task 3: Architecture, Flags, Docs, Development, Legal, Final Audit

**Files:**
- Modify: `README.md` from `## Feature flags` to end of file

**Interfaces:**
- Consumes: report headings from Task 2; badge `#license` anchor from Task 1.
- Produces: final README with `## Architecture`, `## Feature flags`, `## Documentation`, `## Development`, `## Contributing`, `## Privacy`, `## License`.

- [ ] **Step 1: Add `## Architecture` before `## Feature flags`**

Use this ASCII diagram (align box edges in a monospace render):

```text
                    ┌──────────────────────────┐
                    │      logcut (binary)     │
                    └────────────┬─────────────┘
                                 │
              ┌──────────────────┼──────────────────┐
              ▼                  ▼                  ▼
   ┌──────────────────┐ ┌──────────────────┐ ┌──────────────────┐
   │ MCP stdio (rmcp) │ │ CLI (clap)       │ │ HTTP (axum)      │
   │ JSON-RPC / stdio │ │ slice · test ·   │ │ /mcp             │
   │                  │ │ watch · build    │ │                  │
   └────────┬─────────┘ └────────┬─────────┘ └────────┬─────────┘
            └────────────────────┼────────────────────┘
                                 ▼
   ┌──────────────────────────────────────────────────────────┐
   │                     Pure core engine                     │
   │  redaction · dedup · stacktraces · NDJSON · tests ·      │
   │  compiler cascades · source snippets · bounded reads     │
   └──────────────────────────────────────────────────────────┘
```

Then five invariant bullets:

- stdout is reserved for reports and JSON-RPC; diagnostics, tracing, and `--stats` go to stderr.
- Redaction runs before rendering and again over final text; structured `snippets` remain raw source.
- File input is tailed backwards in 8 KiB chunks; `max_chars` truncates rendered text only.
- MCP schemas are generated from the same Rust structs (`schemars`), so contracts cannot drift.
- Hosted mode is stateless and refuses host-dependent tools.

- [ ] **Step 2: Replace `## Feature flags` and keep the docs/dev/legal tail**

Feature table:

| Feature | Default | Provides |
| --- | --- | --- |
| `cli` | yes | `logcut ask` agent loop (`reqwest`) |
| `mcp` | yes | `logcut mcp` stdio server (`rmcp`) |
| `http` | no | `logcut serve-http` (`axum`; implies `mcp`) |

Add: `slice`, `test`, `watch`, `build`, `docker`, `journal`, and `init` are available in every build. Include the MCP-only build command.

Keep the `## Documentation` index linking `docs/README.md`, `docs/usage.md`, `docs/mcp.md`, `docs/architecture.md`, `docs/troubleshooting.md`.

Keep `## Development` with:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo check --no-default-features --features mcp
cargo publish --dry-run
```

Add `## Contributing` linking `CONTRIBUTING.md` and `CHANGELOG.md`.

Add `## Privacy`: local-first, no telemetry, no network calls in `slice`/`test`/`watch`/`build`/`docker`/`journal`; `ask` is the exception and sends sliced context to the configured OpenAI-compatible endpoint; redaction is on by default but `snippets` are raw.

Keep `## License`: MIT or Apache-2.0, at your option, with `LICENSE-MIT` and `LICENSE-APACHE` links.

- [ ] **Step 3: Run the final render and link audit**

```bash
python3 - <<'PY'
import re
from pathlib import Path

text = Path("README.md").read_text()
fences = [line for line in text.splitlines() if line.startswith("```")]
assert len(fences) % 2 == 0, f"unbalanced fences: {len(fences)}"

links = re.findall(r"\]\(([^)#]+)(?:#[^)]+)?\)", text)
missing = [
    link for link in links
    if not link.startswith(("http://", "https://", "mailto:"))
    and not Path(link).exists()
]
assert not missing, f"missing relative targets: {missing}"
print(f"{len(fences)//2} fenced blocks, {len(links)} links, no missing relative targets")
PY
```

Expected: balanced fences and no missing relative targets.

- [ ] **Step 4: Verify no unsupported claims or assets**

```bash
if rg -n 'demo\.gif|installer\.sh|installer\.ps1|PRIVACY\.md' README.md; then
  echo "unsupported reference found" >&2
  exit 1
fi
echo "no unsupported assets or installers"
```

Also check the diff is limited to the README and docs:

```bash
git status --short
git diff --stat main...HEAD
```

Expected: `README.md`, the design doc, and this plan only.

- [ ] **Step 5: Check length and Markdown table shape**

```bash
wc -l README.md
python3 - <<'PY'
from pathlib import Path
lines = Path("README.md").read_text().splitlines()
blocks, current = [], []
for line in lines:
    if line.startswith("|"):
        current.append(line)
    elif current:
        blocks.append(current)
        current = []
if current:
    blocks.append(current)
for block in blocks:
    widths = {line.count("|") for line in block}
    assert len(widths) == 1, f"ragged table: {block[:2]}"
print(f"{len(blocks)} tables, all rows aligned")
PY
```

Expected: 300-350 lines and all table rows aligned.

- [ ] **Step 6: Confirm no Rust changes and commit Task 3**

```bash
cargo fmt --all -- --check
git add README.md
git commit -m "docs: add architecture, feature flags, and final README polish"
```

Expected: formatting check passes unchanged; commit contains only `README.md`.
