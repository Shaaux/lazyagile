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
- On GitLab a team is a subgroup that has direct members, and those are its people. Other subgroups are no teams.
- Changes there arrive by themselves, within a day where the provider doesn't report them. A team that disappears there is hidden and keeps its work. Server admins see it under Needs you, can open it to answer its Inbox and to send or close its items, and can delete it as in [[E16-8-delete-a-team|E16-8]].
- `:teams` lists every team. `x` hides one that is only there for access, or the one for everyone.
