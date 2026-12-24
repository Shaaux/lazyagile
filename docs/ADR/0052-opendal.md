---
id: ADR-0052
title: "Store attachments through OpenDAL"
status: accepted
date: 2026-12-24
refines: ADR-0017
tags: [adr, libraries, attachments]
---

# ADR-0052: Store attachments through OpenDAL

**Decision: The server stores attachments through OpenDAL, on disk or in S3-compatible storage.**

## Why
- The same code works for disk and S3.
- It supports dozens of other services, if a host ever needs one.

## Rejected
| Option | Why not |
|---|---|
| object_store | Fewer packages (132 instead of 158), but only basic operations |
| aws-sdk-s3 | Every S3 feature, but we would write the disk part ourselves |
| rust-s3 | We would write the disk part ourselves, and it has fewer users |

## Consequences
- It can do far more than we need. We only build in disk and S3.
- Another service needs a new decision first.
