---
id: E03-4
title: "Find anything"
epic: "[[03-getting-around]]"
applies_to: Both
release_jira: "[[v0.2]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E03-4 Find anything

As a user, I want one search for everything, so that I don't have to know where something is.
- `/` finds open and closed items, epics, finished epics and pull requests. On our own server it also searches the Inbox and what we sent.
- It searches titles, descriptions, comments, types, priorities and numbers. Matching numbers come first.
- An item from another team opens in that team, and `S` goes back. Own server: if I'm not in that team, I only see its title, unless it went through our team. Jira: I see what Jira lets me see.
