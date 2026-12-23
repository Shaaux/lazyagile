---
id: ADR-0025
title: "Support GitHub, GitLab and Forgejo"
status: accepted
date: 2026-12-23
amends: [ADR-0004, ADR-0021]
tags: [adr, git]
---

# ADR-0025: Support GitHub, GitLab and Forgejo

**Decision: Version 1.0 supports three git providers: GitHub, GitLab and Forgejo. Gitea is not promised.**

## Why
- Forgejo is light to host yourself. GitLab is often more than a team needs.
- Forgejo is owned by a nonprofit, has no paid features and is licensed under the GPL. That fits [[0018-open-source-under-agpl|0018]].

## Rejected
| Option | Why not |
|---|---|
| Gitea | Owned by a company, with a paid edition |

## Consequences
- Gitea may work through the [interface the two share](https://forgejo.org/docs/v17.0/user/api/versions/).
- Replaces "GitLab comes later" in [[0004-github-app-with-webhooks|0004]] and Gitea in [[0021-identity-and-teams-from-a-provider|0021]].
