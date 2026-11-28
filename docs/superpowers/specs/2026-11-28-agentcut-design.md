# agentcut design

**Date:** 2026-11-28
**Status:** proposed — awaiting approval

## Intent and why

`treecut` has live inbound traction (mcprush listing: Grade A, 84 downloads at v0.4.4; Agensi.io outreach praising local-first context slicing) and `logcut` v0.3.0 just shipped. The drop-off risk for those clicks is **setup friction**, not missing benchmarks. Ship a new umbrella repo, **`agentcut`**, that installs both binaries in one command and runs a single `cut-setup` command that configures OpenCode, Claude Code, and Cursor with correct, merged MCP server entries and a slash command chaining the two tools.

## Goals

- A developer arriving from a directory listing gets a working agent with both slicers in **two commands**: install, then `cut-setup`.
- Config writes preserve unrelated keys, are idempotent, and use the **OpenCode v2** schema.
- One chained slash command per host describes the workflow: logcut crash report → treecut symbol slice → minimal fix.
- The existing Homebrew tap gains a `logcut` formula; an `agentcut` formula depends on both tool formulas and ships `cut-setup`.
- READMEs cross-link the tools to the umbrella install path; no changes to slicing behavior.

## Non-goals

- No new Rust binary; no changes to either tool's core engine.
- No fix to treecut's v1 OpenCode config in this project — `cut-setup` writes the correct config itself, and the init fix is a separate follow-up.
- No registry submissions, directory listings, blog posts, or benchmark numbers (Track 4 and the Track 1 spike are designed separately).
- No `cut-proxy` / MCP gateway (Track 3 is deferred).
- The implementer does not push, tag, release, publish, or merge. Publishing steps are handed to the human partner as exact commands.

## Anti-goals

- A setup command that overwrites a user's MCP config or silently drops one of the two server entries. That is worse than the friction we are removing.
- A "third binary" that needs a daemon, account, or network call at runtime.

## Constraints and findings

- OpenCode v2 reads local MCP servers from `mcp.servers.<name>` (verified against current OpenCode docs). `treecut init` writes the v1 shape `mcp.treecut`; `logcut init` writes the v2 shape but skips any file that already exists. Running both today can leave one server unregistered — `cut-setup` must own the merge rather than chaining the inits.
- Existing infrastructure: `bigwalkdoe/homebrew-tap` has `Formula/treecut.rb` v0.4.4. treecut release archives are `.tar.xz`; logcut v0.3.0 release archives are `.tar.gz` with `.sha256` sidecars. The formulas must use each project's real asset names.
- `treecut` v0.4.4 and `logcut` v0.3.0 release artifacts are published on GitHub, so installers can download pinned binaries instead of compiling.
- Scripts must work on macOS/Linux (bash) and Windows (PowerShell). JSON merging uses Python 3 on Unix (clear error if absent) and built-in `ConvertFrom-Json`/`ConvertTo-Json` on Windows.
- No secrets in scripts; no network calls except pinned release downloads with checksum verification.

## Approaches considered

- **A. Umbrella repo + scripted `cut-setup` (chosen).** New repo with installers and setup scripts; tap gains formulas. Zero new Rust code, fastest path from directory click to configured agent. Tradeoff: shell JSON merging needs a JSON tool, and Windows needs a PowerShell twin.
- **B. Fix both tools' `init` commands instead.** Make treecut's config v2-correct and merge-aware, teach each init about the other tool. Ships inside existing binaries, but needs two releases and has no one-command install story.
- **C. Tiny Rust `cut` binary.** Cleanest cross-platform JSON handling and CLI UX, but it is the third binary the partner explicitly deferred, with its own release pipeline.

A was chosen because the bottleneck is distribution and first-run experience, not code quality; script-based setup can ship today and does not touch either tool's release cycle.

## Decided how (builder: treat these as fixed)

- **Repo / names:** `github.com/bigwalkdoe/agentcut`; the installed command stays `cut-setup`.
- **Layout:** `README.md`, `install.sh`, `install.ps1`, `cut-setup`, `cut-setup.ps1`, `tests/` (fixtures + `smoke.sh`), `docs/workflow.md`.
- **`cut-setup` interface:** `--opencode | --claude | --cursor | --all` (default `--all`), `--path <DIR>` (default `.`), `--dry-run`, `--force` (overwrite existing command files). Prints a short summary of written/kept files to stderr.
- **Merge rules:** read existing JSON object; insert `mcp.servers.treecut` and `mcp.servers.logcut` for OpenCode, `mcpServers.treecut` and `mcpServers.logcut` for Claude/Cursor; preserve all other keys and values; if an entry for either name already exists with a different command, keep it and warn; pretty-print with stable key order; write via temp file + atomic rename.
- **Chained command:** `.opencode/commands/cut-debug.md`, `.claude/commands/cut-debug.md`, `.cursor/rules/cut-debug.mdc`. Each file carries a "managed by agentcut" header and gives the agent the sequence: slice failing output with `logcut` → take surviving app frames and `path:line` → `treecut slice_symbol` those symbols → propose a minimal fix with a test. Overwrite only agentcut-managed command files, or any file when `--force` is passed; otherwise warn and keep it.
- **Installers:** `install.sh` / `install.ps1` detect OS and architecture, download pinned release archives (treecut v0.4.4, logcut v0.3.0), verify each against its `.sha256` sidecar, and install binaries plus `cut-setup` into `AGENTCUT_BIN_DIR` (default `$HOME/.local/bin` on Unix, `%LOCALAPPDATA%\agentcut\bin` on Windows). `cut-setup` comes from the local checkout when the installer is run from one; otherwise it is fetched from a pinned raw URL at the v0.1.0 tag with an embedded sha256, so the installer is testable before any release tarball exists.
- **Homebrew:** add `Formula/logcut.rb` using the v0.3.0 `.tar.gz` assets; add `Formula/agentcut.rb` that `depends_on "bigwalkdoe/tap/treecut"` and `"bigwalkdoe/tap/logcut"` and installs `cut-setup` from a pinned agentcut release tarball. Because the human partner publishes that release, the builder verifies formula syntax with `brew audit --tap` and leaves the tarball URL/checksum as documented placeholders; end-to-end `brew install` verification is a post-publish action.
- **Tests:** `tests/smoke.sh` runs `cut-setup --all` in a temp directory seeded with fixtures containing unrelated config keys and pre-existing command files; assert both server entries in all three configs, preserved keys, chained command content, and byte-identical output on a second run (idempotence). `shellcheck` where available; `brew audit --tap bigwalkdoe/tap` if Homebrew is installed.

## What's left to the builder

- Exact script logic, formula syntax, README copy, and the release asset name/checksum for the agentcut tarball (fill the documented placeholders when the human partner creates the v0.1.0 release).
- Decide whether Windows gets an automated smoke test or documented manual verification.
- **Human actions, not implementer actions:** create and push `bigwalkdoe/agentcut`, tag v0.1.0, attach the release tarball, push the two tap formulas, and complete the directory submissions in the flywheel track.
