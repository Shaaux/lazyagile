---
id: ADR-0030
title: "Check our own rules with a script"
status: accepted
date: 2026-12-24
tags: [adr, tools]
---

# ADR-0030: Check our own rules with a script

**Decision: A script of our own checks the rules that no ready-made tool knows, such as a dependency missing from the log.**

## Why
- The rules are easy to check and easy to forget.

## Rejected
| Option | Why not |
|---|---|
| Danger | We would still write every rule, and it needs write access to pull requests |
| Only the review | It can miss something without anyone noticing |

## Consequences
- We maintain the script.
- It needs Python.
