---
id: ADR-0029
title: "Check dependencies with cargo-deny and GitHub's alerts"
status: accepted
date: 2026-12-24
tags: [adr, tools, security]
---

# ADR-0029: Check dependencies with cargo-deny and GitHub's alerts

**Decision: cargo-deny checks our dependencies for known vulnerabilities, licenses and sources. GitHub's alerts stay on beside it.**

## Why
- It covers Q-10 and Q-21 in [[quality]] with one tool.
- Rust's list of vulnerabilities and GitHub's [each miss reports the other has](https://www.safeguard.sh/resources/blog/cargo-audit-vs-dependabot-rustsec-github-advisory-gap-2026).

## Rejected
| Option | Why not |
|---|---|
| cargo-audit | Only vulnerabilities |
| OSV-Scanner | Reads both lists, but doesn't check where a package comes from |
| cargo-vet | Someone has to review the code of every dependency |
| Only GitHub's alerts | No licenses, and many Rust reports are missing |

## Consequences
- It also runs every night on the last release, because vulnerabilities are found after we publish.
