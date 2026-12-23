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
- Teams can use it without leaving Jira, and colleagues can keep using the web interface.
- Anyone can still leave Jira and host everything themselves.

## Rejected
| Option | Why not |
|---|---|
| Jira's data structure and API as our own | Our server would always need custom fields, workflows and permission schemes |
| Own server only | Teams on Jira couldn't use it |

## Consequences
- With Jira, teams, roles and sign-in come from Jira, and decisions about our server don't apply.
- The board shows all of Jira's columns and scrolls sideways. Our server keeps four.
- There are no live updates with Jira, so the app checks for changes.
