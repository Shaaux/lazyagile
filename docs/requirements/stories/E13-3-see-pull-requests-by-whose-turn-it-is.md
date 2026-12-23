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

As a team member, I want all our open pull requests in one list, so that we don't forget any.
- The list covers all repositories in three groups: waiting for a reviewer, waiting for the author, and ready to merge. The longest waiting come first. If no approval is needed, a pull request is ready once its checks pass.
- Each shows its item, who it is waiting for and for how long.
- Bot updates share one row.
