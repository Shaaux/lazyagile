use std::time::Duration;

use jiff::Timestamp;
use ratatui::crossterm::event::KeyCode;
use rules::{Item, ItemId, ProjectId, Rights, StatusId, Text};

use super::tests::{answer, get, message, press, sign_in, state, type_keys, wait};
use super::*;
use crate::board::Checked;
use crate::board::sample::{item, open, subtask};
use crate::document::{DocumentLine, Look, Piece};
use crate::jira::{Details, JiraError};
use crate::screen::CardLayout;

fn signed_in(items: Vec<Item>) -> State {
    let mut state = state();
    sign_in(&mut state, Ok(()));
    state.windows.clear();
    let mut open = open(items);
    let all = Rights {
        move_items: true,
        assign: true,
        order: true,
    };
    open.rights.insert(ProjectId::new("LA"), all);
    state.board = Some(open);
    state
}

fn with_subtasks() -> State {
    let parent = Item {
        subtasks: ["2", "3", "9"].map(ItemId::new).to_vec(),
        ..item("1", "open")
    };
    let subtasks = ["2", "3"].map(|id| subtask(id, "1", "open"));
    let mut items = vec![parent];
    items.extend(subtasks);
    signed_in(items)
}

fn details(item: Item, lines: usize) -> Details {
    let line = DocumentLine {
        pieces: vec![Piece::new("text", Look::Plain)],
        ..DocumentLine::default()
    };
    Details {
        item,
        description: vec![line; lines],
        links: vec![],
        spent: None,
        newest_comment: None,
        other: vec![],
    }
}

fn question(id: &str) -> Question {
    Question::ItemDetails(ItemId::new(id))
}

fn load(state: &mut State, details: Details) -> Vec<Task> {
    let question = Question::ItemDetails(details.item.id.clone());
    let details = Answer::ItemDetails(Box::new(details));
    answer(state, question, Ok(details))
}

fn card(state: &State) -> &ItemCard {
    match state.windows.last() {
        Some(Window::Card(card)) => card,
        other => panic!("{other:?}"),
    }
}

fn layout(state: &State) -> CardLayout {
    crate::screen::layout_of_card(state, card(state))
}

fn selected(state: &State) -> Option<&str> {
    card(state).selected_subtask.as_ref().map(ItemId::as_str)
}

fn open_cards(state: &State) -> usize {
    state.windows.len()
}

#[test]
fn opens_with_what_the_board_knows_and_asks_for_the_rest() {
    let mut state = signed_in(vec![item("1", "open")]);

    let tasks = press(&mut state, KeyCode::Enter);

    assert!(tasks.contains(&Task::Ask(question("1"))), "{tasks:?}");
    assert_eq!(card(&state).item, item("1", "open"));
    assert_eq!(card(&state).details, None);
    load(&mut state, details(item("1", "open"), 1));
    assert_eq!(card(&state).details, Some(details(item("1", "open"), 1)));
    assert!(!wait(&mut state, 1).contains(&Task::Ask(question("1"))));
    type_keys(&mut state, "q");
    assert_eq!(state.place(), Place::Board);
}

#[test]
fn says_so_when_there_is_no_card_under_the_cursor() {
    let mut state = signed_in(vec![]);

    press(&mut state, KeyCode::Enter);

    assert_eq!(state.windows, []);
    assert_eq!(message(&state), "There is no card here");
}

#[test]
fn reads_the_rest_again_when_the_item_changed() {
    let mut state = signed_in(vec![item("1", "open")]);
    press(&mut state, KeyCode::Enter);
    load(&mut state, details(item("1", "open"), 1));

    let changed = Item {
        updated: Timestamp::from_second(60).unwrap(),
        title: Text::clean("New title"),
        ..item("1", "done")
    };
    let open = state.board.as_mut().unwrap();
    open.items_loaded(&[], vec![changed.clone()]);

    let tasks = wait(&mut state, 0);
    assert!(tasks.contains(&Task::Ask(question("1"))), "{tasks:?}");
    assert_eq!(state.item_on(card(&state)).title.as_str(), "New title");
    assert!(card(&state).details.is_some());
    load(&mut state, details(changed, 2));
    assert!(!wait(&mut state, 1).contains(&Task::Ask(question("1"))));
}

