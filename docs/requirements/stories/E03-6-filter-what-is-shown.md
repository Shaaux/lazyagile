---
id: E03-6
title: "Filter what is shown"
epic: "[[03-getting-around]]"
applies_to: Both
release_jira: "[[v0.2]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E03-6 Filter what is shown

As a user, I want to filter items, so that I only see the ones I need.
- `f` filters by person, epic, repository, mine, blocked, late or due within a week, high priority, bugs, followed, no person, no epic and no repository.
- Jira: I can also filter by label if the board has any.
- Adding a different kind narrows the list, and adding the same kind widens it. Picking a filter again removes it.
- The active filter is always visible. `f` `e` or `q` clears it.
- If the filter leaves the list empty, a message says so.
