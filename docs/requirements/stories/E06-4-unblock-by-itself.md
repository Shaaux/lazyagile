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

As a team member, I want items to unblock automatically, so that nobody keeps waiting for finished work.
- When the last blocking item is finished or closed, the item is unblocked and the link becomes "relates to", also in Jira. After that, reopening the blocker doesn't block the item again.
- If Jira refuses because I can't change links there, the link stays. Lazyagile stops showing the item as blocked and explains why the link is still there. *(suggested)*
- Jira: the link only changes if someone who can see and link both items has Lazyagile open when the blocker is finished. Older links stay as they are.
- The person assigned to the unblocked item sees it under Needs you.
- This also works across teams.
