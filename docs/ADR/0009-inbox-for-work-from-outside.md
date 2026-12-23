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
- The Inbox only holds outside requests that need an answer.
- Denied work goes back to its sender instead of disappearing.

## Rejected
| Option | Why not |
|---|---|
| Own team's issues in the Inbox too | Mixes the team's work with requests |

## Consequences
- The sender can only undo until the other team answers.
