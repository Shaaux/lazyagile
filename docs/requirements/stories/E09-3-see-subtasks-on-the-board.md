---
id: E09-3
title: "See subtasks on the board"
epic: "[[09-board]]"
applies_to: Both
release_jira: "[[v0.1]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E09-3 See subtasks on the board

As a developer, I want to see the subtasks of an item on its card, so that I know what is left without opening it.
- Each subtask is a line with its title and status. It stays on the card of its item, whatever its status is. This is the same on every board.
- `j k` also go through the subtasks. The one under the cursor also shows its number, person, due date and what blocks it.
- `H L` and `m` change the status of the subtask under the cursor, `enter` opens it.
- A card in Done only shows subtasks that aren't done.
- `z` hides or shows all subtasks. When hidden, the card says how many are done.
- A subtask without an item on this board has a card of its own, in the column of its status.
