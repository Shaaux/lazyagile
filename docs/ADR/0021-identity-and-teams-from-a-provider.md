---
id: ADR-0021
title: "Identity and teams come from a provider"
status: accepted
date: 2026-12-23
status_note: "Forgejo instead of Gitea, see ADR-0025"
supersedes: [ADR-0006, ADR-0014]
tags: [adr, auth, teams]
---

# ADR-0021: Identity and teams come from a provider

**Decision: Signing in requires Jira, a git provider (GitHub, GitLab, Gitea) or single sign-on. Teams come from Jira or the git provider. Lazyagile stores no passwords and sends no email.**

## Why
- A real account behind every user.
- Teams are set up once, where they already exist.

## Rejected
| Option | Why not |
|---|---|
| Teams made by hand | The provider already has them |

## Consequences
- On a git provider, a team owns the repositories it maintains; without teams, everyone is in one base team.
- In several teams, you pick one; it stays until `lazyagile teamselect`.
- Single sign-on may not provide teams: see [[0023-own-teams-for-single-sign-on|0023]].
