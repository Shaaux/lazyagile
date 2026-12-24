//! Compares whole screens with the ones that were approved before.

use std::time::{Duration, Instant};

use insta::assert_snapshot;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Cell;
use ratatui::layout::Size;
use ratatui::style::Color;
use rules::{Estimate, Group, Item, Priority, Sprints, Text};

use super::draw;
use crate::board::sample::{column, item, me, open, person, status, subtask};
use crate::board::{OpenBoard, sample};
use crate::state::{Connection, Now, State, Window};

fn state(board: Option<OpenBoard>, width: u16, height: u16) -> State {
    let now = Now {
        instant: Instant::now(),
        time: "2026-12-24T12:00:00+01:00[Europe/Amsterdam]"
            .parse()
            .unwrap(),
    };
    let mut state = State::new(now, Size::new(width, height));
    state.connection = Connection::Live {
        checked: state.now.instant,
    };
    state.now.instant += Duration::from_secs(4);
    state.board = board;
    state
}

fn terminal(state: &State) -> Terminal<TestBackend> {
    let backend = TestBackend::new(state.size.width, state.size.height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(state, frame)).unwrap();
    terminal
}

/// The screen with its colors.
fn picture(state: &State) -> String {
    format!("{:#?}", terminal(state).backend().buffer())
}

/// The screen as text.
fn screen(state: &State) -> String {
    terminal(state).backend().to_string()
}

fn titled(item: Item, title: &str) -> Item {
    Item {
        title: Text::clean(title),
        ..item
    }
}

/// Everything a card can have, and a card with nothing.
fn items() -> Vec<Item> {
    let full = Item {
        person: Some(me()),
        priority: Some(Priority {
            name: Text::clean("High"),
        }),
        due: "2026-12-29".parse().ok(),
        estimate: Some(3.0),
        labels: vec![Text::clean("web")],
        blocked: true,
        comments: 2,
        subtasks: vec![rules::ItemId::new("143"), rules::ItemId::new("144")],
        ..titled(item("142", "doing"), "Accept an invite from a link")
    };
    vec![
        titled(item("147", "open"), "Choose a role when inviting"),
        full,
        titled(subtask("143", "142", "doing"), "Check the link"),
        titled(subtask("144", "142", "done"), "Expire links after 7 days"),
        Item {
            person: Some(person("mira", "Mira")),
            priority: Some(Priority {
                name: Text::clean("Urgent"),
            }),
            due: "2026-12-23".parse().ok(),
            estimate: Some(0.5),
            ..titled(item("138", "testing"), "Add teammates by GitHub username")
        },
        Item {
            estimate: Some(5.0),
            blocked: true,
            due: "2026-12-01".parse().ok(),
            ..titled(item("129", "done"), "Roles for a workspace")
        },
    ]
}

fn columns(count: usize) -> OpenBoard {
    let mut open = open(items());
    open.board.columns = (1..=count)
        .map(|number| {
            let name = format!("Step {number}");
            column(&name, vec![status(&name, &name, Group::InProgress)])
        })
        .collect();
    open
}

#[test]
fn a_wide_window() {
    let mut board = open(items());
    board.step_aside(1);

    assert_snapshot!(picture(&state(Some(board), 120, 34)));
}

#[test]
fn the_smallest_window() {
    let mut board = open(items());
    board.step_aside(1);

    assert_snapshot!(picture(&state(Some(board), 60, 20)));
}

#[test]
fn hours_and_no_subtasks() {
    let mut board = open(items());
    board.board.estimate = Estimate::Hours;
    board.show_subtasks(false);

    assert_snapshot!(picture(&state(Some(board), 110, 24)));
}

#[test]
fn a_board_without_sprints_or_estimates() {
    let mut board = open(items());
    board.board.sprints = None;
    board.board.estimate = Estimate::None;

    assert_snapshot!(picture(&state(Some(board), 80, 24)));
}

#[test]
fn no_sprint_is_running() {
    let mut board = open(vec![]);
    board.board.sprints = Some(Sprints::default());

    assert_snapshot!(picture(&state(Some(board), 80, 20)));
}

#[test]
fn many_columns_scroll_to_the_side() {
    let mut board = columns(12);
    board.step_aside(5);

    assert_snapshot!(picture(&state(Some(board), 160, 20)));
}

