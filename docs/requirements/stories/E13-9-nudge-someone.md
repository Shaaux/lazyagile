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

As an author, I want to remind a reviewer, so that my pull request doesn't lie still.
- `n` nudges whoever it waits for, once per person and pull request per day, whoever sends it.
- It goes away when they review, push or merge. No nudge while checks are running.
- Own server: it shows under their Needs you.
- Jira: it becomes a comment on the pull request that mentions them, and shows the text before sending. It reaches their Needs you as a mention.
