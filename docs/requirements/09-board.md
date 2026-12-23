---
id: E09
title: "Board"
status: draft
applies_to: [Both]
date: 2026-12-23
tags: [requirements, epic]
---

# E09 Board

The running sprint, or the team's continuous flow.

## E09-1 See the board
**Both.** As a team member, I want all work of the sprint in columns, so that I see where everything is.
- Own server: To do, In progress, In review, Done.
- Jira: the board's own columns. When they don't fit, the board scrolls sideways and names the hidden ones.
- Each column shows its number of items and points.
- A card shows title, person, priority, due date, subtasks done, blocked mark, comments and pull requests.

## E09-2 Move cards
**Both.** As a team member, I want to move a card with one key, so that the board is always right.
- `H L` moves it to the next column, `J K` changes its place in the column.
- The cursor stays on the card.

## E09-3 See subtasks on the board
**Both.** As a developer, I want subtasks as cards of their own, so that shared work is visible.
- Each one stands in the column of its own status, with the number of its item.
- `z` folds them all, and shows them again.

## E09-4 Limit work in progress
**Both.** As a team, we want a limit per column, so that we finish before we start.
- Above the limit the count turns red and the move gives a message. It is never refused.
- Subtasks don't count. On Jira the board decides that.

## E09-5 See what came in after the start
**Both.** As a planner, I want to see what was added during the sprint, so that I know why it grew.
- A mark on the card and a count on the board.
- Something taken out and put back doesn't count.

## E09-6 Know why the board is empty
**Both.** As a team member, I want to be told when no sprint is running, so that I know what to do.
- Home and Board say so, and how to start one.
