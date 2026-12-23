---
id: ADR-0027
title: "The server gets its own HTTPS certificate"
status: accepted
date: 2026-12-23
amends: ADR-0013
tags: [adr, hosting, security]
---

# ADR-0027: The server gets its own HTTPS certificate

**Decision: Our own server gets its HTTPS certificate and renews it by itself. A host can provide their own instead.**

## Why
- Everything is encrypted without extra work for the host.

## Rejected
| Option | Why not |
|---|---|
| Every host arranges a certificate | Slow to set up, and easy to forget to renew |

## Consequences
- The server must be reachable under its own domain name, or use a provided certificate.
- How it is done is chosen later. A new dependency is approved separately.
