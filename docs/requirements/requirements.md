---
title: Requirements
status: draft
date: 2026-12-23
tags: [requirements]
---

# Requirements

These notes say what Lazyagile 1.0 must do. The [prototype](../design/prototype.html) shows the screens and keys. If a note and the prototype differ, ask.

- Each epic and each story has its own note. A story's number, such as `E04-2`, never changes. If a number is missing, we dropped that story.
- To add a story, use `Templates/Story.md` and save it in `stories/`. The property `epic` puts it in the lists.
- `applies_to` says where a story applies: Both, Jira or Own server. We build Jira first.
- *(suggested)* marks an undecided addition that isn't in the prototype.
- Commands that only simulate something in the prototype, such as `:notify`, `:offline` and `:jira`, aren't requirements.

![[Requirements Index.base#All]]

[[Stories.base|Stories]] lists every story, also by release for *Jira* or *Own server*.

See also [[quality|Quality requirements]] and [[not-in-1.0|Not in 1.0]].

## Releases
You can use each release by itself. We finish Jira before starting on our own server.

![[Releases.base#All]]

- `release_jira` and `release_own_server` say when a story works on each side. A story for both has both.
- A story is done when it works with everything released so far. If it mentions something from a later release, that release adds that part.

## To try on a real Jira site
We tried the other points on a test site on 23 December 2026, as an admin and as an ordinary member. These are left:
- **Guests:** what they can see and change.
- **Board admins** (`E02-10`): whether an ordinary member who is made admin of a board can save our settings on it.
- **Parallel sprints** (`E02-8`): Jira's own setting for them. Two sprints ran at the same time without it.

## To settle in the architecture
- **Forgejo sign-in:** we can't limit the rights of a browser sign-in, but we can with an access token. ([Forgejo's documentation](https://forgejo.org/docs/v17.0/user/authentication/oauth2-provider/)) This affects `E01-4`, `E01-5` and `Q-5`.
