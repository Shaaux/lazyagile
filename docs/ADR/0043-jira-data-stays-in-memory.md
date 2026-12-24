---
id: ADR-0043
title: "Jira data stays in memory"
status: accepted
date: 2026-12-24
tags: [adr, architecture, app, jira]
---

# ADR-0043: Jira data stays in memory

**Decision: The app loads the board first and the rest in the background, and keeps it in memory only.**

## Why
- The board is usable before a large backlog has loaded.
- Almost no team data is left on the computer.

## Rejected
| Option | Why not |
|---|---|
| A copy on disk | Faster to start, but leaves team data behind and can be outdated |
| Load only what is on screen | Every screen waits, and search and counts are incomplete |

## Consequences
- Each start loads everything again, 100 items per request.
- `lazyagile status` reads a small file with your items, their branches and the counts. Signing out deletes it.
- A file you open in another program, such as a video, is on disk while you use it. Closing Lazyagile or signing out deletes it. The next start deletes what a crash left behind.
