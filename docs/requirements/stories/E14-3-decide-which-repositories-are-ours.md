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

As a team, we want the right repositories without a setup, so that the numbers mean something.
- A team from the git provider: those the team maintains, or on Forgejo is admin of. The one team for everyone has all of them. A server admin can count write access too, for all teams.
- Jira, or a team we made ourselves: those with a branch or pull request for one of our items. An admin adds with `a`, from those they can open themselves, and hides with `x`. On Jira, see [[E16-7-change-the-teams-settings|E16-7]] for who that is.
