---
id: E03-8
title: "Undo and redo"
epic: "[[03-getting-around]]"
applies_to: Both
release_jira: "[[v0.2]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E03-8 Undo and redo

As a user, I want to undo a mistake, so that I dare to work fast.
- `u` undoes my last change in this team, `U` redoes it. It goes back to when I opened Lazyagile.
- A merge, someone leaving a team and work another team has answered can't be undone, nor can anything before it. Lazyagile says so. Jira has more: [[E02-12-know-what-jira-cant-undo|E02-12]].
- If someone changed the same thing since, undo says so and doesn't overwrite it. *(suggested)*
