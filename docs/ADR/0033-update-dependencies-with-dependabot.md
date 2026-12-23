---
id: ADR-0033
title: "Update dependencies with Dependabot"
status: accepted
date: 2026-12-24
tags: [adr, tools]
---

# ADR-0033: Update dependencies with Dependabot

**Decision: Dependabot opens the pull requests that update our dependencies.**

## Why
- It is part of GitHub, so no other company gets access.
- Security fixes come right away.

## Rejected
| Option | Why not |
|---|---|
| Renovate | Groups updates better and also works on GitLab and Forgejo, but it is another app that can change our code |
| By hand, each month | Security fixes wait until someone looks |

## Consequences
- Other new versions wait 7 days, because bad ones are often found early.
- Its pull requests carry its own name.
- If the repository leaves GitHub, we need another tool.
