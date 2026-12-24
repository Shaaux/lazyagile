---
title: "Keys, tabs and windows"
release: "[[v0.1]]"
order: 7
stories:
  - "[[E03-1-move-with-vim-keys|E03-1]]"
  - "[[E03-2-switch-between-tabs|E03-2]]"
  - "[[E03-3-see-which-keys-work|E03-3]]"
  - "[[E03-10-work-in-any-window-size|E03-10]]"
  - "[[E03-11-fit-my-theme|E03-11]]"
status: draft
date: 2026-12-24
tags: [design, design-note]
---

# Keys, tabs and windows

**Result:** vim keys work the same everywhere, the screen shows which ones do something, and the app fits any terminal from 60 by 20.

## Diagram
*What does a key press do?*
![[key-press.mmd]]

## Design
- **One list of keys** decides what a key does, what the bottom line shows and what `?` lists. The help can therefore never disagree with the app.
- **Windows** lie on top of each other: a card, a menu, a question. The top one gets the key first. `q` and `esc` close it, or only `esc` in a text field.
- **Menus** bring their own letters, because those come from Jira's statuses. The menu itself shows them, and `?` only names the menu.
- **Two keys**, such as `gg` and `gt`: the second key can take as long as it likes. Any other key ends the wait and does its own work.
- **Text fields** have keys of their own: `enter`, `esc`, the arrows, Home, End, Delete and Backspace. Every other key is text. Pasting puts everything on one line.
- **Size**: the app draws from the state for the size it gets, so resizing loses nothing. Below 60 by 20 there is only a message.
- **Colors**: screens ask for a role, such as `Focus` or `Blocked`, and one table gives it one of the terminal's 16 colors. Every icon has a word or a number beside it.

### Interfaces
```rust
struct Key { keys: &'static str, action: Action, place: Place, help: &'static str, main: bool, needs: Option<fn(&Rights) -> bool> }
const KEYS: &[Key];
enum Place { Everywhere, Lists, Board, Card, Menu, Text }

enum Tab { Home, Board, Backlog, Epics, Issues, Dev }
fn find(keys: &str, place: Place, rights: &Rights) -> Found;
enum Found { Action(Action), Begin, Text(char), NotAllowed(Right), Nothing }
enum Right { Move, Assign, Order }

enum Role { Text, Quiet, Focus, InProgress, Review, Done, Blocked }
fn color(role: Role) -> Color;
```

## Simpler option
Let each screen handle its own keys. The bottom line and `?` would then have to be kept up to date by hand.

## Tests
| Criterion or failure | Test | Level |
|---|---|---|
| Every key in every place | It acts, or a message shows | unit |
| No key twice in one place | Go through `KEYS` | unit |
| Bottom line | As many as fit in 60, 80 and 120 characters | screen |
| `?` shows all | Every entry of `KEYS` is on it | unit |
| Text fields | Each editing key, also in letters of two cells | unit |
| Sizes | 59 by 20, 60 by 20, 109, 110 and 200 wide | screen |
| Resizing | With a cursor far down and half a word typed | unit |
| Only 16 colors, no color alone | Go through `Role`. Every screen without color | unit, screen |

## Questions and assumptions
1. **Tabs that aren't built yet.** In v0.1 only Board has something to show. Recommended: all six tabs are in the top line, the other five in gray, and their key says which release brings them. The numbers then stay the same, and the counts beside Home and Issues follow with those tabs.
2. **Quitting.** `:q` is part of the commands in v0.2. Recommended: `ctrl-c` quits from v0.1 on, and stays.
