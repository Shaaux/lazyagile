---
title: "Load the board and keep it current"
release: "[[v0.1]]"
order: 3
stories:
  - "[[E02-1-see-the-board-as-it-is-in-jira|E02-1]]"
  - "[[E02-3-see-what-others-change|E02-3]]"
  - "[[E03-12-keep-my-place-while-others-work|E03-12]]"
  - "[[E03-13-keep-reading-without-a-connection|E03-13]]"
status: draft
date: 2026-12-24
tags: [design, design-note]
---

# Load the board and keep it current

**Result:** the board shows what is in Jira, follows what others change, and stays readable without a connection.

## Diagrams
*Which requests bring the board on screen?*
![[load-the-board.mmd]]

*How does the app notice what others changed?*
![[check-for-changes.mmd]]

*What can I do when the connection changes?*
![[connection.mmd]]

## Design
- **Loading**: the app first asks for the bare numbers of everything on the board, and then for the items themselves. A backlog of thousands of items therefore costs one or two short requests. The backlog itself follows in v0.3, with its tab.
- **Without sprints**, Jira's list includes the backlog, and on a team-managed board epics too. The app leaves both out. It also adds the board's own filter for old items to its question.
- **Checking**: starts when the numbers are there, and reads them in the same way. They show what was added, deleted, moved away or put in another order. The changed items show the rest.
- **Subtasks**: Jira leaves them out of the numbers of a sprint on a team-managed board. The app then asks for those that an item lists, and searches the whole site for subtasks that changed. A subtask only disappears when its item no longer lists it.
- **Cursor**: remembers an item instead of a position. If that item disappears, the cursor goes to the item that took its place, or else to the last one.
- **Connection**: a request without an answer means there is no connection. The app tries again after 10 seconds, then waits longer each time, up to a minute. Then it loads what is missing, or checks if everything was loaded.

### Interfaces
```rust
impl Jira {
    async fn item_ids(&self, board: &Board) -> Result<Vec<ItemId>, JiraError>;
    async fn items(&self, ids: &[ItemId], board: &Board) -> Result<Vec<Item>, JiraError>;    // up to 100
    async fn check(&self, board: &Board, known: &HashSet<ItemId>, changed_by_me: &[ItemId], minutes_back: u32) -> Result<Checked, JiraError>;
}
struct Checked { started: Instant, sprints: Option<Sprints>, order: Vec<ItemId>, items: Vec<Item>, gone: Vec<ItemId> }

enum Connection { Connecting, Live { checked: Instant }, Slowed { until: Instant }, Lost { until: Instant }, SignedOut }
struct Cursor { item: Option<ItemId>, position: usize }
```

- `minutes_back` goes back to the start of the last check that was used, or of loading, plus one. After ten minutes without a connection, it is therefore eleven or more. It counts back from now, because Jira searches in the time zone of my account and only to the minute.
- `changed_by_me` are the items with a change that is saved or unclear. The app reads those directly, and asks Jira to bring its search up to date for them. Those that Jira no longer gives are `gone`.
- `known` includes the items that are still loading, so a check doesn't ask for them again.
- An item only replaces a saved one if its `updated` isn't older.
- The bottom line shows `Jira, 4s ago`, `Jira asked us to wait 20s` or `no connection, trying again`.

## When it goes wrong
- **Loading stops halfway:** what arrived stays, and the app asks again for the items that are missing. Until then, a line says that the board is still loading.
- **The sprint ends while I look at it:** the check finds another running sprint and loads it, with what changed there, or shows that none is running.
- **I change something without a connection:** the app refuses with a message. An open question keeps its text.

## Simpler option
Load the whole board again every 10 seconds. For a board of 1,000 items that is ten large requests each time, and Jira limits how many we may send.

## Tests
| Criterion or failure | Test | Level |
|---|---|---|
| Shows everything on the board | 250 items, with and without sprints. Backlog and epics left out, also in the check after it | integration |
| Types, priorities and labels from Jira | Item with a type and priority of its own | integration |
| Subtasks stay | Numbers without subtasks, then a check | integration |
| A check while loading | Nothing is asked for twice | integration |
| Others' changes appear | Changed, added, deleted, moved away, new order | integration |
| Within 15 seconds | Test clock: the next check starts 10 s after the last | unit |
| Catches up | Three failed checks and then a good one, and a change made while loading | integration |
| Shows how long ago | Bottom line for each connection state | unit |
| Waits when asked | Jira asks for 20 s, and nothing is sent before that | integration |
| Cursor stays on the item | Item moves up, to another column, or disappears | unit |
| Readable without a connection | Drop it, scroll, open a card, try a move, reconnect | integration |
| An old answer can't undo a new one | Answers in the wrong order | unit |

## Questions and assumptions
1. **Tried on the test site:** one answer holds up to 5,000 bare numbers, in the order of the board. A new rank shows after 0 to 2.3 seconds, and at once if the app asks Jira to bring its search up to date for that item. Jira can leave out epics itself, with `hierarchyLevel < 1`.
2. **With several running sprints**, v0.1 shows the one that started first. Switching comes in v0.3 (E02-8).
3. **Not tried:** whether the numbers include items in a status without a column. If they do, the app leaves those out, as Jira's own board does.
4. **Not tried:** what Jira gives as the backlog of a company-managed board that only has a Backlog column. The app expects a refusal there. If Jira gives the items of that column instead, the app would wrongly leave them out.
5. **Not tried:** whether Jira applies the board's filter for old items to its list by itself. The app adds it either way, which does no harm.
