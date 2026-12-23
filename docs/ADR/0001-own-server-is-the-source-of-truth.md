---
id: ADR-0001
title: "Own server is the source of truth"
status: superseded
superseded: 2026-12-23
superseded_by: ADR-0020
date: 2026-12-22
tags: [adr, architecture]
---

# ADR-0001: Own server is the source of truth

**Decision: Lazyagile stores its data on its own server. The TUI is a client with live updates over a websocket. GitHub is an integration.**

## Why
- Own data model for hierarchy, sprints and reporting.
- Live updates and a fast TUI.
- Can be sold as a hosted service.

## Rejected
| Option | Why not |
|---|---|
| GitHub Projects as backend | Its data model, rate limits and an API round trip per action; no live updates without a server; nothing to host or sell |

## Consequences
- We build auth, permissions and the server ourselves.
