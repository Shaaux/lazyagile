---
id: ADR-0008
title: "Three levels: epic, item, subtask"
status: accepted
date: 2026-12-22
tags: [adr, data-model]
---

# ADR-0008: Three levels: epic, item, subtask

**Decision: Epic → story, task or bug → subtask, and no deeper. A subtask is a full item with its own status and assignee. Only stories, tasks and bugs have points.**

## Why
- Subtasks are real work, not checklist lines.
- Points on one level are never counted twice.

## Rejected
| Option | Why not |
|---|---|
| Subtasks as a tick and a text | Can't be assigned or tracked |
| Points on subtasks | More estimating |

## Consequences
- Points count only when the whole item is done.
