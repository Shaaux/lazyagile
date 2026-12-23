---
id: E14-6
title: "See what is live"
epic: "[[14-development-overview]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E14-6 See what is live

As a team, we want to see which version runs where, so that we know if users have it.
- Per repository and environment, with each repository's own names. First those with a failed or running deploy, or work that isn't live.
- What is merged but not live, with its items.
- Deployments of the last seven days, and how many failed.
- Forgejo has no deployments, so there it shows the latest releases instead.
