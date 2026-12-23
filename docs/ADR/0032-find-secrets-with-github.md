---
id: ADR-0032
title: "Find leaked secrets with GitHub's scanning"
status: accepted
date: 2026-12-24
status_note: "Until v0.6, then we look at Betterleaks again"
tags: [adr, tools, security, temporary]
---

# ADR-0032: Find leaked secrets with GitHub's scanning

**Decision: GitHub's own secret scanning looks for leaked secrets. We add no other tool for now.**

## Why
- It refuses many known tokens before they are pushed.
- The tokens we use before v0.6 are of kinds it knows.

## Rejected
| Option | Why not |
|---|---|
| gitleaks | Its maker moved to Betterleaks and only [fixes security problems](https://thenewstack.io/betterleaks-open-source-secret-scanner/) |
| Betterleaks | Finds more, but isn't needed yet |
| TruffleHog | Weak on secrets without a fixed form |

## Consequences
- It misses secrets without a fixed form, such as a database password. We look at Betterleaks again when we build the server in v0.6.