#[test]
fn long_names_of_hidden_columns_are_cut() {
    let mut board = columns(9);
    for column in &mut board.board.columns {
        column.name = Text::clean("Waiting for somebody else");
    }
    board.step_aside(4);
    let screen = screen(&state(Some(board), 60, 20));

    let line = screen.lines().find(|line| line.contains('«'));
    let expected = "\"  « Waiting for somebody els…  Waiting for somebody els… »  \"";
    assert_eq!(line, Some(expected));
}

#[test]
fn a_long_board_name_keeps_away_from_the_tabs() {
    let mut board = open(items());
    board.board.name = Text::clean(&"Platform ".repeat(20));
    let screen = screen(&state(Some(board), 110, 20));

    let first = screen.lines().next().unwrap();
    assert!(first.contains("6 Dev   Platform Platform"), "{first}");
    assert!(first.ends_with("Platform Pl…  \""), "{first}");
}

#[test]
fn a_column_shows_its_points_when_they_fit() {
    let with_points = |width| {
        let mut board = open(items());
        board.board.columns.truncate(3);
        let screen = screen(&state(Some(board), width, 20));
        screen.matches(" pts").count()
    };

    // The first is three columns of 24. In the second, two get only 23.
    assert_eq!((with_points(74), with_points(73)), (3, 1));
}

#[test]
fn many_cards_scroll_down() {
    let all = (1..=12).map(|id| item(&id.to_string(), "open")).collect();
    let mut board = open(all);
    board.step(6);

    assert_snapshot!(picture(&state(Some(board), 80, 24)));
}

#[test]
fn the_list_of_keys() {
    let mut state = state(Some(open(items())), 60, 20);
    state.windows.push(Window::Keys { top: 2 });
    state.message = Some("x does nothing here. ? shows all keys".into());

    assert_snapshot!(picture(&state));
}

#[test]
fn before_the_board_is_there() {
    let mut state = state(None, 80, 20);
    state.connection = Connection::Connecting;

    assert_snapshot!(picture(&state));
}

#[test]
fn a_window_that_is_too_small() {
    let one_too_narrow = screen(&state(Some(open(items())), 59, 20));
    let one_too_low = screen(&state(Some(open(items())), 60, 19));

    assert!(one_too_narrow.contains("Lazyagile needs 60 by 20."));
    assert!(one_too_narrow.contains("Now 59 by 20."));
    assert!(one_too_low.contains("Now 60 by 19."));
}

#[test]
fn says_how_the_connection_is() {
    let mut state = state(None, 80, 20);
    let now = state.now.instant;
    let seconds = Duration::from_secs;

    for (connection, expected) in [
        (Connection::Connecting, "● connecting to Jira"),
        (
            Connection::Live {
                checked: now.checked_sub(seconds(59)).unwrap(),
            },
            "● Jira, 59s ago",
        ),
        (
            Connection::Live {
                checked: now.checked_sub(seconds(185)).unwrap(),
            },
            "● Jira, 3m ago",
        ),
        (
            Connection::Slowed {
                until: now + seconds(20),
            },
            "● Jira asked us to wait 20s",
        ),
        (Connection::Lost, "● no connection, trying again"),
        (Connection::SignedOut, "● signed out of Jira"),
    ] {
        state.connection = connection;
        assert!(screen(&state).contains(expected), "{expected}");
    }
}

#[test]
fn says_when_the_sprint_ends() {
    for (end, expected) in [
        ("2026-12-20T08:00:00Z", "should have ended 20 Dec"),
        ("2026-12-24T22:59:00Z", "ends today"),
        // Already the next day in Amsterdam.
        ("2026-12-24T23:30:00Z", "ends tomorrow"),
        ("2026-12-26T08:00:00Z", "2 days left, ends 26 Dec"),
    ] {
        let mut board = open(vec![]);
        for sprint in &mut board.board.sprints.as_mut().unwrap().running {
            sprint.end = end.parse().ok();
        }
        let shown = screen(&state(Some(board), 80, 20));
        assert!(shown.contains(expected), "{expected}\n{shown}");
    }
}

#[test]
fn shows_which_key_it_waits_for() {
    let mut state = state(Some(open(items())), 80, 20);
    state.begun = Some("g".into());

    assert!(screen(&state).contains("LA-147  g …"));
}

/// The color of the first cell of a text on the screen.
fn color_of(state: &State, text: &str) -> Color {
    let shown = terminal(state).backend().buffer().clone();
    let width = usize::from(shown.area.width);
    let first = text.chars().next().unwrap().to_string();
    let starts = shown.content.windows(width).position(|cells| {
        let line: String = cells.iter().map(Cell::symbol).collect();
        cells.first().is_some_and(|cell| cell.symbol() == first) && line.starts_with(text)
    });
    shown.content.get(starts.unwrap()).unwrap().fg
}

