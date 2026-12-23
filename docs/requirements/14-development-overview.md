---
id: E14
title: "Development overview"
status: draft
date: 2026-12-23
tags: [requirements]
---

# E14 Development overview

Where code gets stuck, across all the team's repositories. Numbers are for the team, never per person.

## E14-1 See where time goes
**Both.** As a team, we want to see the way from commit to production, so that we know what slows us down.
- One lane: coding, waiting for review, in review, waiting to deploy. Above it the period before.
- Cycle time, lead time, deploys, failed deploys and items per week, over eight weeks.

## E14-2 See all repositories
**Both.** As a team, we want one line per repository, so that we see which one needs a look.
- Open pull requests, cycle time, main branch, production version, merged but not live, vulnerabilities. Trouble first.
- In a shared repository, only pull requests in our folders or linked to our items count.

## E14-3 Decide which repositories are ours
**Both.** As a team, we want the right repositories without a setup, so that the numbers mean something.
- Own server with a git provider: those the team maintains. An admin can count write access too.
- Jira or single sign-on: those with a branch or pull request for one of our items. An admin adds with `a` and hides with `x`.

## E14-4 Fix vulnerabilities in time
**Both.** As a team, we want every vulnerability with a deadline, so that the worst is fixed first.
- One row per problem, however many repositories it is in, sorted by deadline. The deadlines are in the settings.
- `M` merges the fixes that passed, `a` adds an item for the rest, `w` gives it to someone.
- It goes away when it is fixed everywhere, and its item is then done.
- The view is hidden where the provider has no list to read.

## E14-5 Accept a risk
**Both.** As a team, we want to accept a risk with a reason, so that the list stays honest.
- `x` needs a reason. `C` lists accepted risks, and `x` there takes one back.

## E14-6 See what is live
**Both.** As a team, we want to see which version runs where, so that we know if users have it.
- Per repository and environment, with each repository's own names. Trouble first.
- What is merged but not live, with its items.
- Deployments of the last seven days, and how many failed.
