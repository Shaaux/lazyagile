---
id: E08-7
title: "See my status in the shell"
epic: "[[08-home-and-notifications]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E08-7 See my status in the shell

As a developer, I want my current item in my prompt or tmux bar, so that I can see it without opening the app.
- `lazyagile status` shows the team, item and how many things need me. `--short` is short enough for a prompt.
- It finds the item from my current branch.
- It answers within 50 ms from the last known data, so the prompt never waits. *(suggested)*
