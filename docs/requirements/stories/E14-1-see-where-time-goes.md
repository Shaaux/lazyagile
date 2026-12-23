---
id: E14-1
title: "See where time goes"
epic: "[[14-development-overview]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E14-1 See where time goes

As a team, we want to see the way from commit to production, so that we know what slows us down.
- One lane: coding, waiting for review, in review, waiting to deploy. Above it the period before.
- Cycle time, lead time, deploys, failed deploys and items per week, over eight weeks.
- Cycle time is from first commit to merge, lead time from first commit to production. A deploy failed when the provider says so. *(suggested)*
- Forgejo has no deployments, so there times run from first commit to merge.
