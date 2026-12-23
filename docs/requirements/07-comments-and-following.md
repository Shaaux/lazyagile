---
id: E07
title: "Comments and following"
status: draft
applies_to: [Both]
date: 2026-12-23
tags: [requirements, epic]
---

# E07 Comments and following

Talking about work, next to the work.

## E07-1 Comment
**Both.** As a team member, I want to comment on an item, so that the discussion stays with it.
- `c` opens the comments of the item, subtask, epic or pull request under the cursor. Without comments it starts writing.
- One flat list, oldest first. Lists show how many there are.
- `r` answers, and starts with the person's name.
- `e` changes and `x` deletes only my own. A changed comment says so.
- Jira: comments on an epic or item are Jira comments.
- Comments on a pull request go to the git provider, and Lazyagile says so before sending.

## E07-2 Mention someone
**Both.** As a team member, I want to mention someone, so that they see it.
- `@` suggests names and tab fills one in.
- It shows under their Needs you. So do comments on items they have.
- Answering takes it off the list.

## E07-3 Follow an item
**Both.** As a team member, I want to follow an item I don't have, so that I hear what happens to it.
- `F` follows and stops following. On Jira this is Jira's watching, so what Jira made me watch counts too.
- Changes by others to its status, person, due date or comments show under Needs you, and opening it clears them.
- Following ends when the item becomes mine or goes to another team.
