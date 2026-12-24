---
id: ADR-0041
title: "The app has one state, changed by messages"
status: accepted
date: 2026-12-24
tags: [adr, architecture, app]
---

# ADR-0041: The app has one state, changed by messages

**Decision: Everything the app knows is in one state. Keys and answers from the network become messages, and only one place changes the state. Each screen has its own part of the state.**

## Why
- Undo, live updates and tests all work on the same state.
- Slow work can't block the screen, because its answer comes back as a message.

## Rejected
| Option | Why not |
|---|---|
| Components that each keep their own state | The same item on two screens can differ |
| The tui-realm framework | Ties the whole app to a small project |

## Consequences
- Every action needs a message, also a small one.
