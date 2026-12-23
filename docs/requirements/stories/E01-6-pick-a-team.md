---
id: E01-6
title: "Pick a team"
epic: "[[01-installing-and-signing-in]]"
applies_to: Both
release_jira: "[[v0.1]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E01-6 Pick a team

As someone in several teams, I want to pick the one I work in, so that Lazyagile always opens that team.
- Lazyagile remembers my choice until I pick another team with `S` or `lazyagile teamselect`.
- If I'm only in one team, it doesn't ask.
- On Jira a team is a board, and the list shows its columns and whether it uses sprints.
- Own server: if a company has no teams at its git provider, everyone shares one team. When it adds real teams, the shared one stays until a server admin hides or deletes it.
- Own server: a message tells people who aren't in a team, and they get in as soon as an admin adds them.
