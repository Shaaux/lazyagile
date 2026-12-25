---
id: E03-7
title: "Change several items at once"
epic: "[[03-getting-around]]"
applies_to: Both
release_jira: "[[v0.3]]"
release_own_server: "[[v0.7]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E03-7 Change several items at once

As a planner, I want to select items and change them together, so that I can plan faster.
- `v` selects and `q` clears the selection. The screen shows how many are selected.
- `m w p e i D F x H L` change all of them, and `y Y` copies them.
- With items and subtasks selected on the board, `m H L` only move the items. Subtasks with different statuses need `m`, because `H L` can't move them together.
- One undo reverts all of it.
- Items that can't change stay the same, and a message says how many.
