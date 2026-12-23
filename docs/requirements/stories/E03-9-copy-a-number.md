---
id: E03-9
title: "Copy a number"
epic: "[[03-getting-around]]"
applies_to: Both
release_jira: "[[v0.2]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E03-9 Copy a number

As a user, I want to copy an item's number, so that I can paste it in a commit or chat.
- `y` copies the number, `Y` the number and the title. For an epic without a number, it copies the name.
- It works for items, epics, Inbox items and pull requests, and over SSH if the terminal allows it. *(SSH suggested)*
