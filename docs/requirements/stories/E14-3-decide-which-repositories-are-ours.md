---
id: E14-3
title: "Decide which repositories are ours"
epic: "[[14-development-overview]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E14-3 Decide which repositories are ours

As a team, we want Lazyagile to find our repositories, so that the numbers are about our own work.
- A team from the git provider has the repositories it maintains, or on Forgejo those it is admin of. The one team for everyone has all of them. A server admin can also count write access, for all teams.
- On Jira, or in a team we made ourselves, these are the repositories with a branch or pull request for one of our items. An admin can add any they can open themselves with `a`, and hide one with `x`. On Jira, [[E16-7-change-the-teams-settings|E16-7]] says who counts as admin.
