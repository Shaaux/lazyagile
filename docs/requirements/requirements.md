---
title: Requirements
status: draft
date: 2026-12-23
tags: [requirements]
---

# Requirements

What Lazyagile 1.0 must do. The [prototype](https://claude.ai/artifact/Hkoj8turpHPX5JBQyuB9Ed) shows how it looks and which keys do what. Where a note and the prototype differ, ask.

- **One note per epic and one per story.** Each story has a number that never changes, such as `E04-2`. A missing number is a story that was dropped.
- **A new story** starts from `Templates/Story.md`, in `stories/`. Its property `epic` puts it in the lists.
- **`applies_to`** says where a story applies: Both, Jira or Own server. Jira is built first.
- *(suggested)* marks an addition that is not in the prototype and not decided.
- Commands that only play something in the prototype, such as `:notify`, `:offline` and `:jira`, are not requirements.

![[Requirements Index.base#All]]

All stories, also by release for *Jira* or *Own server*: [[Stories.base|Stories]].

Also: [[quality|Quality requirements]] and [[not-in-1.0|Not in 1.0]].

## Releases
The split is *(suggested)*. Each release can be used by itself, and Jira is complete before our own server starts.

![[Releases.base#All]]

- **`release_jira`** and **`release_own_server`** say when a story works on that side. A story for both has two.
- A story is done when it works with everything released so far. If a later release adds something it mentions, that release adds that part too.

## To try on a real Jira site
Next to the points in the [[development-plan#2. Feasibility study|development plan]]:
- **Finishing a blocker** (`E06-4`): replacing "blocked by" with "relates to" means removing one link and adding another. Also without the permission, and with a blocker I may not see.
- **Completing an epic** (`E11-5`): taking its open items out of it, also on a team-managed project.
- **Final steps** (`E02-12`, `E10-6`): completing a sprint with open subtasks, deleting an epic, removing a file.
- **Where our own data goes** (`E02-10`): on the board, the item and the Jira user, and what fits there.
- **Order of epics** (`E11-1`): whether Jira can save it on a team-managed project.

## To settle in the architecture
- **Forgejo sign-in:** signing in through the browser can't be limited to certain rights, while an access token can. ([Forgejo's documentation](https://forgejo.org/docs/v17.0/user/authentication/oauth2-provider/)) This touches `E01-4`, `E01-5` and `Q-5`.
