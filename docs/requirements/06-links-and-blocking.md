---
id: E06
title: "Links and blocking"
status: draft
applies_to: [Both]
date: 2026-12-23
tags: [requirements, epic]
---

# E06 Links and blocking

What belongs together, and what is waiting.

## E06-1 Link items
**Both.** As a team member, I want to link items, so that I see what belongs together.
- `B` links: blocks, blocked by, relates to, duplicates, clones. On Jira also the site's own.
- The link shows on both items, and `enter` opens the other one.
- The same menu takes a link away.
- The other item can be in another team.

## E06-2 Block by another item
**Both.** As a team member, I want to say what my item waits for, so that everyone sees why it stands still.
- A blocked item is marked red everywhere, with the item it waits for. It keeps its column. Only an unfinished item blocks, whatever the link says.
- An item can wait for several.
- An item can't wait for itself, or for something that waits for it.
- The board shows how many are blocked.

## E06-3 Block for a reason
**Both.** As a team member, I want to type a reason, because not everything that blocks is an item.
- The reason shows on the card.
- Jira: it becomes a flag plus a comment, as Jira does it.

## E06-4 Unblock by itself
**Both.** As a team member, I want the block gone when the work is done, so that nobody waits for nothing.
- When the last blocking item is finished or closed, the block goes and the link becomes "relates to". In Jira too. Once the link has changed, opening the blocker again doesn't bring the block back.
- If Jira refuses, because I may not change links there, the link stays. Lazyagile stops showing the item as blocked and says why the link is still there. *(suggested)*
- Jira: the link changes only when the blocker is finished while someone has Lazyagile open. Older links stay as they are.
- Whoever has the unblocked item sees it under Needs you.
- It works across teams too.
