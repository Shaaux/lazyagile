---
id: ADR-0003
title: "Single server binary with Postgres"
status: accepted
date: 2026-12-22
tags: [adr, architecture, database]
---

# ADR-0003: Single server binary with Postgres

**Decision: The server is one binary, and Postgres is the only supported database. The hosted service runs the same binary.**

## Why
- Several servers can run side by side, for updates without downtime and automatic failover.
- Postgres can pass live updates between servers.
- We won't have to switch databases later.

## Rejected
| Option | Why not |
|---|---|
| SQLite only | Easiest to self-host, but one server per company and no failover |
| SQLite with Postgres as an option | Every query and migration must work on both |
| Distributed SQLite (rqlite, Turso) | More moving parts than needed |

## Consequences
- Self-hosters run two parts, started with one Docker Compose command.
- They handle Postgres backups and major upgrades.
