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

As a Jira user, I want a warning before I do something I can't undo, so that I can still change my mind.
- Jira can't undo starting or completing a sprint, deleting an epic or removing a file. Lazyagile asks once before doing these. *(suggested)*
- Undoing a move is another move in Jira. If Jira refuses, Lazyagile says why.
- Undoing a new item deletes it, if I have the right to delete items. By default most members don't, not even for their own. Lazyagile then offers to close it as Won't do, as in [[E02-6-close-with-a-reason|E02-6]].
