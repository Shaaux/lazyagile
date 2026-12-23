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

As an admin, I want three roles, so that I can limit who changes what.
- Members plan and change all work. Admins can also change settings, people and roles. Readers can read and comment, but can't be given work.
- Maintainers at the git provider start as admins. Forgejo has no maintainers, so the owners of the organization do. In other teams, the person who made the team does. In the one team for everyone, server admins do.
- Server admins can give roles in every team.
- Nobody can change their own role.
- If someone becomes a Reader, they keep their open items until those are given away. The admin sees how many.
- The server also checks the role on every change. *(suggested)*
