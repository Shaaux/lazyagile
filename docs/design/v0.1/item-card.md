---
title: "The item card"
release: "[[v0.1]]"
order: 6
stories:
  - "[[E04-2-see-everything-about-an-item|E04-2]]"
status: draft
date: 2026-12-24
tags: [design, design-note]
---

# The item card

**Result:** `enter` shows everything about an item in one window, and `m` moves it from there.

## Diagram
*How does a card open without waiting for Jira?*
![[open-a-card.mmd]]

## Design
- **What the board knows** shows immediately: title, status, person, priority, due date, estimate, epic, labels and subtasks.
- **The rest** is read each time the card opens, and again when a check says that the item changed: description, links, time spent and comments. The app doesn't keep it after closing the card.
- **Description**: is turned into lines with headings, lists, bold and links. A panel or quote gets a bar beside it. For what a terminal can't show, such as a picture, there is a short line in its place.
- **Other fields**: every filled field that Jira lets me edit and that has no line of its own shows below, with the reason it was closed. That is where the answers to Jira's required fields appear.
- **Subtasks**: `j k` go through them and `enter` opens one. `q` goes back to its item. After the last subtask, `j k` scroll, and `gg G` go to the top and the end.
- **An item that leaves the board** stays readable on its open card, but can't change there any more.
- **Keys**: in v0.1 the card shows `m`, `enter` and `q`. Each later release adds its own.

### Interfaces
```rust
impl Jira { async fn details(&self, item: &ItemId, board: &Board) -> Result<Details, JiraError>; }

struct Details { item: Item, description: Vec<DocumentLine>, links: Vec<Link>, spent: Option<Duration>, newest_comment: Option<Comment>, other: Vec<(Text, FieldValue)> }
enum FieldValue { Text(Text), Day(Date), Moment(Timestamp) }
struct DocumentLine { bars: usize, indent: usize, marker: String, pieces: Vec<Piece>, keeps_spaces: bool }  // Piece: a text that is plain, bold, a link or quiet
struct Link { how: Text, number: Text, title: Text }      // how: "blocks", in Jira's words
struct Comment { person: Option<Person>, text: Vec<DocumentLine>, at: Timestamp }
```

## Simpler option
Load the details together with the board. Each page would be much larger, for texts that mostly aren't opened.

## Tests
| Criterion or failure | Test | Level |
|---|---|---|
| Shows everything | An item with everything, and one with nothing | screen |
| Opens immediately | Jira answers late, and the card is already readable | integration |
| Description | Every kind of text Jira has, also one we don't know | unit |
| Answers to required fields | A closing reason, a field of our own, and an empty one | integration |
| No line for branches | v0.1 never shows one | screen |
| Changes from the card | `m` on an item and on a subtask | unit |
| Item is gone, no answer | As in the diagram | integration |

## Questions and assumptions
1. **"I can make every change from the card"** means moving it in v0.1. The other changes come in v0.2 with their own stories.
