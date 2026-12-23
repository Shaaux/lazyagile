---
id: ADR-0014
title: "Sign in with GitHub or single sign-on"
status: superseded
superseded: 2026-12-23
superseded_by: ADR-0021
date: 2026-12-23
tags: [adr, auth]
---

# ADR-0014: Sign in with GitHub or single sign-on

**Decision: Every user signs in with a GitHub account or the company's single sign-on. Lazyagile stores no passwords and sends no email.**

## Why
- Every user has a real account.
- No email server needed.

## Rejected
| Option | Why not |
|---|---|
| Sign-in codes by email | No real account, and needs an email server |

## Consequences
- Without single sign-on, everyone needs a GitHub account, including non-developers.
- Admins add people by GitHub username. Notifications stay in the app.
- We may add GitLab, Gitea and others later.