#[test]
fn reads_again_when_a_check_was_faster_than_the_details() {
    let mut state = signed_in(vec![item("1", "open")]);
    press(&mut state, KeyCode::Enter);
    let changed = Item {
        updated: Timestamp::from_second(60).unwrap(),
        ..item("1", "open")
    };
    let open = state.board.as_mut().unwrap();
    open.items_loaded(&[], vec![changed]);

    let tasks = load(&mut state, details(item("1", "open"), 1));

    assert!(tasks.contains(&Task::Ask(question("1"))), "{tasks:?}");
}

#[test]
fn newer_details_also_reach_the_board() {
    let mut state = signed_in(vec![item("1", "open")]);
    press(&mut state, KeyCode::Enter);
    let changed = Item {
        updated: Timestamp::from_second(60).unwrap(),
        ..item("1", "done")
    };

    load(&mut state, details(changed.clone(), 1));

    let shown = state.board.as_ref().unwrap().shown(&changed.id);
    assert_eq!(shown, Some(changed));
}

#[test]
fn details_of_another_item_leave_the_card_alone() {
    let mut state = with_subtasks();
    press(&mut state, KeyCode::Enter);
    type_keys(&mut state, "j");
    press(&mut state, KeyCode::Enter);
    type_keys(&mut state, "q");

    load(&mut state, details(subtask("2", "1", "open"), 1));

    assert_eq!(card(&state).details, None);
}

#[test]
fn walks_through_subtasks_and_back() {
    let mut state = with_subtasks();
    press(&mut state, KeyCode::Enter);
    press(&mut state, KeyCode::Enter);
    assert_eq!(message(&state), "Select a subtask first, with j");

    type_keys(&mut state, "k");
    assert_eq!(selected(&state), None);
    type_keys(&mut state, "jj");
    assert_eq!(selected(&state), Some("3"));
    type_keys(&mut state, "k");
    assert_eq!(selected(&state), Some("2"));
    let tasks = press(&mut state, KeyCode::Enter);

    assert!(tasks.contains(&Task::Ask(question("2"))), "{tasks:?}");
    assert_eq!(card(&state).item.id, ItemId::new("2"));
    type_keys(&mut state, "q");
    assert_eq!(card(&state).item.id, ItemId::new("1"));
    assert_eq!(selected(&state), Some("2"));
    type_keys(&mut state, "jj");
    press(&mut state, KeyCode::Enter);
    assert_eq!(message(&state), "This subtask is still loading");
    assert_eq!(open_cards(&state), 1);
}

#[test]
fn j_and_k_scroll_past_the_subtasks_and_return_to_them() {
    let mut state = with_subtasks();
    press(&mut state, KeyCode::Enter);
    let first = state.item_on(card(&state));
    load(&mut state, details(first, 100));
    let last_top = layout(&state).last_top;

    type_keys(&mut state, "jjj");
    assert_eq!((selected(&state), card(&state).top), (Some("9"), 0));
    type_keys(&mut state, "j");
    assert_eq!((selected(&state), card(&state).top), (Some("9"), 1));
    type_keys(&mut state, "G");
    assert_eq!(card(&state).top, last_top);
    type_keys(&mut state, "j");
    assert_eq!(card(&state).top, last_top);
    type_keys(&mut state, "k");
    assert_eq!(
        (selected(&state), card(&state).top),
        (Some("9"), last_top - 1)
    );
    for _ in 0..last_top {
        if selected(&state) == Some("9") {
            type_keys(&mut state, "k");
        }
    }
    let row_of_third = layout(&state).selected_row.unwrap() + 1;
    assert_eq!(selected(&state), Some("3"));
    assert_eq!(card(&state).top, row_of_third - 1);
    type_keys(&mut state, "gg");
    assert_eq!(card(&state).top, 0);
}

