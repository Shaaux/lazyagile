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

As a user, I want to undo a mistake, so that I can work fast without worrying.
- `u` undoes my last change in this team, `U` redoes it. I can undo everything since I opened Lazyagile.
- I can't undo a merge, someone leaving a team, work another team has answered, or anything before those. Lazyagile shows a message. Jira has more limits, for example when I undo a new item: [[E02-12-know-what-jira-cant-undo|E02-12]].
- If someone has changed the same thing since, undo shows a message and doesn't overwrite it. *(suggested)*
