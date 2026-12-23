---
id: E04-1
title: "Add an item"
epic: "[[04-items]]"
applies_to: Both
release_jira: "[[v0.2]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E04-1 Add an item

As a team member, I want to add an item from any screen, so that I can write down an idea right away.
- `a` asks for a title. Tab switches between story, bug, task, subtask and epic, plus Jira's own types.
- It goes into the column, sprint, backlog or epic under the cursor. If the team uses sprints but none is running, it goes to the backlog.
- If I add it on the board in To do or In progress, it is assigned to me.
- The cursor moves to the new item, so I can change it right away.
- If a filter would hide the new item, Lazyagile turns the filter off. If the Jira board itself leaves it out, a message says so and gives its number.
- On a Jira board with several projects, it asks which one, starting with the one under the cursor.
