---
id: E13-7
title: "Move the item when its code is merged"
epic: "[[13-branches-and-pull-requests]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E13-7 Move the item when its code is merged

As a team, we want the card to move automatically, so that the board matches the code.
- When the last pull request merges and every branch has one, the item goes to Done. On Jira it makes one move: to Done, or else to the next column Jira allows.
- A merge never reopens a closed item, or brings back one sent to another team.
- Own server: this also works when nobody has the app open. Jira: see [[E02-9-catch-up-on-merges|E02-9]].
