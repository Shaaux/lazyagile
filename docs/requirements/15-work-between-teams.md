---
id: E15
title: "Work between teams"
status: draft
applies_to: [Both, Own server]
date: 2026-12-23
tags: [requirements, epic]
---

# E15 Work between teams

Only on our own server, except the list of bugs (E15-6). See [[0022-inbox-only-between-teams|ADR-0022]].

## E15-1 Send work to another team
**Own server.** As a team member, I want to send an item to the right team, so that it isn't lost.
- `m` then `t` sends any unfinished story, task or bug, with its subtasks.
- Our epic keeps counting it, and what waits for it stays blocked.
- It can be undone until they answer.

## E15-2 Follow what we sent
**Own server.** As a sender, I want to see what happened to it, so that I don't have to ask.
- Sent shows what is waiting and what is taken.
- `x` takes one back until a team has taken it, also when it was sent on. A taken one it only removes from the list.
- Work that is sent on stays in our Sent, with where it is and the answer.

## E15-3 Decide on work from others
**Own server.** As a team, we want an Inbox with only work from other teams, so that every request gets an answer.
- `enter` opens it, with where it can go. `m` takes it into the sprint or the backlog, or sends it on.
- Priority and epic can be set first. Name and description stay locked until it is taken.
- Once taken it gets our own number, and keeps the old one.

## E15-4 Deny work
**Own server.** As a team, we want to deny a request with a reason, so that the sender knows why.
- `x` needs a reason, and it goes back to the sender's Inbox.
- The sender takes it back, sends it again with a comment, or closes it.
- Work that was sent on goes back to the team that sent it on. That team takes it, sends it on again or denies it. Only the first sender can close it.

## E15-5 Share the conversation
**Own server.** As a sender, I want one list of comments with the other team, so that we talk in one place.
- All teams it went through see the same comments and the history of who sent, took or denied it.

## E15-6 See all bugs
**Both.** As a team, we want our bugs in one place, so that we see how we are doing.
- The Issues tab lists open bugs with where they are planned, and those fixed this sprint.
- On Jira the tab shows only this.
