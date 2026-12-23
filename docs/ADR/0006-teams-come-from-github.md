---
id: ADR-0006
title: "Teams come from GitHub"
status: superseded
superseded: 2026-12-23
superseded_by: ADR-0021
date: 2026-12-22
tags: [adr, github, teams]
---

# ADR-0006: Teams come from GitHub

**Decision: Teams are GitHub teams, and a team owns the repositories it maintains. Without GitHub teams, everyone is in one base team. Admins can hide teams and add them by hand.**

## Why
- Connect GitHub, and teams and repositories are set up.
- Teams outside GitHub, such as marketing, still fit.

## Consequences
- In several teams, you pick one; it stays until `lazyagile teamselect`.
- Admins can also count write access, for companies that never give teams maintain.
