---
id: E08
title: "Home and notifications"
status: draft
applies_to: [Both]
date: 2026-12-23
tags: [requirements, epic]
---

# E08 Home and notifications

What do I do now, and who is waiting for me?

## E08-1 See my work
**Both.** As a team member, I want my own work first, so that I can start right away.
- In progress, in review and up next, with subtasks and the state of pull requests.
- The epic of the item under the cursor, with its progress.

## E08-2 See how the sprint is going
**Both.** As a team member, I want time and work side by side, so that I see if we are behind.
- Two lanes: days gone, and points done, in review, in progress and to do.
- It says how many points we are ahead or behind, and when the sprint ends.
- Without sprints this isn't shown.

## E08-3 See who needs me
**Both.** As a team member, I want one list of what waits for me, so that I don't have to look for it.
- My late items and those due by tomorrow, on top.
- Reviews asked of me, nudges, mentions, comments on my items and items given to me.
- My pull requests: approved, changes asked for, checks failed.
- My items that are no longer blocked. On our own server also work another team denied.
- `enter` opens it, and it leaves the list when handled. `x` clears it, but a due date returns once when it becomes late.

## E08-4 See other teams that need me
**Both.** As someone in several teams, I want to know when another team waits for me, so that I don't have to check them all.
- One line on Home, and a count per team in the list that `S` opens.
- Jira: only boards that I opened in Lazyagile before.

## E08-5 See what is happening
**Both.** As a team member, I want a live feed, so that I know what the others are doing.
- New lines appear by themselves: moves, merges, new items, branches.
- Own server: the top line shows how many are online.

## E08-6 Get a desktop notification
**Both.** As a team member, I want to hear from Lazyagile while it is in the background, so that I don't have to keep looking.
- Only while the app is open.
- In the settings I choose everything under Needs you, only mentions and nudges, or nothing.

## E08-7 See my status in the shell
**Both.** As a developer, I want my current item in my prompt or tmux bar, so that I see it without opening the app.
- `lazyagile status` shows team, item and how many things need me. `--short` fits a prompt.
- The item comes from the branch I'm on.
- It never makes the prompt wait: it answers within 50 ms, from what it last knew. *(suggested)*
