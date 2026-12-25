---
id: E04-6
title: "Break an item into subtasks"
epic: "[[04-items]]"
applies_to: Both
release_jira: "[[v0.2]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E04-6 Break an item into subtasks

As a developer, I want to split an item into subtasks, so that several people can work on one story.
- `A` adds one. A subtask has its own status, person, description, due date, branch and blocked mark.
- A subtask has the same epic and sprint as its item. It has no estimate and no subtasks.
- `space` on the card finishes a subtask or reopens it. `J K` change the order of the subtasks.
- When the last subtask is done, Lazyagile shows a message but doesn't move the item.
- If I finish an item with open subtasks, a message names them.
