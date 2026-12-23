---
id: E02-12
title: "Know what Jira can't undo"
epic: "[[02-jira-connection]]"
applies_to: Jira
release_jira: "[[v0.2]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E02-12 Know what Jira can't undo

As a Jira user, I want to know before I do something final, so that I don't count on undo.
- Starting or completing a sprint, deleting an epic and removing a file can't be undone in Jira. Lazyagile asks once first. *(suggested)*
- Undoing a move is a move too, and undoing a new item deletes it. If Jira refuses either, Lazyagile says why. For a new item it then offers to close it as Won't do, as in [[E02-6-close-with-a-reason|E02-6]].
