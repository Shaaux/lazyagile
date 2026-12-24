---
id: ADR-0055
title: "Keep the app and the server in one repository"
status: accepted
date: 2026-12-24
tags: [adr, architecture]
---

# ADR-0055: Keep the app and the server in one repository

**Decision: The app and the server are two programs in one repository.**

## Why
- They share the code for the rules and the git providers.
- One pull request can change both sides together.

## Rejected
| Option | Why not |
|---|---|
| Two repositories | Each could be released on its own, but the shared code would need its own versions |

## Consequences
- People still update the app and the server at different times, so [[0016-installing-and-updating|ADR-0016]] still applies.
