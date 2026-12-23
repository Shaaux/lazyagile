---
id: E13-9
title: "Nudge someone"
epic: "[[13-branches-and-pull-requests]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E13-9 Nudge someone

As an author, I want to remind a reviewer, so that my pull request doesn't get stuck.
- `n` nudges the person it is waiting for. Each person gets at most one nudge per pull request per day, whoever sends it.
- The nudge disappears when they review, push or merge. I can't nudge while checks are running.
- Own server: they see it under Needs you.
- Jira: I see the text first, then it is sent as a pull request comment that mentions them. They see the mention under Needs you.
