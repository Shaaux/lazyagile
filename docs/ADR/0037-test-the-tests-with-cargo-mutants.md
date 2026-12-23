---
id: ADR-0037
title: "Test the tests with cargo-mutants"
status: accepted
date: 2026-12-24
tags: [adr, tools, testing]
---

# ADR-0037: Test the tests with cargo-mutants

**Decision: cargo-mutants breaks our code on purpose, to see if a test fails.**

## Why
- Agents write our tests, and a test can pass without checking anything.
- In a trial, a weak test got 100% coverage. It noticed none of the 14 changes cargo-mutants made.

## Rejected
| Option | Why not |
|---|---|
| Coverage | Shows that code ran, not that a test checked the result |
| Only the review | Weak tests are hard to spot by reading |

## Consequences
- It is slow. Pull requests test only the changed lines, and everything is tested once a week.
