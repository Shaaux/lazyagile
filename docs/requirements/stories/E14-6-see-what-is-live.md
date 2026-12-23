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

As a team, we want to see which version runs where, so that we know what users have.
- It lists each repository and environment, using the repository's own names. Those with a failed or running deploy, or work that isn't live, come first.
- It shows what is merged but not live, with its items.
- It shows deployments in the last seven days, and how many failed.
- Forgejo has no deployments, so it shows the latest releases instead.
