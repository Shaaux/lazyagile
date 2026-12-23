---
id: E13-2
title: "Manage branches"
epic: "[[13-branches-and-pull-requests]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E13-2 Manage branches

As a developer, I want to link, rename and unlink branches, so that the item shows the right ones.
- Lazyagile links a branch automatically if its name contains the item's full number, including the prefix.
- `b` also links an existing branch, or renames one without an open pull request. GitLab can't rename, so there Lazyagile creates a new branch and deletes the old one.
- A branch without a pull request shows as "branch only".
