---
id: E14
title: "Development overview"
status: draft
applies_to: [Both]
date: 2026-12-23
tags: [requirements, epic]
---

# E14 Development overview

Where code gets stuck, across all the team's repositories. Numbers are for the team, never per person.

## E14-1 See where time goes
**Both.** As a team, we want to see the way from commit to production, so that we know what slows us down.
- One lane: coding, waiting for review, in review, waiting to deploy. Above it the period before.
- Cycle time, lead time, deploys, failed deploys and items per week, over eight weeks.
- Cycle time is from first commit to merge, lead time from first commit to production. A deploy failed when the provider says so. *(suggested)*
- Forgejo has no deployments, so there times run from first commit to merge.

## E14-2 See all repositories
**Both.** As a team, we want one line per repository, so that we see which one needs a look.
- Open pull requests, cycle time, main branch, production version, merged but not live, vulnerabilities.
- First those that need a look: main branch or last deploy failed, merged work isn't live, or a vulnerability is due within a week. *(suggested)*
- In a shared repository, only pull requests linked to our items count. For teams from the git provider, also those in the folders its CODEOWNERS file gives them.

## E14-3 Decide which repositories are ours
**Both.** As a team, we want the right repositories without a setup, so that the numbers mean something.
- A team from the git provider: those the team maintains, or on Forgejo is admin of. The one team for everyone has all of them. A server admin can count write access too, for all teams.
- Jira, or a team we made ourselves: those with a branch or pull request for one of our items. An admin adds with `a`, from those they can open themselves, and hides with `x`. On Jira, see [[16-teams-people-and-settings#E16-7 Change the team's settings|E16-7]] for who that is.

## E14-4 Fix vulnerabilities in time
**Both.** As a team, we want every vulnerability with a deadline, so that the worst is fixed first.
- One row per problem, however many repositories it is in, sorted by deadline. The deadlines are in the settings.
- `M` merges the fixes that passed, `a` adds an item for the rest, `w` gives it to someone.
- It goes away when it is fixed everywhere, and its item is then done. On Jira that happens while someone has Lazyagile open.
- The view is hidden where the provider has no list to read, such as Forgejo.

## E14-5 Accept a risk
**Both.** As a team, we want to accept a risk with a reason, so that the list stays honest.
- `x` needs a reason. `C` lists accepted risks, and `x` there takes one back.

## E14-6 See what is live
**Both.** As a team, we want to see which version runs where, so that we know if users have it.
- Per repository and environment, with each repository's own names. First those with a failed or running deploy, or work that isn't live.
- What is merged but not live, with its items.
- Deployments of the last seven days, and how many failed.
- Forgejo has no deployments, so there it shows the latest releases instead.
