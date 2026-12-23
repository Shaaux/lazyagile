---
id: E10
title: "Backlog and sprints"
status: draft
applies_to: [Both]
date: 2026-12-23
tags: [requirements, epic]
---

# E10 Backlog and sprints

Planning: what comes next, and when.

## E10-1 Order the backlog
**Both.** As a planner, I want one ranked list, so that the most important is always on top.
- `J K` changes the order. On Jira this is Jira's rank.
- Items without an estimate stand apart at the bottom.

## E10-2 See what fits in which sprint
**Both.** As a planner, I want the backlog cut at our usual pace, so that I see when something can be done.
- The usual pace is the average of the last three sprints, adjusted for their length. Without sprints, it is what was finished in the last six weeks. *(second part suggested)*
- Until something is finished, no line and no expected end is shown. *(suggested)*
- A line shows where each future sprint is full.

## E10-3 Plan a sprint
**Both.** As a planner, I want the sprint beside the backlog, so that I fill it without overfilling it.
- `L` puts an item in the sprint, `H` takes it back. `h l` steps through all planned sprints.
- It shows points planned, points that may carry over, points free and who has what.
- Too many points gives a warning, never a stop.

## E10-4 Manage sprints
**Both.** As a planner, I want to plan several sprints ahead, so that the team sees what is coming.
- `s` on Backlog lists finished, running and planned sprints.
- `a` adds one, `r` sets its goal, `t` its dates. `x` deletes a planned one, and its items go to the backlog.
- New sprints get the length from the settings. Jira: two weeks, unless told otherwise. *(suggested)*

## E10-5 Start a sprint
**Both.** As a planner, I want to start the next sprint, so that the team can begin.
- Only the first planned one can start, and only when none is running. Boards with parallel sprints in Jira are the exception.
- Items carried over get their column back.

## E10-6 Complete a sprint
**Both.** As a planner, I want to complete a sprint, so that we begin the next one clean.
- It asks where unfinished items go: the next sprint or the backlog.
- Then it asks whether the next sprint starts now. If not, the board stays empty until one does.
- It shows points done and what was added after the start.
- Open subtasks of finished items are finished too.

## E10-7 Look back at finished sprints
**Both.** As a team, we want to see old sprints, so that we can learn from them.
- Goal, dates, points done and planned, and every item in it.

## E10-8 Work without sprints
**Both.** As a team that doesn't use sprints, we want the board to just keep running, so that Lazyagile fits us too.
- Own server: an admin turns sprints off in the settings.
- `L` on Backlog puts an item on the board. No screen mentions sprints any more.
- Own server: finished items leave the board after two weeks, and can still be found. *(suggested)*
- Turning them off puts planned items back in the backlog. Turning them on makes the board the first sprint.

## E10-9 Set the dates of a sprint
**Both.** As a planner, I want to type dates the way I say them, so that planning is quick.
- `t` in the list takes a start and an end, or a start and a length: `28 Dec to 8 Jan`, `4 Jan, 2 weeks`, `today, 10 days`, `3 weeks`. Days are workdays.
- Later sprints move along and keep their length. Sprints never overlap, except parallel ones in Jira.
- A sprint can't end before it starts, or in the past. The start of a running one can't be later than today.
