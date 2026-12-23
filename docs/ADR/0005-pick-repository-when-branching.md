---
id: ADR-0005
title: "Pick the repository when creating a branch"
status: accepted
date: 2026-12-22
tags: [adr, github, data-model]
---

# ADR-0005: Pick the repository when creating a branch

**Decision: Items belong to a workspace, not a repository. Creating a branch asks for one, from a searchable list of those you can access, and links the branch to the item.**

## Why
- Work without code fits: a marketing launch is just an epic.
- No need to choose repositories in advance.

## Rejected
| Option | Why not |
|---|---|
| Set repositories on the item up front | Rigid, and often unknown before work starts |

## Consequences
- You can't see which repositories a story touches until someone starts it.
