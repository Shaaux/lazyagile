---
id: E07-1
title: "Comment"
epic: "[[07-comments-and-following]]"
applies_to: Both
release_jira: "[[v0.2]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E07-1 Comment

As a team member, I want to comment on an item, so that the discussion is easy to find.
- `c` opens the comments of the item, subtask, epic or pull request under the cursor. If there are none, I can start writing right away.
- Comments are in one flat list, oldest first. Item lists show how many there are.
- `r` replies, starting with the person's name.
- `e` edits and `x` deletes, but only my own. Edited comments are marked.
- Jira: comments on an epic or item are Jira comments.
- Comments on a pull request go to the git provider, and Lazyagile tells me before sending.
