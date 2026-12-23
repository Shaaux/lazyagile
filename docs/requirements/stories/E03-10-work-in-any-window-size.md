---
id: E03-10
title: "Work in any window size"
epic: "[[03-getting-around]]"
applies_to: Both
release_jira: "[[v0.1]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E03-10 Work in any window size

As a user, I want the screens to fit my terminal, so that I can also use it in a small tmux pane.
- From 110 columns, it shows panels side by side. Below that it shows one at a time, and `h l` switches.
- The smallest size is 60 by 20. Below that, it shows a message.
- Resizing never loses the cursor or typed text.
