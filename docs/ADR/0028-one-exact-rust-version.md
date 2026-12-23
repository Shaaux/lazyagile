---
id: ADR-0028
title: "Build with one exact Rust version"
status: accepted
date: 2026-12-24
tags: [adr, tools]
---

# ADR-0028: Build with one exact Rust version

**Decision: We build with one exact Rust version, set in the repository. Its own formatter and Clippy check the code.**

## Why
- Computers and GitHub always use the same version.
- A new version comes as a pull request, so a new Clippy warning can't break unrelated work.

## Rejected
| Option | Why not |
|---|---|
| Always the newest stable version | A check can fail while nobody changed anything |
| Nix or mise | One more program to install and learn |

## Consequences
- Rust releases a version every six weeks, and we update each time.
