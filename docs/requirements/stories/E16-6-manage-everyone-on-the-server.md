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

As a server admin, I want a list of all people, so that I control who has access.
- A server admin manages teams, people and sign-in for the whole server, separately from team roles. See [[0026-server-admins|ADR-0026]].
- `:everyone` shows everyone's teams and when they were last active.
- Removing someone signs them out everywhere at once, and they can't sign in until let back in. If someone loses their last way to sign in, at the git provider or in single sign-on, they are signed out within a day. They can sign in again when it is back. Server admins see this under Needs you, and the person keeps their work until one removes them.
- Server admins can add and remove other server admins. Nobody can remove themselves.
