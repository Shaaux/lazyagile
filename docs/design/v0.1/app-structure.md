---
title: "App structure"
release: "[[v0.1]]"
order: 1
stories: []
status: draft
date: 2026-12-24
tags: [design, design-note]
---

# App structure

**Result:** the frame that the other v0.1 designs build on: the state, its messages and the types for a board. It belongs to no single story.

## Diagram
*What does the app know while a board is open?*
![[state-and-types.mmd]]

## Design
- **Two crates.** `rules` holds the types below and the rules, without screen, network or clock. `lazyagile` is the app. The server and the git connections get their own crates in the releases that need them.
- **State** is the only place that changes. `update` takes one message and returns the tasks to start. It never waits.
- **Screens** draw the state and change nothing.
- **Tasks** run on tokio and answer with one or more messages.
- **`Jira`** is the connection, as a struct. When our own server arrives in v0.6, its functions become the interface that both connections share.

### What is shown
`saved` and `order` hold what Jira last sent. `pending` holds my own changes. The screen shows the first two with `pending` applied on top.
- Taking a change back means removing it from `pending`.
- After saving, a change stays in `pending` until a check shows it, or for a minute at most. Jira's search can lag behind, and this way an old answer can't make a card jump back.
- The same check settles a change whose answer got lost, see [[move-items]].

### Interfaces
```rust
// crate rules
struct ItemId(String);        // Jira's own id. It stays the same if the number changes
struct Text(String);          // text from others, without control characters

struct Board {
    id: BoardId, name: Text, columns: Vec<Column>, estimate: Estimate,
    flag_field: Option<FieldId>,  // the field that marks an item as blocked
    sprint_field: Option<FieldId>,    // the field that holds the sprint of an item
    filter_jql: Option<String>,   // what a board without sprints shows, as a search in Jira's words
    sprints: Option<Sprints>, backlog: bool, order_can_change: bool,
}
struct Column { name: Text, statuses: Vec<Status> }
struct Status { id: StatusId, name: Text, group: Group }
enum Group { ToDo, InProgress, Done }          // Jira gives every status one of these
enum Estimate { None, Points(FieldId), Hours }     // Jira keeps points in a field that differs per site
struct Sprints { running: Vec<Sprint>, planned: Vec<Sprint> }
struct Rights { move_items: bool, assign: bool, order: bool }

struct Item {
    id: ItemId, number: Text, title: Text, kind: Kind, project: ProjectId, status: StatusId,
    person: Option<Person>, parent: Option<Parent>, sprint: Option<SprintId>, subtasks: Vec<ItemId>,
    priority: Option<Priority>, due: Option<Date>, estimate: Option<f64>, labels: Vec<Text>,
    blocked: bool, comments: u32, updated: Timestamp,
}

// crate lazyagile
struct OpenBoard { board: Board, rights: HashMap<ProjectId, Rights>, order: Vec<ItemId>, saved: HashMap<ItemId, Item>, pending: Vec<Pending>, cursor: Cursor, up_to_date_since: Instant }
struct Pending { change: Change, before: Before, progress: Progress }      // see move-items

fn update(state: &mut State, message: Message) -> Vec<Task>;
fn draw(state: &State, frame: &mut Frame);
fn shown(board: &OpenBoard, id: &ItemId) -> Option<Item>;

enum JiraError { NoConnection, SignedOut, NotAllowed(Text), Refused(Text), NotFound, SlowDown(Duration), Unexpected }
```

- `Text` can only be made by the function that removes control characters, so uncleaned text doesn't compile (Q-8).
- Every message from a task names its board. After switching boards, late answers for the old one are ignored.
- Every request has a limit of 10 seconds.

## When it goes wrong
- **The app crashes:** a guard gives the terminal back, and a message says where to report it (Q-16).
- **Jira answers something we can't read:** `Unexpected`. The app shows a message and keeps what it had.

## Simpler option
Change the item directly and keep a copy for undoing it. When a check arrives while a change is being saved, the copy is outdated, and taking the change back would undo a colleague's work.

## Tests
| What must hold | Test | Level |
|---|---|---|
| A pending change survives a check | Check with the old item while a move is pending | unit |
| A saved change stays until Jira shows it | Two old answers and then a new one, for a move, a new place and a sprint. No new one within a minute | unit |
| Taking back keeps others' changes | Check with a new title, then refuse the move | unit |
| Late answers are ignored | Answer for board A after opening B | unit |
| Control characters are gone | Escape codes in a title, name, comment and error text | unit |
| The terminal works after a crash | Crash on purpose in a running app | end to end |
