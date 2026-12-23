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

As a user, I want to filter items, so that I see only what matters now.
- `f` filters by person, epic, repository, mine, blocked, late or due within a week, high priority, bugs, followed, no person, no epic and no repository.
- Jira: also by label, when the board has any.
- Another kind narrows the list, the same kind widens it. Picking one again takes it off.
- The active filter is always visible. `f` `e` or `q` shows everything.
- An empty list says that the filter is the reason.
