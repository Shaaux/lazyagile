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
- We control the data model for hierarchy, sprints and reporting.
- Live updates and a fast TUI.
- We can sell hosting.

## Rejected
| Option | Why not |
|---|---|
| GitHub Projects as backend | Tied to its data model and rate limits, with an API round trip per action. No live updates without a server, and nothing to sell |

## Consequences
- We build auth, permissions and the server ourselves.
