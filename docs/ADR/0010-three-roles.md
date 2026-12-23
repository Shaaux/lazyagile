---
id: ADR-0010
title: "Three roles: Admin, Member, Reader"
status: accepted
date: 2026-12-22
status_note: "No access per project, a separate team does that job. Server admins: see ADR-0026"
tags: [adr, permissions]
---

# ADR-0010: Three roles: Admin, Member, Reader

**Decision: Everyone is Admin, Member or Reader. Only admins change settings. GitHub maintainers start as admins.**

## Why
- Simple, and works from the first GitHub connection.

## Consequences
- Per-project access is still open.
