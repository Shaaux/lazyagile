---
id: E02
title: "Jira connection"
status: draft
date: 2026-12-23
tags: [requirements]
---

# E02 Jira connection

Lazyagile as a client for Jira Cloud, with no server in between. Built first.

## E02-1 See the board as it is in Jira
**Jira.** As a Jira user, I want my board's items, columns, sprints and estimates, so that there is nothing to set up.
- Everything on the board comes along, also with thousands of items in the backlog. *(suggested)*
- Items show Jira's own types and priorities.
- An item shows the labels it has in Jira. Lazyagile doesn't manage labels.

## E02-2 Change Jira from the terminal
**Jira.** As a Jira user, I want my changes to be in Jira at once, so that colleagues in the browser see the same.
- Every change is saved in Jira under my name.
- A change that Jira refuses is taken back on screen, with Jira's reason. *(suggested)*

## E02-3 See what others change
**Jira.** As a Jira user, I want changes from others to appear by themselves, so that I never work on old data.
- They appear within 15 seconds. *(suggested)*
- The bottom line shows how long ago Jira was read.
- When Jira asks us to slow down, Lazyagile waits and says so. *(suggested)*

## E02-4 Follow Jira's workflow
**Jira.** As a Jira user, I want to see which moves Jira allows, so that I don't have to guess.
- The move menu marks what isn't allowed and names the status that has to come first.
- A refused move leaves the item where it was and says why.

## E02-5 Fill in what Jira requires
**Jira.** As a Jira user, I want to be asked for required fields, so that adding or moving an item never fails.
- Only required fields are asked for, when adding an item, changing its type or moving it.
- Leaving the question changes nothing and keeps what I typed.
- The answers show on the item's card.

## E02-6 Close with a reason
**Jira.** As a Jira user, I want `x` to finish an item with a reason, because Jira has no "closed".
- The reasons are those Jira offers, such as Won't do or Duplicate.
- `C` lists these items with their reason, and `x` there opens one again.

## E02-7 Estimate in hours
**Jira.** As a member of a board that counts hours, I want hours everywhere instead of points, so that the numbers match Jira.
- `p` takes `6h`, `2d` or `1h 30m`.
- The length of a day comes from the Jira site.
- Sprints, epics and progress count hours too.

## E02-8 Work with several running sprints
**Jira.** As a member of a board with parallel sprints, I want to switch between them, so that I see one at a time.
- `gs` shows the next running sprint, and `ma` moves an item to the other.
- Home, Board and Backlog follow the sprint that is shown.

## E02-9 Catch up on merges
**Jira.** As a Jira user, I want cards moved whose pull requests merged while nobody had Lazyagile open, so that the board is right.
- The next person who opens it moves those cards, and sees which ones.
- The same goes for vulnerabilities fixed in the meantime. *(suggested)*
- Two people opening at once don't move a card twice. *(suggested)*

## E02-10 Keep our settings on the board
**Jira.** As a team, we want settings that Jira doesn't have saved on the board in Jira, so that everyone gets the same.
- On the board, for everyone: the points to pick from, vulnerability deadlines, and added or hidden repositories. Also accepted risks, and who fixes a vulnerability. *(last two suggested)*
- On my own Jira user, only for me: the running timer, what I cleared from Needs you, and the boards I hid or opened before. *(suggested)*
- Someone who may not change the board gets a personal copy of its settings, and is told so.

## E02-11 Hide what a project doesn't have
**Jira.** As a Jira user, I want keys hidden for things that are turned off in our project, so that nothing fails for no reason.
- This holds for links, time tracking, due dates and priority.

## E02-12 Know what Jira can't undo
**Jira.** As a Jira user, I want to know before I do something final, so that I don't count on undo.
- Completing a sprint, deleting an epic and removing a file can't be undone in Jira. Lazyagile asks once first. *(suggested)*
- Undoing a move is a move too. If the workflow refuses it, Lazyagile says why.

## E02-13 Hide a board
**Jira.** As a Jira user, I want to hide boards I never use, so that my list stays short.
- `:teams` lists the boards, and `x` hides one or shows it again. Only for me.
