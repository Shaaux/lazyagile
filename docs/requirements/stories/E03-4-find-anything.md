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
- `/` finds items, epics, pull requests and finished epics. On our own server also the Inbox and what we sent.
- It finds closed items too.
- It searches titles, descriptions, comments, types, priorities and numbers. A matching number comes first.
- An item of another team opens in that team, and `S` goes back. Own server: if I'm not in that team, I see only its title, unless it went through our team. Jira: I see what Jira lets me see.
