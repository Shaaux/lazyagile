---
id: E16-1
title: "Get teams from the git provider"
epic: "[[16-teams-people-and-settings]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E16-1 Get teams from the git provider

As a server admin, I want teams and people from GitHub, GitLab or Forgejo, so that I set them up once.
- On GitLab, a team is a subgroup with direct members, and those are its people. Other subgroups aren't teams.
- Lazyagile picks up changes there automatically, within a day if the provider doesn't report them. If a team disappears there, Lazyagile hides it and keeps its work. Server admins see it under Needs you. They can open it to answer its Inbox and to send or close its items, or delete it as in [[E16-8-delete-a-team|E16-8]].
- `:teams` lists every team. `x` hides one that only exists for access, or the one for everyone.
