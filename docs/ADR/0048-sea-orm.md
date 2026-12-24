---
id: ADR-0048
title: "Use the database through SeaORM"
status: accepted
date: 2026-12-24
tags: [adr, libraries, database]
---

# ADR-0048: Use the database through SeaORM

**Decision: The server reads and writes Postgres through SeaORM. We write our own SQL only for a specific heavy task, or where SeaORM can't express something.**

## Why
- Least code for ordinary reading and saving.
- Our own SQL can run in the same transaction, so a change and its history line still succeed or fail together.

## Rejected
| Option | Why not |
|---|---|
| SQLx alone | Checks SQL while building, but we write every query ourselves |
| Diesel | Checks queries without a database, but has its own query language to learn |
| tokio-postgres | Smallest, but we write every query, and mistakes only show when it runs |

## Consequences
- SeaORM hides the SQL, so slow queries are harder to find. We measure before writing our own.
- Nothing checks our own SQL while building. Each such query gets a test on a real Postgres.
- 177 packages, the most of the four.
- SeaORM can't listen for Postgres messages. SQLx, which it runs on, does that.
- SeaORM doesn't stop two servers from updating the database at once. The server takes a lock in Postgres first.
