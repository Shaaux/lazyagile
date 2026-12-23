---
title: Requirements
status: draft
date: 2026-12-23
tags: [requirements]
---

# Requirements

What Lazyagile 1.0 must do. The [prototype](https://claude.ai/artifact/Hkoj8turpHPX5JBQyuB9Ed) shows how it looks and which keys do what. Where a note and the prototype differ, ask.

- **One note per epic.** Each story has a number that never changes, such as `E04-2`. A missing number is a story that was dropped.
- **Both, Jira or Own server** says where a story applies. Jira is built first. The property `applies_to` sums this up per epic.
- *(suggested)* marks an addition that is not in the prototype and not decided.
- Commands that only play something in the prototype, such as `:notify`, `:offline` and `:jira`, are not requirements.

![[Requirements Index.base#All]]

Other views in [[Requirements Index.base|Requirements Index]]: *Jira*, *Own server*.

Also: [[quality|Quality requirements]] and [[not-in-1.0|Not in 1.0]].

## To try on a real Jira site
Next to the points in the [[development-plan#2. Feasibility study|development plan]]:
- **Finishing a blocker** (`E06-4`): replacing "blocked by" with "relates to" means removing one link and adding another. Also without the permission, and with a blocker I may not see.
- **Completing an epic** (`E11-5`): taking its open items out of it, also on a team-managed project.
- **Final steps** (`E02-12`, `E10-6`): completing a sprint with open subtasks, deleting an epic, removing a file.
- **Where our own data goes** (`E02-10`): on the board, the item and the Jira user, and what fits there.
- **Order of epics** (`E11-1`): whether Jira can save it on a team-managed project.

## To settle in the architecture
- **Forgejo sign-in:** signing in through the browser can't be limited to certain rights, while an access token can. ([Forgejo's documentation](https://forgejo.org/docs/v17.0/user/authentication/oauth2-provider/)) This touches `E01-4`, `E01-5` and `Q-5`.
