---
title: "The board on screen"
release: "[[v0.1]]"
order: 5
stories:
  - "[[E02-11-hide-what-a-project-doesnt-have|E02-11]]"
  - "[[E09-1-see-the-board|E09-1]]"
  - "[[E09-3-see-subtasks-on-the-board|E09-3]]"
  - "[[E09-6-know-why-the-board-is-empty|E09-6]]"
status: draft
date: 2026-12-24
tags: [design, design-note]
---

# The board on screen

**Result:** I see the whole sprint in Jira's own columns, subtasks included, without keys or numbers that make no sense for this board.

There is no diagram, because this only turns the state into a picture.

## Design
- **Column**: an item is in the column that has its status. Items keep Jira's order. A subtask follows its item if both are in the same column. Otherwise it stands below the other cards, with its item's number.
- **Width**: a column is at least 19 characters wide, and 29 from 110 characters on. The rest is to the side, and the line above names it.
- **`z`** hides or shows subtasks until I quit.
- **No running sprint**: the board says so, and that a sprint is started in Jira. From v0.3 it names our own key. Boards without sprints never show this.
- **Rights**: the app asks once per project what I may do, when the board opens. Without the right to move, assign or order items, those keys are missing from the bottom line and from `?`. If I press one anyway, a message says why.
- **Estimates**: a column shows items and points, for example `5, 9 pts`. Without estimates it only shows items. A board that counts hours shows hours.
- **Empty values**: a card has no line for a date, priority or label that the item doesn't have. That also covers projects that turned them off.

### Interfaces
```rust
struct Card { item: ItemId, parent_card: Option<ItemId> }       // parent_card: its item, if that is in the same column

/// One list of cards per column, in order.
fn cards(board: &OpenBoard, subtasks: bool) -> Vec<Vec<Card>>;
fn column_total(board: &OpenBoard, column: usize) -> Total;      // items, and points or hours
```

## Simpler option
Leave the width to the terminal and wrap the columns. Cards would then jump between rows when the window changes.

## Tests
| Criterion or failure | Test | Level |
|---|---|---|
| Jira's columns, scrolling sideways | 3, 6 and 12 columns in 60, 110 and 160 characters | screen |
| Items and points per column | With points, hours and without estimates. Subtasks aren't counted | unit |
| Everything on a card | A card with everything, and one with nothing | screen |
| Without sprints | Everything that isn't in the backlog | unit |
| Subtasks | Same column, another column, done, and hidden with `z` | unit |
| No sprint is running | Message on a board with sprints, none on one without | screen |
| Missing rights | Each right missing: bottom line, `?` and the message | unit |

## Questions and assumptions
1. **Pull requests on cards** come in v0.5, with the git provider.
2. **Narrow windows:** E03-10 says one panel at a time below 110 characters, but the prototype keeps showing as many columns as fit. Recommended: follow the prototype for the board, and one panel for the other tabs.
