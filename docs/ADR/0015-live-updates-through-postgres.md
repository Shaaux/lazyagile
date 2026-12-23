---
id: ADR-0015
title: "Live updates between servers go through Postgres"
status: accepted
date: 2026-12-23
tags: [adr, architecture, database]
---

# ADR-0015: Live updates between servers go through Postgres

**Decision: Servers running side by side tell each other about changes through Postgres.**

## Why
- Postgres is already there ([[0003-single-binary-with-postgres|0003]]).

## Rejected
| Option | Why not |
|---|---|
| A message system such as NATS | One more thing to host |
