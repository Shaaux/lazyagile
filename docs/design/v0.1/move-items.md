---
title: "Move an item"
release: "[[v0.1]]"
order: 4
stories:
  - "[[E02-2-change-jira-from-the-terminal|E02-2]]"
  - "[[E02-4-follow-jiras-workflow|E02-4]]"
  - "[[E02-5-fill-in-what-jira-requires|E02-5]]"
  - "[[E04-7-move-an-item|E04-7]]"
  - "[[E09-2-move-cards|E09-2]]"
status: draft
date: 2026-12-24
tags: [design, design-note]
---

# Move an item

**Result:** I move a card with one key and see it move immediately. Jira gets the change, and if it refuses, the card goes back and I see why.

## Diagrams
*What happens when I move a card to another column?*
![[move-an-item.mmd]]

*What happens to one change until it is saved?*
![[pending-change.mmd]]

## Design
- **`H L`** move to the next column. On a subtask, they change its status to that of the next column, and the subtask stays on the card of its item. In a column with several statuses, the app picks the first one Jira allows.
- **`J K`** change the place in the column. Jira has one order for the whole board, so the app places the item directly before or after its new neighbor. A subtask can't be placed with them yet, and a message says so.
- **`m`** opens a menu with every status, the planned sprints and the backlog. It opens immediately, and Jira's answer then marks what isn't allowed. A subtask only gets statuses, because it stays in its item's sprint.
- **Required fields**: the app asks for those that have no value yet. Jira sometimes only names a field when it refuses, and that field may not belong to the move. The app then reads which fields the item has, saves the answer on the item and tries the move again. If Jira names no field, or one we can't ask for, its message shows and says to fill it in in Jira.
- **Queue**: changes to one item are sent one after another, and so are all changes of place on the board, because each one depends on the order before it. If one is refused, the later ones for that item are taken back too. Assigning the item to me stays, because it belongs to a move that Jira already has.
- **Assigning**: when an item goes from Jira's group To do to In progress and nobody has it, the app adds a second change that makes it mine, also if the answer to the move got lost and a check shows that it arrived. Before sending that, it reads the item again, in case someone else took it.
- **Lost answers**: a change keeps the value from before, such as the old status or sprint, as it was when the change was sent. The next check then shows whether the change arrived. If everything is still as before, the app sends it again, which does no harm: it reads the item first. If something else happened, for example because the item is gone, the change is taken back. The same happens when Jira itself fails three times, and the message then says to try it in Jira.
- **Several saved changes** of the same kind to one item: once a check shows the last one, the earlier ones have arrived too. The same goes for all changes of place.
- **Refusals**: a long reason takes as many lines as it needs above the bottom line, and stays for three seconds even if I type on.
- **Windows that open by themselves**, such as the questions about required fields, wait below the one I am answering.
- **Quitting** waits until everything is saved, and shows how much is left. Pressing the key again quits anyway.

### Interfaces
```rust
enum Change {
    Move { item: ItemId, to: Target, answers: Vec<FieldAnswer> },
    Rank { item: ItemId, next_to: ItemId, side: Side },
    AssignToMe { item: ItemId },
}
enum Target { Column(usize), Status(StatusId), Sprint(SprintId), Backlog }
enum Side { Before, After }
enum Progress { Waiting, Sending, Asking(Text, Vec<Field>), Saved { at: Instant }, Unclear { since: Instant } }
enum Before { Status(StatusId), Order(Vec<ItemId>), Person(Option<Person>), Sprint(Option<SprintId>), Unknown }

impl Jira {
    async fn moves(&self, item: &ItemId) -> Result<Moves, JiraError>;
    async fn workflow(&self, project: &ProjectId, kind: &Kind) -> Result<Workflow, JiraError>;
    async fn save(&self, change: &Change, board: &Board, me: &Person) -> Result<Option<StatusId>, ChangeError>;    // the status a move ended in
}
struct Move { id: MoveId, to: StatusId, fields: Vec<Field> }
struct Moves { status: StatusId, moves: Vec<Move> }              // where the item is now, and where it can go
struct Field { id: FieldId, name: Text, kind: FieldKind, sent_with_move: bool }     // otherwise saved on the item first
struct FieldAnswer { field: Field, value: Value }
enum FieldKind { Line, Paragraph, Number, Date, OneOf(Vec<Choice>), SeveralOf(Vec<Choice>), Person, Assignee, Unsupported }
enum ChangeError { NeedsFields(Text, Vec<Field>), Jira(JiraError) }          // NoConnection and Unexpected make it unclear

// crate rules
struct Workflow { moves: Vec<(Option<StatusId>, StatusId)> }     // None: from every status
/// The status that has to come first, on the shortest way. `None` if there is no way.
fn first_status_on_the_way(workflow: &Workflow, from: StatusId, to: StatusId) -> Option<StatusId>;
```

- A menu key is the first free letter of the status name. Never given out are `j k q`, `n` and the digits for sprints, `b` for the backlog and `a` for the other running sprint in v0.3. A status without a free letter is reached with `j k` and enter.
- The workflow is read once per project and type. If I may not see it, the menu only says "not allowed by Jira".

## When it goes wrong
- **Someone else moved the item first:** the app reads the item together with the allowed moves. If it is already where I wanted it, that counts as saved.
- **The item moved but couldn't be assigned:** it stays moved, and a message says that nobody has it.
- **The app stops after saving a field and before the move:** the field keeps its value, and moving again doesn't ask for it.
- **Jira refuses a new place:** the app puts the card back and shows the reason. Jira can also answer with success and put the refusal inside, so the app reads that answer too.
- **The board isn't sorted by rank in Jira:** `J K` say so and do nothing, because Jira wouldn't show the new order.
- **I leave a question:** the card goes back. My answers are kept until I quit, and fill the question in if I move the item again.

## Simpler option
Ask Jira first and move the card after its answer. Then every move waits for the network, and Q-11 asks for 50 ms.

## Tests
| Criterion or failure | Test | Level |
|---|---|---|
| Saved to Jira | Each kind of change sends the right request | integration |
| Refused | Card goes back, reason shows, a colleague's change stays | integration |
| Menu marks what isn't allowed | With and without the right to see the workflow | unit, integration |
| `first_status_on_the_way` | Direct, two steps, no way, a circle | unit |
| Several statuses in a column | First allowed one, none allowed | unit |
| Required fields | Known in advance. Named only when refusing, on the move and on the item. Not named. Left. Unsupported | integration |
| Assigned to me | Nobody has it, someone took it just before, assigning refused, connection lost in between | integration |
| Cursor moves with the card | `H L J K` | unit |
| Subtask stays on its card | `H L m`, with an item in another column | unit |
| Two quick moves | First refused, both taken back | unit |
| Two quick changes of place | On two items, where the second depends on the first | integration |
| Lost answers | Drop the answer, or make it unreadable, at each request of each kind of change. Then a check where it arrived, didn't, or the item is gone | integration |
| Slow down, signed out | The card stays and the change is sent later | integration |
| Menu keys | Statuses called QA, Next, Backlog and three with the same letters | unit |
| Quitting | With a waiting, a sending and an unclear change | integration |

## Questions and assumptions
1. **When does an item become mine?** The story says "In progress", but a Jira board can have several such columns. Recommended: whenever it leaves Jira's group To do for In progress, whatever the column is called.
2. **Order after `H L`:** the prototype puts the card on top of the new column. In Jira, that would also change its rank, for everyone. Recommended: keep the rank.
3. **Tried on the test site:** Jira names the missing field by id if the request asks for it (`preferFieldAssociatedErrors`). Atlassian may change which errors do that, so without a field only the message shows.
