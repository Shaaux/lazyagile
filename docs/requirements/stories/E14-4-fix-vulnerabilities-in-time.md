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

As a team, we want every vulnerability with a deadline, so that the worst is fixed first.
- One row per problem, however many repositories it is in, sorted by deadline. The deadlines are in the settings.
- `M` merges the fixes that passed, `a` adds an item for the rest, `w` gives it to someone.
- It goes away when it is fixed everywhere, and its item is then done. On Jira that happens while someone has Lazyagile open.
- The view is hidden where the provider has no list to read, such as Forgejo.
