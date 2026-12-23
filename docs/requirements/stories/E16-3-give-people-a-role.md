---
id: E16-3
title: "Give people a role"
epic: "[[16-teams-people-and-settings]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E16-3 Give people a role

As an admin, I want three roles, so that not everyone can change everything.
- Admin also changes settings, people and roles. Member plans and changes all work. Reader reads and comments, and gets no work.
- Maintainers at the git provider start as admins. Forgejo has no maintainers, so there the owners of the organization do. In other teams, whoever made the team does. In the one team for everyone, server admins do.
- Server admins can give roles in every team.
- Nobody can change their own role.
- Someone who becomes a Reader keeps their open items until they are given away. The admin sees how many.
- The server checks the role on every change, not only the app. *(suggested)*
