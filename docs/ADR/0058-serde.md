---
id: ADR-0058
title: "Read and write JSON with serde"
status: accepted
date: 2026-12-24
tags: [adr, libraries]
---

# ADR-0058: Read and write JSON with serde

**Decision: The app and the server use serde and serde_json for JSON and for settings files.**

## Why
- We describe an answer as a type, and serde checks that it fits.
- reqwest, axum and SeaORM already use it, so it adds almost nothing.

## Rejected
| Option | Why not |
|---|---|
| miniserde, nanoserde | Smaller, but reqwest brings serde along anyway |
| sonic-rs | Faster at large files, which we don't have, and it uses unsafe code |
| Our own code | More work, and mistakes in it could be a security problem |

## Consequences
- Compiling takes longer.
- An answer that misses a field we need counts as unreadable. Every field Jira may leave out has to be marked.
