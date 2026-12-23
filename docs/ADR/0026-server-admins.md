---
id: ADR-0026
title: "Server admins look after the whole server"
status: accepted
date: 2026-12-23
amends: ADR-0010
tags: [adr, permissions]
---

# ADR-0026: Server admins look after the whole server

**Decision: On our own server, some people are also server admin. They manage teams, people and sign-in for everyone. Admin, Member and Reader stay the roles within a team.**

## Why
- Someone must be able to add teams and remove people without being in every team.

## Consequences
- The first person to set up a server is its first server admin.
- Server admins make others server admin. Nobody can remove themselves.
