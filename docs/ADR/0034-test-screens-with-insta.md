---
id: ADR-0034
title: "Test screens with insta"
status: accepted
date: 2026-12-24
tags: [adr, tools, testing]
---

# ADR-0034: Test screens with insta

**Decision: Tests compare each screen with a saved copy, using insta.**

## Why
- A pull request shows what a screen looked like before and after, colors included.
- Ratatui [recommends it](https://ratatui.rs/recipes/testing/snapshots/).

## Rejected
| Option | Why not |
|---|---|
| expect-test | Keeps the screen in the test, which gets long at 34 lines per screen |
| No library | We would type every screen again after a change |

## Consequences
- It is easy to accept a wrong screen, so changed screens need a careful review.
