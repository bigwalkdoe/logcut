---
name: logcut
description: Slice huge logs, stacktraces, compiler walls and failing test output down to the root cause before they reach the model - via the logcut CLI or its MCP tools (slice_log, slice_build, slice_test, slice_container, slice_service, get_last_crash). Use whenever you would otherwise paste a long log or build error into context, or need the last crash of a command.
---

# logcut

Local-first stacktrace, runtime log, test and compiler-error slicing for AI coding agents. Two ways in:

- **CLI** (any shell): `logcut <slice|build|test|watch|docker|journal>`
- **MCP** (`stdio` server): `logcut mcp` exposes six tools

## When to use it

- A log, stacktrace, compiler wall or test output is too long to paste into context.
- You need the root cause of a failing command, not the 10,000-line wall.
- You are debugging a container (`docker`) or a systemd service (`journal`).
- Pair with `treecut`: treecut maps the codebase, logcut explains what broke at runtime.

Don't use it for reading source files - use treecut or the file tools for that.

## Quick start

```bash
cargo install logcut                      # or: brew install bigwalkdoe/tap/logcut
logcut init --all                         # wires MCP config + /debug-log command for OpenCode, Claude Code, Cursor (existing config files are kept, not merged)
cargo test 2>&1 | logcut test --stats      # first slice
```

- `OPENAI_API_KEY` - only for `logcut ask`; `OPENAI_MODEL` defaults to `gpt-4o-mini`, `OPENAI_BASE_URL` to `https://api.openai.com/v1`.
- `--workspace-root /path/to/repo` - controls which frames count as application code and where `path:line` snippets are read from. Pass it whenever the log comes from a repo.

## The optimal loop

1. **Reproduce and pipe** - `cargo test 2>&1 | logcut test`, `cargo build 2>&1 | logcut build`, or `logcut slice app.log`.
2. **Give it the workspace** - add `--workspace-root <repo>` so app frames are recognized and source snippets resolve.
3. **Read the report** - deduplicated error bursts first, then surviving frames, then inlined source around the root cause.
4. **Navigate the fix** - use the `path:line` frames with treecut or the file tools to find related code.
5. **Capture the stubborn ones** - `logcut watch --workspace-root <repo> -- <cmd>` keeps a ring buffer and writes `.logcut/last-crash.md`; read it back with `get_last_crash`.

## Rules of thumb

- Prefer slicing over pasting raw logs: defaults already tail 5,000 lines, keep 3 context lines and cap rendered text at 12,000 chars.
- `--stats` goes to **stderr** on purpose; stdout stays a clean report for `grep`, `head` or an MCP client.
- Redaction is on by default (tokens, keys, DB URLs, passwords); structured `snippets` are raw source lines, so treat them as sensitive.
- `--max-chars` truncates rendered text only; structured arrays stay complete.
- `--where` values are case-sensitive (`level=error` does not match `ERROR`).
- stdout carries reports and JSON-RPC only - never wrap `logcut mcp` in something that prints banners.

## Command map

| Goal | CLI | MCP tool |
|---|---|---|
| Slice a log file or pipe | `logcut slice [path] [--min-level warn] [--where 'status>=500']` | `slice_log` |
| Collapse compiler cascades | `logcut build [--max-errors 10]` | `slice_build` |
| Keep failing tests only | `logcut test` | `slice_test` |
| Docker logs | `logcut docker <container> --since 1h --tail-lines 2000` | `slice_container` |
| systemd journal | `logcut journal <unit> --lines 1000` | `slice_service` |
| Last crash of a command | `logcut watch -- <cmd>` | `get_last_crash` |
| Wire agents | `logcut init --all` | - |
| Agentic Q&A | `logcut ask "why does the worker panic?"` (needs `OPENAI_API_KEY`) | - |

## Troubleshooting

- **No source snippets** - `--workspace-root` is wrong or the path is not under it; snippets are silently skipped when the file is missing.
- **Empty report** - `--tail-lines 0`, an empty file, or input with no recognized diagnostics.
- **Invalid `--min-level`** - accepted: `trace`, `debug`, `info`, `warn`, `warning`, `error`, `fatal` (case-insensitive).
- **Malformed `--where`** - needs a field, an operator (`=`, `!=`, `>`, `>=`, `<`, `<=`) and a value; quote shell metacharacters.
- **Report ends with `… [truncated]`** - raise `--max-chars`.
- **Credentials show as `<REDACTED>`** - expected; inspect the original log locally if you truly need the value.
- **`logcut docker` / `journal` fails** - verify `docker logs <c>` / `journalctl -u <unit>` works as the same user first.
- **`logcut ask` reports `OPENAI_API_KEY is required`** - export the key (and optionally model/base URL).
- **`logcut mcp` produces no JSON-RPC** - binary built without the `mcp` feature, or stdout polluted by a wrapper.

## For other agents

- **OpenCode / Claude Code / Cursor**: `logcut init --all` writes the MCP config and the `/debug-log` slash command for each; rerunning is safe. Existing config files are kept as-is (init skips files that already exist), so merge any new entry manually.
- **Generic**: configure a stdio server with command `logcut`, args `["mcp"]`.