#[test]
fn a_selected_subtask_below_the_window_scrolls_into_view() {
    let ids: Vec<_> = (2..40).map(|id| id.to_string()).collect();
    let parent = Item {
        subtasks: ids.iter().map(ItemId::new).collect(),
        ..item("1", "open")
    };
    let mut state = signed_in(vec![parent]);
    press(&mut state, KeyCode::Enter);

    for _ in &ids {
        type_keys(&mut state, "j");
    }

    let shown = layout(&state);
    assert_eq!(selected(&state), ids.last().map(String::as_str));
    let row = shown.selected_row.unwrap();
    assert_eq!(card(&state).top, row + 1 - shown.room);
    for _ in 1..ids.len() {
        type_keys(&mut state, "k");
    }
    let shown = layout(&state);
    assert_eq!(selected(&state), Some("2"));
    assert_eq!(Some(card(&state).top), shown.selected_row);
}

#[test]
fn a_selected_subtask_stays_selected_when_others_go() {
    let mut state = with_subtasks();
    press(&mut state, KeyCode::Enter);
    type_keys(&mut state, "jj");
    let refresh = |state: &mut State, seconds, subtasks: &[&str]| {
        let parent = Item {
            subtasks: subtasks.iter().map(|id| ItemId::new(*id)).collect(),
            updated: Timestamp::from_second(seconds).unwrap(),
            ..item("1", "open")
        };
        let open = state.board.as_mut().unwrap();
        open.items_loaded(&[], vec![parent]);
        wait(state, 0);
    };

    refresh(&mut state, 1, &["3", "9"]);
    assert_eq!(selected(&state), Some("3"));
    let first_row = layout(&state).selected_row;
    refresh(&mut state, 2, &["2", "9"]);
    assert_eq!(layout(&state).selected_row, None);
    type_keys(&mut state, "j");

    assert_eq!(selected(&state), Some("2"));
    assert_eq!(layout(&state).selected_row, first_row);
}

#[test]
fn a_very_small_window_survives_every_key() {
    let mut state = with_subtasks();
    press(&mut state, KeyCode::Enter);
    get(&mut state, Message::Resize(Size::new(20, 3)));

    type_keys(&mut state, "jjjkkGgg");

    assert_eq!(open_cards(&state), 1);
}

#[test]
fn a_shorter_text_does_not_leave_an_empty_window() {
    let mut state = signed_in(vec![item("1", "open")]);
    press(&mut state, KeyCode::Enter);
    load(&mut state, details(item("1", "open"), 100));
    type_keys(&mut state, "G");
    assert!(card(&state).top > 0);

    load(&mut state, details(item("1", "open"), 1));

    assert_eq!(card(&state).top, 0);
}

#[test]
fn m_moves_the_item_on_the_card() {
    let mut state = with_subtasks();
    let moved = |state: &mut State| {
        type_keys(state, "m");
        match state.windows.last() {
            Some(Window::Move(menu)) => menu.item.id.as_str().to_owned(),
            other => panic!("{other:?}"),
        }
    };
    press(&mut state, KeyCode::Enter);
    assert_eq!(moved(&mut state), "1");
    type_keys(&mut state, "q");
    type_keys(&mut state, "j");
    press(&mut state, KeyCode::Enter);
    assert_eq!(moved(&mut state), "2");
    type_keys(&mut state, "j");
    let tasks = press(&mut state, KeyCode::Enter);

    let saves = tasks.iter().filter(|task| matches!(task, Task::Save(..)));
    assert_eq!(saves.count(), 1, "{tasks:?}");
    assert_eq!(card(&state).item.id, ItemId::new("2"));
    assert_ne!(state.item_on(card(&state)).status, StatusId::new("open"));
}

