---
id: ADR-0022
title: "Inbox only between teams, no GitHub issues"
status: accepted
date: 2026-12-23
supersedes: [ADR-0007, ADR-0009]
amends: ADR-0004
tags: [adr, teams, github]
---

# ADR-0022: Inbox only between teams, no GitHub issues

**Decision: The Inbox holds only work from other teams, and exists only on our own server. The receiving team takes it, or denies it and sends it back with a reason. GitHub issues are not taken in.**

## Why
- Lazyagile replaces GitHub issues.
- Jira has no such hand-over between teams.

## Consequences
- The team's own work goes straight to the backlog.
- The sender can undo only until the other team has answered.
- Items link to branches and PRs, not to GitHub issues.
