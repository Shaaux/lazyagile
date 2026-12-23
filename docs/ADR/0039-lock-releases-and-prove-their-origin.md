---
id: ADR-0039
title: "Lock releases and prove their origin"
status: accepted
date: 2026-12-24
tags: [adr, distribution, security]
---

# ADR-0039: Lock releases and prove their origin

**Decision: Every release is locked, and GitHub records which code and workflow built it.**

## Why
- Nobody can replace a file after it is published, including us.
- There is no signing key to protect.

## Rejected
| Option | Why not |
|---|---|
| Only locked releases | Doesn't show how a file was built |
| cosign | One more tool for us and for users |
| minisign | Needs a key that must never leak |
| Only checksums | Whoever replaces a file can replace its checksum |

## Consequences
- To check a download, users need GitHub's `gh` program.
- A broken release gets a new version number.
