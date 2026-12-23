---
id: E13-4
title: "Judge a pull request"
epic: "[[13-branches-and-pull-requests]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E13-4 Judge a pull request

As a reviewer, I want one page per pull request, so that I have what I need to decide.
- It shows checks, size, conflicts, reviewer, comments and the item.
- `o` opens it in the browser. `b` checks it out in my local folder of that repository.
- I choose a parent folder once, and Lazyagile finds the repository below it by its git address. If there are unsaved changes, it refuses with a message. *(suggested)*