#[test]
fn a_day_that_comes_close_changes_color() {
    let shown = |due: &str, text: &str| {
        let item = Item {
            due: due.parse().ok(),
            ..item("1", "open")
        };
        color_of(&state(Some(open(vec![item])), 80, 20), text)
    };

    assert_eq!(shown("2026-12-23", "\u{f00ed} due 23 Dec"), Color::Red);
    assert_eq!(shown("2026-12-24", "\u{f00ed} due today"), Color::Yellow);
    assert_eq!(shown("2026-12-27", "\u{f00ed} due 27 Dec"), Color::Yellow);
    assert_eq!(shown("2026-12-28", "\u{f00ed} due 28 Dec"), Color::DarkGray);
}

/// The number of its item is the only sign of where it belongs.
#[test]
fn a_subtask_that_stands_apart_names_its_item_on_the_narrowest_column() {
    let mut board = open(items());
    board.step_aside(1);
    let screen = screen(&state(Some(board), 60, 20));

    let done: Vec<_> = screen
        .lines()
        .filter(|line| line.contains("LA-144"))
        .collect();
    assert_eq!(done.len(), 1);
    assert_eq!(screen.matches("LA-142").count(), 3, "{screen}");
}

#[test]
fn an_estimate_beside_a_long_number_gets_a_line_of_its_own() {
    let long = Item {
        number: Text::clean("PLATFORM-1234"),
        estimate: Some(5.5),
        ..item("1", "open")
    };
    let screen = screen(&state(Some(open(vec![long])), 60, 20));

    assert!(screen.contains("▌ 5.5"), "{screen}");
}

#[test]
fn a_board_without_items_is_empty() {
    let mut board = OpenBoard::new(sample::board(), me(), Instant::now());
    board.numbers_loaded(vec![]);

    let screen = screen(&state(Some(board), 80, 20));

    assert_eq!(screen.matches("empty").count(), 3);
}

/// Without its last digits it would be the number of another item.
#[test]
fn a_long_number_without_an_estimate_leaves_no_empty_line() {
    let long = Item {
        number: Text::clean("PLATFORM-123456"),
        ..item("1", "open")
    };
    let screen = screen(&state(Some(open(vec![long])), 60, 20));

    let number = screen
        .lines()
        .position(|line| line.contains("PLATF…-123456"));
    let title = screen.lines().position(|line| line.contains("Item 1"));
    assert_eq!(title, number.map(|line| line + 1), "{screen}");
}

#[test]
fn a_board_that_is_still_loading_is_not_empty() {
    let board = OpenBoard::new(sample::board(), me(), Instant::now());
    let numbers: Vec<_> = ["1", "2", "3"].map(rules::ItemId::new).into();
    let before = screen(&state(Some(board), 80, 20));
    assert!(before.contains("Loading the board"), "{before}");
    assert!(!before.contains("empty") && !before.contains("to go"));

    let mut board = OpenBoard::new(sample::board(), me(), Instant::now());
    board.numbers_loaded(numbers.clone());
    let mut state = state(Some(board), 80, 20);

    let nothing_yet = screen(&state);
    assert!(nothing_yet.contains("Loading the board, 3 items to go"));
    assert!(!nothing_yet.contains("empty"));

    let mut load = |ids: &[rules::ItemId]| {
        let items = ids.iter().map(|id| item(id.as_str(), "open")).collect();
        state.board.as_mut().unwrap().items_loaded(ids, items);
        screen(&state)
    };
    assert!(load(&numbers[..2]).contains("Loading the board, 1 item to go"));
    let all = load(&numbers[2..]);
    assert!(!all.contains("Loading"));
    assert!(all.contains("empty"));
}

/// The terminal's own text color can be the same as a background of ours.
#[test]
fn text_on_a_color_of_ours_has_a_color_of_ours_too() {
    let mut board = open(items());
    for column in 0..3 {
        let state = state(Some(board), 80, 24);
        let buffer = terminal(&state).backend().buffer().clone();
        let mut colored = buffer.content.iter().filter(|cell| cell.bg != Color::Reset);
        assert!(colored.clone().count() > 80);
        assert!(colored.all(|cell| cell.fg != Color::Reset), "{column}");
        board = state.board.unwrap();
        board.step_aside(1);
    }
}
