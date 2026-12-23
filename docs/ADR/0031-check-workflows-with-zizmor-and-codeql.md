---
id: ADR-0031
title: "Check workflows with zizmor and CodeQL"
status: accepted
date: 2026-12-24
tags: [adr, tools, security]
---

# ADR-0031: Check workflows with zizmor and CodeQL

**Decision: zizmor and CodeQL check our GitHub Actions files for security holes. CodeQL also checks the Rust code.**

## Why
- The workflows publish our releases, so a hole there reaches every user.
- In a trial, zizmor found all four planted holes and actionlint found one.
- No other tool here checks our Rust code for security.

## Rejected
| Option | Why not |
|---|---|
| actionlint | Mostly finds typing errors |
| Only one of the two | zizmor doesn't read Rust, and CodeQL only runs on GitHub |

## Consequences
- CodeQL is free because the repository is public.
