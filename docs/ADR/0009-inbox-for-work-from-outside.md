---
id: ADR-0009
title: "Inbox for work from outside the team"
status: superseded
superseded: 2026-12-23
superseded_by: ADR-0022
date: 2026-12-22
tags: [adr, teams]
---

# ADR-0009: Inbox for work from outside the team

**Decision: Issues from other teams and GitHub land in the team's Inbox. The team's own go straight to the backlog. Work from another team is taken, or denied and sent back with a reason.**

## Why
- The Inbox means one thing: someone outside is waiting for an answer.
- Denied work returns to its sender instead of disappearing.

## Rejected
| Option | Why not |
|---|---|
| Own team's issues in the Inbox too | Mixes own work with requests |

## Consequences
- The sender can undo only until the other team has answered.
