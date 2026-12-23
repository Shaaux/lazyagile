---
id: ADR-0002
title: "Online only"
status: accepted
date: 2026-12-22
status_note: "Reading still works without a connection, changing does not (as designed 2026-12-23)"
tags: [adr, architecture]
---

# ADR-0002: Online only

**Decision: No offline mode. Every change goes through the server.**

## Why
- A merge without conflicts is not always a sensible one: two people move the same card, or one deletes an epic while another adds to it.

## Rejected
| Option | Why not |
|---|---|
| CRDTs (Yjs, as in Relay) | Merge automatically, but not sensibly |

## Consequences
- No connection, no work.
