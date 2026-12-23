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

As a developer, I want my current item in my prompt or tmux bar, so that I see it without opening the app.
- `lazyagile status` shows team, item and how many things need me. `--short` fits a prompt.
- The item comes from the branch I'm on.
- It never makes the prompt wait: it answers within 50 ms, from what it last knew. *(suggested)*
