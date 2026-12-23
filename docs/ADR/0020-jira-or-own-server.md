---
id: ADR-0020
title: "Connected to Jira, or on your own server"
status: accepted
date: 2026-12-23
supersedes: ADR-0001
tags: [adr, architecture, jira]
---

# ADR-0020: Connected to Jira, or on your own server

**Decision: Lazyagile runs either as a client for Jira or on its own self-hosted server. The app has its own small data model, with one connector for each.**

## Why
- Teams on Jira can use it without moving, and colleagues can keep the web interface.
- Anyone can still leave Jira and host everything themselves.

## Rejected
| Option | Why not |
|---|---|
| Jira's data structure and API as our own | Custom fields, workflows and permission schemes our server would carry forever |
| Own server only | Shuts out teams on Jira |

## Consequences
- With Jira, teams, roles and sign-in come from Jira, and decisions about our server don't apply.
- The board shows as many columns as Jira has and scrolls sideways. Our server keeps four.
- Without a server, the app checks Jira for changes instead of getting live updates.
