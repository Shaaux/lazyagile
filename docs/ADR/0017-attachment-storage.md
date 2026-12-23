---
id: ADR-0017
title: "Attachments on disk, S3 as an option"
status: accepted
date: 2026-12-23
refines: ADR-0011
tags: [adr, attachments]
---

# ADR-0017: Attachments on disk, S3 as an option

**Decision: Attachments are stored on the server's own disk by default. S3-compatible storage is an option.**

## Why
- Nothing extra to set up for a single server.

## Consequences
- Several servers side by side need S3-compatible storage.
