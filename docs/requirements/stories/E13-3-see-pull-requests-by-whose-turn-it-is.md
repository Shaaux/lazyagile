---
id: E13-3
title: "See pull requests by whose turn it is"
epic: "[[13-branches-and-pull-requests]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E13-3 See pull requests by whose turn it is

As a team member, I want all our open pull requests in one list, so that none is forgotten.
- Groups: waiting for a reviewer, waiting for the author, ready to merge. One that needs no approval is ready once its checks pass. Across all repositories, longest waiting first.
- Each shows its item, who it waits for and for how long.
- Updates from bots are folded into one row.
