---
id: ADR-0042
title: "The server keeps tables, plus a history of changes"
status: accepted
date: 2026-12-24
tags: [adr, architecture, server, data]
---

# ADR-0042: The server keeps tables, plus a history of changes

**Decision: The server stores the work in ordinary tables. Every change also adds a line to the history, in the same transaction.**

## Why
- Ordinary queries show the current work.
- The history feeds each item's own history, the statistics and live updates.

## Rejected
| Option | Why not |
|---|---|
| Event sourcing: store only the changes | Every overview must be built from them, which is much more work |
| Only tables | No history, and an app that lost its connection must load everything again |

## Consequences
- One part of the server makes every change, so none skips the history.
- Each team counts the changes it can see. An app that was away asks for everything after the last number it has.
