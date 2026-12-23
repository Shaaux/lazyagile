---
id: E13-10
title: "Handle bot updates together"
epic: "[[13-branches-and-pull-requests]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E13-10 Handle bot updates together

As a developer, I want to merge dependency updates together, so that they don't pile up.
- The last row of the pull request list opens them.
- `A` merges all that passed their checks, and `M` merges one. Both ask once.
