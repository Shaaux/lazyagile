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

As a user, I want the screens to fit my terminal, so that it also works in a small tmux pane.
- From 110 columns there are panels side by side. Narrower shows one at a time, and `h l` switches.
- The smallest size is 60 by 20. Below that, a message says so.
- Resizing never loses the cursor or typed text.
