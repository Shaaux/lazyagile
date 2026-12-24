---
id: ADR-0053
title: "Ship the server on Distroless"
status: accepted
date: 2026-12-24
tags: [adr, hosting, security]
---

# ADR-0053: Ship the server on Distroless

**Decision: The server's Docker image is built on Distroless (cc, Debian 13), in the version without admin rights.**

## Why
- It has only what a normal Linux program needs, so there is little to update.
- It includes certificates.

## Rejected
| Option | Why not |
|---|---|
| Empty (scratch) | Needs a special build, and we would update certificates ourselves |
| Alpine | Another C library, which can be slower and needs its own testing |
| Debian slim | The most parts that need security updates |

## Consequences
- There is no shell inside. Hosts use the logs, and later the health address ([[E17-9-see-that-it-is-healthy|E17-9]]).
- Folders for attachments and the key must be writable without admin rights. The Compose file has to arrange that.
