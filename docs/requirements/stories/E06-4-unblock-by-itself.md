---
id: E06-4
title: "Unblock by itself"
epic: "[[06-links-and-blocking]]"
applies_to: Both
release_jira: "[[v0.4]]"
release_own_server: "[[v0.7]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E06-4 Unblock by itself

As a team member, I want the block gone when the work is done, so that nobody waits for nothing.
- When the last blocking item is finished or closed, the block goes and the link becomes "relates to". In Jira too. Once the link has changed, opening the blocker again doesn't bring the block back.
- If Jira refuses, because I may not change links there, the link stays. Lazyagile stops showing the item as blocked and says why the link is still there. *(suggested)*
- Jira: the link changes only when the blocker is finished while someone has Lazyagile open. Older links stay as they are.
- Whoever has the unblocked item sees it under Needs you.
- It works across teams too.
