# Early flywheel design

**Status:** proposed — awaiting approval

## Intent and why

treecut has live directory traction (mcprush listing, Agensi.io outreach) and logcut v0.3.0 is fresh. Directory clicks are arriving now; the flywheel's job is to make those clicks land on a complete, accurate set of listings and to prepare the launch post that will carry the benchmark numbers once the Track 1 spike produces them. Account-owned actions stay with the human partner.

## Goals

- A `logcut/server.json` MCP Registry manifest matching the published v0.3.0 artifact.
- A logcut outreach doc with copy/paste listing text and the same target list treecut uses, linked from treecut's existing outreach doc.
- A draft reply to Agensi.io and a triage log template, both ready for the partner to send/fill.
- The existing combined launch post gains a marked placeholder section for benchmark numbers; no numbers are invented.

## Non-goals

- No submissions, account claims, messages, PRs, tags, or publishes performed by the implementer.
- No new benchmark claims or numbers (Track 1 spike owns them).
- No installs or code changes to either tool.

## Constraints / findings

- `treecut/docs/OUTREACH.md` and `treecut/docs/launch-posts/cut-suite-launch-post.md` already exist; extend them, never overwrite.
- treecut's `server.json` (`io.github.bigwalkdoe/treecut`, cargo package, stdio transport) is the format template; its declared version is 0.4.4 while OUTREACH.md says 0.4.3, so the logcut manifest uses the real published version 0.3.0.
- logcut v0.3.0 release assets are `.tar.gz` with `.sha256` sidecars; the manifest declares the cargo package, not release archives.
- mcprush analytics and Agensi.io inbox require the partner's accounts; I cannot access either.

## Approaches

- **A. Artifact pack, partner submits (chosen).** Everything submission-ready locally, zero external side effects.
- **B. Live submissions by the agent.** Faster in theory, but community PRs and account claims are the partner's and hard to undo.
- **C. Wait for spike numbers.** Misses the current directory-traffic window.

## Decisions (builder: fixed)

- New `logcut/docs/OUTREACH.md`; add a short "logcut" section to `treecut/docs/OUTREACH.md` pointing to it and to `agentcut`.
- `logcut/server.json`: name `io.github.bigwalkdoe/logcut`, version `0.3.0`, cargo identifier `logcut`, stdio transport, repository `https://github.com/bigwalkdoe/logcut`.
- Agensi.io reply draft goes in `logcut/docs/OUTREACH.md` as fenced copy, with a note that the inbound message must be pasted in before sending.
- Launch post: add a `## Numbers (fill from cut-bench spike)` section with a table skeleton; leave all existing prose intact.
- Triage log: `logcut/docs/dogfood-triage.md` with date, symptom, tool, friction, severity columns and an empty 14-day table.

## What's left to the builder

- Exact copy text and table rows.
- Partner actions: claim mcprush analytics/release management, send the Agensi.io reply, submit Glama/Smithery/awesome-list entries, publish the post with real numbers.
