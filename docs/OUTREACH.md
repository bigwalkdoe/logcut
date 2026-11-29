# Outreach & Distribution (logcut)

Ready-to-use copy for listing logcut in MCP directories. Nothing in this file has been submitted or sent by the agent.

## Status

- Repo metadata already pushed: `server.json` (`io.github.bigwalkdoe/logcut`, v0.3.0), README mcprush badge, and the `mcp-name` marker.
- MCP Registry: manifest is in the repo; confirm whether the version 0.3.0 entry has been submitted at https://registry.modelcontextprotocol.io.
- mcprush: listing badge is present; claim analytics and release management from the publisher account.

## Copy/paste listing

```text
logcut — local-first stacktrace, runtime log & compiler error slicing for AI coding agents. Redacts secrets, collapses error bursts and vendor frames, correlates NDJSON breadcrumbs, strips passing test lines, and resolves path:line source context. Dual MCP stdio server + CLI.

Repo: https://github.com/bigwalkdoe/logcut
Crates: https://crates.io/crates/logcut
Docs: https://docs.rs/logcut
Install: cargo install logcut

MCP config:
{
  "mcpServers": {
    "logcut": {
      "command": "logcut",
      "args": ["mcp"]
    }
  }
}
```

## Targets (manual/web)

- **MCP Registry:** https://registry.modelcontextprotocol.io — prove ownership with `server.json`.
- **mcprush:** https://mcprush.com — claim analytics/release management for the existing listing.
- **Glama:** https://glama.ai/mcp/servers (web submission; create listing first).
- **Smithery:** https://smithery.ai/ (web submission/publish flow).
- **punkpeye/awesome-mcp-servers:** https://github.com/punkpeye/awesome-mcp-servers — CONTRIBUTING requires a Glama listing backlink before merge.
- **wong2/awesome-mcp-servers:** https://github.com/wong2/awesome-mcp-servers
- **TensorBlock/awesome-mcp-servers:** https://github.com/TensorBlock/awesome-mcp-servers

## Agensi.io reply (draft — not sent)

Before sending, paste the inbound message here so the reply can name what they praised and answer their actual question. Nothing has been sent by the agent.

```text
Hi [name], thanks for the kind words about treecut's local-first context slicing — it means a lot coming from Agensi.io.

We've just shipped logcut v0.3.0, the runtime half of the same idea: it slices stacktraces, NDJSON logs, test output, and compiler errors into a small, redacted report with exact path:line source context. Both tools are local-first Rust binaries with MCP stdio servers, and agentcut installs and configures the pair in one step:

https://github.com/bigwalkdoe/agentcut
https://github.com/bigwalkdoe/logcut

Happy to answer questions or set up a walkthrough.
```

## Checklist

- [ ] Confirm MCP Registry submission for `io.github.bigwalkdoe/logcut@0.3.0`.
- [ ] Claim mcprush analytics/release management.
- [ ] Submit Glama and Smithery listings; add awesome-list PRs after the Glama backlink exists.
- [ ] Paste Agensi.io's inbound message into the draft above, then send it yourself.
