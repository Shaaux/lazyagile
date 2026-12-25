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
- **Column**: an item is in the column that has its status. Items keep Jira's order.
- **Subtasks**: each is a line on the card of its item, below everything else, with its title and status. Its own status never moves it to another column. `✓` stands for done, and a blocked subtask has the blocked mark in its place.
- **Under the cursor**, a subtask shows its full title, number, person, due date and what blocks it. `j k` go from the item through its subtasks to the next card.
- **Many subtasks**: a card without the cursor shows four, open ones first, and then how many more there are. With the cursor in it, it shows all. If it is taller than the column, it scrolls along, and its last line says how many more there are.
- **Narrow columns**: under 29 characters, only the subtask under the cursor has its status in words, the others have its color. Under 24, a card without the cursor only says how many are done.
- **Long status names** are cut to 40% of the text, but never below 11 characters.
- **Done**: a card there only shows its open subtasks. If they are hidden or there is no room for them, it says how many are done.
- **Subtasks without an item on this board** have a card of their own in the column of their status. If the item exists, its number is on the card.
- **Blocked items** at the top include subtasks, also when they are hidden.
- **Width**: a column is at least 19 characters wide, and 29 from 110 characters on. The rest is to the side, and the line above names it.
- **`z`** hides or shows subtasks until I quit. When they are hidden, the card says how many are done, for example `1 of 3 subtasks`.
- **No running sprint**: the board says so, and that a sprint is started in Jira. From v0.3 it names our own key. Boards without sprints never show this.
- **Rights**: the app asks once per project what I may do, when the board opens. Without the right to move, assign or order items, those keys are missing from the bottom line and from `?`. If I press one anyway, a message says why.
- **Estimates**: a column shows items and points, for example `5, 9 pts`. Without estimates it only shows items. A board that counts hours shows hours.
- **Empty values**: a card has no line for a date, priority or label that the item doesn't have. That also covers projects that turned them off.

### Interfaces
```rust
struct Card { item: ItemId, subtasks: Vec<ItemId> }             // the subtasks to show, in Jira's order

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
| Subtasks on the card of their item | Same status, another status, done, item in Done, and hidden with `z` | unit |
| Subtasks without an item here | No item, and one that isn't on the board | unit |
| Subtasks on screen | Under the cursor, blocked, four and twenty of them, in a wide and a narrow column | screen |
| No sprint is running | Message on a board with sprints, none on one without | screen |
| Missing rights | Each right missing: bottom line, `?` and the message | unit |

## Questions and assumptions
1. **Pull requests on cards** come in v0.5, with the git provider.
2. **Narrow windows:** E03-10 says one panel at a time below 110 characters, but the prototype keeps showing as many columns as fit. Recommended: follow the prototype for the board, and one panel for the other tabs.
