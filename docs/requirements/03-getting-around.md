---
id: E03
title: "Getting around"
status: draft
applies_to: [Both]
date: 2026-12-23
tags: [requirements, epic]
---

# E03 Getting around

Everything by keyboard, the same way on every screen.

## E03-1 Move with vim keys
**Both.** As a user, I want vim keys everywhere, so that I never need the mouse.
- `h j k l`, `gg` and `G` move, `enter` opens, `q` goes back.
- Upper case takes the item along: `H L` to the side, `J K` up and down.
- On items, a key means the same on every tab. A key that does nothing here says so.
- Arrow keys, Home and End work in every text field.

## E03-2 Switch between tabs
**Both.** As a user, I want one key per tab, so that everything is one step away.
- `1` Home, `2` Board, `3` Backlog, `4` Epics, `5` Issues, `6` Dev. `gt` and `gT` go to the next and the previous.
- The top line shows company / team, with counts beside Home (Needs you) and Issues (Inbox).

## E03-3 See which keys work
**Both.** As a new user, I want to see the keys, so that I can learn as I go.
- The bottom line shows the main keys of this screen, as many as fit.
- `?` shows all of them.

## E03-4 Find anything
**Both.** As a user, I want one search for everything, so that I don't have to know where something is.
- `/` finds items, epics, pull requests and finished epics. On our own server also the Inbox and what we sent.
- It finds closed items too.
- It searches titles, descriptions, comments, types, priorities and numbers. A matching number comes first.
- An item of another team opens in that team, and `S` goes back. Own server: if I'm not in that team, I see only its title, unless it went through our team. Jira: I see what Jira lets me see.

## E03-5 Type a command
**Both.** As a user, I want `:` commands, so that I can jump to anything by name.
- A tab, a Dev view or an item number: `:board`, `:prs`, `:142`.
- `:sprints`, `:closed`, `:people`, `:settings`, `:teams`, `:undo`, `:q`. Own server also: `:inbox`, `:sent`, `:everyone`.

## E03-6 Filter what is shown
**Both.** As a user, I want to filter items, so that I see only what matters now.
- `f` filters by person, epic, repository, mine, blocked, late or due within a week, high priority, bugs, followed, no person, no epic and no repository.
- Jira: also by label, when the board has any.
- Another kind narrows the list, the same kind widens it. Picking one again takes it off.
- The active filter is always visible. `f` `e` or `q` shows everything.
- An empty list says that the filter is the reason.

## E03-7 Change several items at once
**Both.** As a planner, I want to select items and change them together, so that planning is quick.
- `v` selects, `q` lets go. The number selected is shown.
- `m w p e i D F x H L` change all of them, and `y Y` copies them.
- One undo takes it all back.
- Items that can't change stay as they are, and the message says how many.

## E03-8 Undo and redo
**Both.** As a user, I want to undo a mistake, so that I dare to work fast.
- `u` undoes my last change in this team, `U` redoes it. It goes back to when I opened Lazyagile.
- A merge, someone leaving a team and work another team has answered can't be undone, nor can anything before it. Lazyagile says so. Jira has more: [[02-jira-connection#E02-12 Know what Jira can't undo|E02-12]].
- If someone changed the same thing since, undo says so and doesn't overwrite it. *(suggested)*

## E03-9 Copy a number
**Both.** As a user, I want to copy an item's number, so that I can paste it in a commit or chat.
- `y` copies the number, `Y` the number and the title. An epic without a number gives its name.
- It works for items, epics, Inbox items and pull requests, also over SSH where the terminal allows it. *(SSH suggested)*

## E03-10 Work in any window size
**Both.** As a user, I want the screens to fit my terminal, so that it also works in a small tmux pane.
- From 110 columns there are panels side by side. Narrower shows one at a time, and `h l` switches.
- The smallest size is 60 by 20. Below that, a message says so.
- Resizing never loses the cursor or typed text.

## E03-11 Fit my theme
**Both.** As a user, I want Lazyagile in my terminal's own colors, so that it looks like the rest.
- It uses only the 16 terminal colors.
- Icons come from a Nerd Font.
- Color or icon is never the only sign of something important. *(suggested)*

## E03-12 Keep my place while others work
**Both.** As a user, I want the cursor to stay on my item when others move things, so that a key never changes the wrong one.
- The cursor follows the item, not the position.

## E03-13 Keep reading without a connection
**Both.** As a user, I want to keep reading when the connection drops, so that I'm not stuck.
- What was loaded stays readable, and the bottom line says there is no connection.
- Every change is refused with a message, and typed text is kept.
- It reconnects by itself and catches up.
