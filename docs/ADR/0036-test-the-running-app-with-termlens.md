---
id: ADR-0036
title: "Test the running app with termlens"
status: accepted
date: 2026-12-24
tags: [adr, tools, testing]
---

# ADR-0036: Test the running app with termlens

**Decision: A few tests start the real app in a terminal, using termlens.**

## Why
- Screen tests never start the app, so they miss a broken start, exit or crash.
- It waits for the screen, and shows it when a test fails.

## Rejected
| Option | Why not |
|---|---|
| tmux | In a trial, a failed test left the app running and broke the next one |
| portable-pty and vt100 | termlens is built on them, and we would write the rest ourselves |
| No such tests | Users would find a broken start before we do |

## Consequences
- It is four months old and has one maintainer. If it is abandoned, we move these tests to the two libraries under it.
