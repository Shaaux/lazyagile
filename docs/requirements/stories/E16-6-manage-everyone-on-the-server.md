---
id: E16-6
title: "Manage everyone on the server"
epic: "[[16-teams-people-and-settings]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E16-6 Manage everyone on the server

As a server admin, I want a list of all people, so that I control who gets in.
- A server admin looks after teams, people and sign-in for the whole server, next to the roles in a team. See [[0026-server-admins|ADR-0026]].
- `:everyone` shows everyone's teams and when they were last here.
- Removing someone signs them out everywhere at once, and they can't sign in until let back in. Someone whose last way to sign in ends, at the git provider or in single sign-on, is signed out within a day, and gets in again when it is back. Until a server admin, who sees it under Needs you, removes them, they keep their work.
- Server admins can be added and removed. Nobody can remove themselves.