#[test]
fn the_bottom_line_goes_by_the_rights_for_the_item_on_the_card() {
    let elsewhere = Item {
        project: ProjectId::new("OPS"),
        ..item("2", "open")
    };
    let parent = Item {
        subtasks: vec![elsewhere.id.clone()],
        ..item("1", "open")
    };
    let mut state = signed_in(vec![parent, elsewhere]);
    let none = Rights {
        move_items: false,
        assign: false,
        order: false,
    };
    let open = state.board.as_mut().unwrap();
    open.rights.insert(ProjectId::new("OPS"), none);
    let may_move = |state: &State| {
        let mut entries = crate::keys::KEYS.iter();
        let entry = entries.find(|entry| entry.place == Place::Card && entry.needs.is_some());
        state.may_use(entry.unwrap())
    };

    press(&mut state, KeyCode::Enter);
    assert!(may_move(&state));
    type_keys(&mut state, "j");
    press(&mut state, KeyCode::Enter);
    assert!(!may_move(&state));

    let only_order = Rights {
        move_items: false,
        assign: false,
        order: true,
    };
    let open = state.board.as_mut().unwrap();
    open.rights.insert(ProjectId::new("OPS"), only_order);
    assert!(may_move(&state));
}

#[test]
fn a_card_closes_when_its_item_is_gone() {
    let mut state = with_subtasks();
    press(&mut state, KeyCode::Enter);
    type_keys(&mut state, "j");
    press(&mut state, KeyCode::Enter);

    answer(&mut state, question("2"), Err(JiraError::NotFound));

    assert_eq!(card(&state).item.id, ItemId::new("1"));
    assert!(message(&state).starts_with("This item is gone from Jira"));
}

#[test]
fn asks_again_after_the_connection_was_lost() {
    let mut state = signed_in(vec![item("1", "open")]);
    press(&mut state, KeyCode::Enter);

    answer(&mut state, question("1"), Err(JiraError::NoConnection));

    assert_eq!(card(&state).details, None);
    let asked = (0..90).any(|_| {
        wait(&mut state, 1)
            .iter()
            .any(|task| *task == Task::Ask(question("1")))
    });
    assert!(asked);
}

#[test]
fn j_scrolls_when_the_subtasks_are_above_the_window() {
    let mut state = with_subtasks();
    press(&mut state, KeyCode::Enter);
    let first = state.item_on(card(&state));
    load(&mut state, details(first, 100));

    type_keys(&mut state, "Gkkj");

    assert_eq!(card(&state).top, layout(&state).last_top - 1);
    assert_eq!(selected(&state), None);
}

#[test]
fn an_item_that_left_the_board_stays_readable_and_cannot_move() {
    let mut state = with_subtasks();
    press(&mut state, KeyCode::Enter);
    let renamed = Item {
        title: Text::clean("New title"),
        updated: Timestamp::from_second(60).unwrap(),
        ..state.item_on(card(&state))
    };
    let open = state.board.as_mut().unwrap();
    open.items_loaded(&[], vec![renamed.clone()]);
    wait(&mut state, 0);
    let checked = Checked {
        started: state.now.instant + Duration::from_secs(9),
        sprints: None,
        order: vec![],
        items: vec![],
        gone: vec![],
    };
    super::changes::apply_check(&mut state, checked);
    let open = state.board.as_ref().unwrap();
    assert_eq!(open.last_from_jira(&renamed.id), None);

    type_keys(&mut state, "m");

    assert_eq!(state.item_on(card(&state)), renamed);
    assert!(message(&state).contains("isn't on the board any more"));
    wait(&mut state, 1);
    type_keys(&mut state, "j");
    press(&mut state, KeyCode::Enter);
    assert_eq!(card(&state).item, subtask("2", "1", "open"));
}
