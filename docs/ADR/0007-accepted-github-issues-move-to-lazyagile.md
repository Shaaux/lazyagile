---
id: ADR-0007
title: "Accepted GitHub issues move to Lazyagile"
status: superseded
superseded: 2026-12-23
superseded_by: ADR-0022
date: 2026-12-22
tags: [adr, github]
---

# ADR-0007: Accepted GitHub issues move to Lazyagile

**Decision: Accepting a GitHub issue copies it into Lazyagile and closes it on GitHub with a prewritten comment. Lazyagile owns it from then on.**

## Why
- One owner at a time, so nothing to keep in sync.

## Rejected
| Option | Why not |
|---|---|
| Two-way sync with GitHub Issues | The hardest part to build, and not needed once Lazyagile owns the issue |

## Consequences
- Admins choose which repositories feed the Inbox.
- Comments are public on GitHub before accepting, internal after.
- Later comments from the reporter show on the item.
- GitHub gets a last comment when the work is done, or a short reason if it is dropped.
