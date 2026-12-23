---
id: OUT
title: "Not in 1.0"
status: draft
date: 2026-12-23
tags: [requirements]
---

# Not in 1.0

What we left out of 1.0, so it doesn't come back by accident.

## Decided against
| What | Why |
|---|---|
| Offline changes | An automatic merge can be wrong. [[0002-online-only\|ADR-0002]] |
| GitHub Projects as the data store | [[0001-own-server-is-the-source-of-truth\|ADR-0001]] |
| Taking in GitHub issues | Lazyagile replaces them. [[0022-inbox-only-between-teams\|ADR-0022]] |
| Suggested fixes for late epics | People would move many items without thinking |
| Labels to manage | We only show the labels from Jira |
| Days off | Too much work for how little it helps |
| Subtasks of subtasks, points on subtasks | [[0008-three-level-hierarchy\|ADR-0008]] |
| A column for blocked items | We mark the card instead |
| Teams made by hand, except with single sign-on | [[0023-own-teams-for-single-sign-on\|ADR-0023]] |
| Access per project inside a team | Make a separate team. [[0010-three-roles\|ADR-0010]] |
| Atlassian teams | [[0024-a-jira-board-is-a-team\|ADR-0024]] |
| Passwords, email, sign-in codes | [[0021-identity-and-teams-from-a-provider\|ADR-0021]] |
| SQLite, NATS | [[0003-single-binary-with-postgres\|ADR-0003]], [[0015-live-updates-through-postgres\|ADR-0015]] |
| Video inside the terminal | [[0011-attachments-on-the-server\|ADR-0011]] |
| Paid features | [[0018-open-source-under-agpl\|ADR-0018]] |
| Performance numbers per person | *(suggested)* We measure the team as a whole |
| Jira Data Center | *(suggested)* It has a different API, and Atlassian is ending it |

## Later
| What | Note |
|---|---|
| Management view across teams, year planning | Every screen leaves room for a level above the team |
| A rule for how old an app may be | Until 1.0, we update app and server together. [[0016-installing-and-updating\|ADR-0016]] |
| Gitea | May work because it shares an interface with Forgejo, but we don't promise it. [[0025-github-gitlab-and-forgejo\|ADR-0025]] |
| Windows without WSL | |
| Import from Jira | When a team moves to its own server |
| Public page of a project | Read-only, with a way to report bugs |
| Time reports | We log time from the start |
| Hosted service | We would run the same server |
| lazygit integration | Part of the original idea, not worked out yet |
