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

As a team, we want to see how long each step from commit to production takes, so that we know what slows us down.
- One lane shows coding, waiting for review, in review and waiting to deploy. The previous period is above it.
- It shows cycle time, lead time, deploys, failed deploys and items per week, over eight weeks.
- Cycle time is from first commit to merge, and lead time from first commit to production. The provider decides whether a deploy failed. *(suggested)*
- Forgejo has no deployments, so its times run from first commit to merge.
