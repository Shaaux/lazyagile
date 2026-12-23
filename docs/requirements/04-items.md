---
id: E04
title: "Items"
status: draft
applies_to: [Both, Own server]
date: 2026-12-23
tags: [requirements, epic]
---

# E04 Items

Stories, tasks, bugs and their subtasks. See [[0008-three-level-hierarchy|ADR-0008]].

## E04-1 Add an item
**Both.** As a team member, I want to add an item from where I am, so that I don't lose my thought.
- `a` asks for a title. Tab switches between story, bug, task, subtask and epic, plus Jira's own types.
- It lands where I am: the column, sprint, backlog or epic under the cursor. Without a running sprint it goes to the backlog.
- Added on the board in To do or In progress, it is mine.
- The cursor is on the new item, so the next key changes it.
- If a filter would hide the new item, the filter is turned off. If the Jira board itself leaves it out, Lazyagile says so and gives its number.
- On a Jira board with several projects it asks which one, starting with the one under the cursor.

## E04-2 See everything about an item
**Both.** As a team member, I want one card per item, so that I don't have to look anywhere else.
- `enter` opens it: description, status, person, priority, due date, estimate, epic, subtasks, links, time spent and the newest comment.
- Repositories, branches and pull requests show only once there is a branch.
- Every change can be made from the card.

## E04-3 Change an item
**Both.** As a team member, I want one key per change, so that keeping items up to date costs nothing.
- `r` name, `t` type, `w` person, `p` estimate, `e` epic. `e` then `n` makes a new epic for it.
- With more than nine people in the team, `w` becomes type to find.
- A name can't be empty.
- The points to pick from come from the settings.

## E04-4 Set a priority
**Both.** As a planner, I want priorities like Jira's, so that everyone knows what comes first.
- `i` sets Highest, High, Medium, Low or Lowest. Medium is the default.
- Lists mark only what isn't Medium.
- On Jira, the priorities and the default are the site's.

## E04-5 Set a due date
**Both.** As a team member, I want an optional due date, so that a promise isn't forgotten.
- `D` takes a date as people type it: `4 Jan`, `tomorrow`, `fri`, `in 3 days`, `+2w`, `2027-01-04`. `none` removes it.
- It is yellow in the last three days and red when late.
- A date that has passed is refused. A date before the item's planned end gives a warning.

## E04-6 Break an item into subtasks
**Both.** As a developer, I want subtasks that are real work, so that several people can share one story.
- `A` adds one. A subtask has its own status, person, description, due date, branch and blocked mark.
- Epic and sprint follow the item. Subtasks have no estimate and no subtasks.
- `space` on the card finishes a subtask or opens it again.
- When the last subtask is done, Lazyagile says so but doesn't move the item.
- Finishing an item with open subtasks names them.

## E04-7 Move an item
**Both.** As a team member, I want to send an item anywhere from any list, so that I don't have to change tabs.
- An item nobody has becomes mine when I move it to In progress.
- `m` goes to any column, any sprint or the backlog. On our own server also to another team.

## E04-8 Close an item
**Own server.** As a team member, I want to close what we won't do, so that the backlog stays short.
- `x` closes it, subtasks included. An item in Done has to leave Done first.
- `C` lists closed items, and `x` there opens one again where it was.
- On Jira this is [[02-jira-connection#E02-6 Close with a reason|E02-6]].

## E04-9 See an item's history
**Both.** As a team member, I want to see who changed what, so that I don't have to ask.
- `h` on the card lists every change with who and when, oldest first.

## E04-10 Give items a number
**Own server.** As a team member, I want every item to have a short number, so that I can name it in a branch, a commit or a chat.
- Each team has its own prefix, made from its name, such as `WEB-24`. No two teams share one, and it stays when the team is renamed.
- Numbers count up and are never used again. *(second part suggested)*
- On Jira, items have their Jira numbers.
