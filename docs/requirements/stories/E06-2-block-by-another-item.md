---
id: E06-2
title: "Block by another item"
epic: "[[06-links-and-blocking]]"
applies_to: Both
release_jira: "[[v0.3]]"
release_own_server: "[[v0.7]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E06-2 Block by another item

As a team member, I want to mark which item mine is waiting for, so that everyone sees why it is blocked.
- Every screen marks a blocked item in red and shows the item it is waiting for. It stays in its column. Only an unfinished item blocks, whatever the link says.
- An item can wait for several others.
- An item can't wait for itself, or for something that waits for it.
- Jira: if I'm not allowed to see the blocking item, Jira doesn't mention it. My item then doesn't look blocked to me.
- The board shows how many items are blocked.
