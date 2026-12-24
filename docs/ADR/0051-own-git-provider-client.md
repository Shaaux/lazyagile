---
id: ADR-0051
title: "Write our own client for the git providers"
status: accepted
date: 2026-12-24
tags: [adr, libraries, integrations]
---

# ADR-0051: Write our own client for the git providers

**Decision: GitHub, GitLab and Forgejo each get a small client of our own on reqwest, behind one interface.**

## Why
- Each provider plugs in the same way.
- Limits, errors and tests work the same for all three.
- No extra packages. Signing for the GitHub App uses aws-lc-rs, which reqwest already brings.

## Rejected
| Option | Why not |
|---|---|
| A library for each (octocrab, gitlab, forgejo-api) | Three different styles, and forgejo-api has few users |
| Libraries for some | Two ways of working to test and maintain |

## Consequences
- We write the types for requests and answers ourselves.
- We have to notice when a provider changes something.
