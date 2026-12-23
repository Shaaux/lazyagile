---
id: ADR-0024
title: "A Jira board is a team"
status: accepted
date: 2026-12-23
refines: ADR-0021
tags: [adr, jira, teams]
---

# ADR-0024: A Jira board is a team

**Decision: When connected to Jira, a team is a Jira board. You pick one at first start.**

## Why
- Jira keeps columns, sprints, the backlog and estimates on boards, so there is nothing to set up.

## Rejected
| Option | Why not |
|---|---|
| Atlassian teams | Only hold people: each must also be tied to a board, and it needs the company's organization ID |
