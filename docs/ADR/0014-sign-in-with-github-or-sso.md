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
- A real account behind every user.
- No email server to run.

## Rejected
| Option | Why not |
|---|---|
| Sign-in codes by email | No real account behind the user; needs an email server |

## Consequences
- Without single sign-on, everyone needs a GitHub account, also outside development.
- People are added by GitHub username; notifications stay in the app.
- GitLab, Gitea and others may come later.
