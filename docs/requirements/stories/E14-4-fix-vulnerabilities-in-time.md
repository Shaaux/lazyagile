---
id: E14-4
title: "Fix vulnerabilities in time"
epic: "[[14-development-overview]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E14-4 Fix vulnerabilities in time

As a team, we want a deadline for every vulnerability, so that we fix the worst first.
- Each problem has one row, however many repositories it is in, sorted by deadline. We set the deadlines in the settings.
- `M` merges the fixes that passed, `a` adds an item for the rest, and `w` gives it to someone.
- When it is fixed everywhere, it disappears and its item is done. On Jira, that happens while someone has Lazyagile open.
- The view is hidden if the provider has no list to read, such as Forgejo.
