---
title: Requirements
status: draft
date: 2026-12-23
tags: [requirements]
---

# Requirements

What Lazyagile 1.0 must do. The [prototype](https://claude.ai/artifact/Hkoj8turpHPX5JBQyuB9Ed) shows how it looks and which keys do what. Where a note and the prototype differ, ask.

- **One note per epic.** Each story has a number that never changes, such as `E04-2`. A missing number is a story that was dropped.
- **Both, Jira or Own server** says where a story applies. Jira is built first.
- *(suggested)* marks an addition that is not in the prototype and not decided.
- Commands that only play something in the prototype, such as `:notify`, `:offline` and `:jira`, are not requirements.

| Epic | Stories | Both | Jira | Own server |
|---|---|---|---|---|
| [[01-installing-and-signing-in\|E01 Installing and signing in]] | 8 | 4 | 3 | 1 |
| [[02-jira-connection\|E02 Jira connection]] | 13 |  | 13 |  |
| [[03-getting-around\|E03 Getting around]] | 13 | 13 |  |  |
| [[04-items\|E04 Items]] | 10 | 8 |  | 2 |
| [[05-descriptions-and-files\|E05 Descriptions and files]] | 6 | 6 |  |  |
| [[06-links-and-blocking\|E06 Links and blocking]] | 4 | 4 |  |  |
| [[07-comments-and-following\|E07 Comments and following]] | 3 | 3 |  |  |
| [[08-home-and-notifications\|E08 Home and notifications]] | 7 | 7 |  |  |
| [[09-board\|E09 Board]] | 6 | 6 |  |  |
| [[10-backlog-and-sprints\|E10 Backlog and sprints]] | 9 | 9 |  |  |
| [[11-epics\|E11 Epics]] | 5 | 5 |  |  |
| [[12-time-spent\|E12 Time spent]] | 3 | 3 |  |  |
| [[13-branches-and-pull-requests\|E13 Branches and pull requests]] | 10 | 10 |  |  |
| [[14-development-overview\|E14 Development overview]] | 6 | 6 |  |  |
| [[15-work-between-teams\|E15 Work between teams]] | 6 | 1 |  | 5 |
| [[16-teams-people-and-settings\|E16 Teams, people and settings]] | 8 | 1 | 1 | 6 |
| [[17-running-your-own-server\|E17 Running your own server]] | 10 |  |  | 10 |
| **Total** | **127** | **86** | **17** | **24** |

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
