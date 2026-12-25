use std::collections::HashMap;
use std::time::{Duration, Instant};

use insta::assert_snapshot;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Cell;
use ratatui::style::Color;
use rules::{
    Board, BoardId, Estimate, FieldId, Group, Item, ItemId, KindId, Priority, ProjectId, Rights,
    Sprints, StatusId, Text, Workflow,
};

use super::draw;
use super::item_card::hours_and_minutes;
use crate::account::{Account, Token};
use crate::board::OpenBoard;
use crate::board::sample::{
    board as sample_board, column, item, me, open, person, status, subtask,
};
use crate::change::{Change, Choice, Field, FieldKind};
use crate::document::{DocumentLine, Look, Piece};
use crate::jira::{Address, BoardName, Comment, Details, FieldValue, JiraError, Link};
use crate::state::{
    AfterSaving, BoardList, Connection, FieldQuestion, Form, Input, ItemCard, Menu, Message,
    Question, SignIn, State, Step, Window, sample, update,
};
use crate::text_field::TextField;

fn state(board: Option<OpenBoard>, width: u16, height: u16) -> State {
    let mut state = sample::state(width, height);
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

fn picture(state: &State) -> String {
    format!("{:#?}", terminal(state).backend().buffer())
}

fn screen(state: &State) -> String {
    terminal(state).backend().to_string()
}

fn titled(item: Item, title: &str) -> Item {
    Item {
        title: Text::clean(title),
        ..item
    }
}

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

fn line(marker: &str, pieces: Vec<Piece>) -> DocumentLine {
    DocumentLine {
        marker: marker.into(),
        pieces,
        ..DocumentLine::default()
    }
}

fn plain(text: &str) -> Vec<Piece> {
    vec![Piece::new(text, Look::Plain)]
}

fn other_fields() -> Vec<(Text, FieldValue)> {
    vec![
        (
            Text::clean("Cause"),
            FieldValue::Text(Text::clean("Hardware, Laptop")),
        ),
        (
            Text::clean("What we do to keep it from happening again"),
            FieldValue::Text(Text::clean(
                "Every link gets a day on which it ends, and we tell people about it",
            )),
        ),
        (
            Text::clean("Starts"),
            FieldValue::Moment("2026-12-24T12:05:00Z".parse().unwrap()),
        ),
        (
            Text::clean("Ends"),
            FieldValue::Day("2027-03-01".parse().unwrap()),
        ),
    ]
}

fn everything_about(item: Item) -> Details {
    let text = |text| Text::clean(text);
    Details {
        item: Item {
            comments: 4,
            ..item
        },
        description: vec![
            line("", vec![Piece::new("Why", Look::Bold)]),
            line(
                "",
                vec![
                    Piece::new("People get a link by chat, and ", Look::Plain),
                    Piece::new("must not", Look::Bold),
                    Piece::new(" need an account before they open it. See ", Look::Plain),
                    Piece::new("the plan", Look::Link),
                    Piece::new(" (https://acme.test/plan)", Look::Quiet),
                ],
            ),
            line("", vec![]),
            line(
                "• ",
                plain("The link works once, also when two people open it at the same moment"),
            ),
            DocumentLine {
                bars: 1,
                ..line(
                    "• ",
                    plain("A panel keeps its bar on every line when its text is too long for one"),
                )
            },
            DocumentLine {
                keeps_spaces: true,
                ..line("", plain("    let answer  = 42;"))
            },
        ],
        links: vec![Link {
            how: text("is blocked by"),
            number: text("LA-129"),
            title: text("Roles for a workspace"),
        }],
        spent: Some(Duration::from_mins(90)),
        newest_comment: Some(Comment {
            person: Some(person("mira", "Mira")),
            text: vec![line("", plain("Looks good to me"))],
            at: "2026-12-23T10:00:00Z".parse().unwrap(),
        }),
        other: other_fields(),
    }
}

fn state_with_card(item: Item, height: u16) -> (State, ItemCard) {
    let mut items = items();
    items.retain(|other| other.id != item.id);
    items.push(item.clone());
    (state(Some(open(items)), 80, height), ItemCard::new(item))
}

fn screen_with(mut state: State, card: ItemCard) -> (String, State) {
    state.windows.push(Window::Card(Box::new(card)));
    (picture(&state), state)
}

#[test]
fn the_card_of_an_item_with_everything() {
    let full = Item {
        parent: subtask("142", "90", "doing").parent,
        ..items().remove(1)
    };
    let (state, mut card) = state_with_card(full.clone(), 45);
    card.details = Some(everything_about(full));
    card.selected_subtask = Some(ItemId::new("144"));

    let (picture, _) = screen_with(state, card);

    assert_snapshot!(picture);
}

#[test]
fn the_card_of_an_item_with_nothing() {
    let bare = item("150", "open");
    let (state, mut card) = state_with_card(bare.clone(), 24);
    card.details = Some(Details {
        item: bare,
        description: vec![],
        links: vec![],
        spent: None,
        newest_comment: None,
        other: vec![],
    });

    let (_, state) = screen_with(state, card);

    let screen = screen(&state);
    assert!(!screen.to_lowercase().contains("branch"));
    assert_snapshot!(screen);
}

#[test]
fn a_card_shows_what_the_board_knows_while_the_rest_loads() {
    let parent = Item {
        subtasks: vec![ItemId::new("404")],
        ..subtask("142", "147", "doing")
    };
    let (state, card) = state_with_card(parent, 24);
    let (_, mut state) = screen_with(state, card);
    assert_snapshot!(screen(&state));

    let live = std::mem::replace(&mut state.connection, Connection::SignedOut);
    assert!(screen(&state).contains("because there is no connection"));
    state.connection = live;
    let answer = Message::Answered {
        session: state.asking.session,
        question: Question::ItemDetails(ItemId::new("142")),
        result: Err(JiraError::Unexpected),
    };
    let now = state.now.clone();
    update(&mut state, answer, now);
    assert!(screen(&state).contains("tries again within a minute"));
}

#[test]
fn a_long_subtask_keeps_its_status_in_view() {
    let long = titled(subtask("160", "150", "doing"), &"x".repeat(200));
    let parent = Item {
        subtasks: vec![long.id.clone()],
        ..item("150", "open")
    };
    let (mut state, card) = state_with_card(parent.clone(), 24);
    state.board = Some(open(vec![parent, long]));
    let (_, state) = screen_with(state, card);

    assert!(screen(&state).contains("x…  In progress  │"));
}

#[test]
fn only_several_comments_have_a_newest_one() {
    let heading = |comments| {
        let item = item("150", "open");
        let (state, mut card) = state_with_card(item.clone(), 45);
        let mut details = everything_about(item);
        details.item.comments = comments;
        card.details = Some(details);
        screen_with(state, card).0
    };

    assert!(heading(1).contains("│  Comment  Mira, 23 Dec"));
    assert!(heading(2).contains("│  Newest of 2 comments  Mira, 23 Dec"));
}

#[test]
fn a_deep_line_and_a_joined_emoji_stay_whole() {
    let family = "\u{1F469}\u{200D}\u{1F469}\u{200D}\u{1F467}";
    let deep = DocumentLine {
        indent: 200,
        ..line("", plain(&format!("deep {family}")))
    };
    let item = item("150", "open");
    let (state, mut card) = state_with_card(item.clone(), 45);
    let details = Details {
        description: vec![deep],
        ..everything_about(item)
    };
    card.details = Some(details);

    let (picture, _) = screen_with(state, card);

    let shown = format!("│  {}deep {family}", " ".repeat(36));
    assert!(picture.contains(&shown), "{picture}");
}

#[test]
fn a_card_also_shows_the_usual_priority() {
    let usual = Item {
        priority: Some(Priority {
            name: Text::clean("Medium"),
        }),
        ..item("150", "open")
    };
    let (state, card) = state_with_card(usual, 24);
    let (_, state) = screen_with(state, card);

    assert!(screen(&state).contains("Priority     Medium"));
}

#[test]
fn a_late_card_is_red_until_it_is_done() {
    for (status, color) in [("doing", Color::Red), ("done", Color::DarkGray)] {
        let late = Item {
            due: "2026-12-01".parse().ok(),
            ..item("150", status)
        };
        let (state, card) = state_with_card(late, 24);
        let (_, state) = screen_with(state, card);

        assert_eq!(color_of(&state, "1 Dec"), color, "{status}");
    }
}

#[test]
fn a_long_card_scrolls() {
    let full = items().remove(1);
    let (state, mut card) = state_with_card(full.clone(), 20);
    card.details = Some(everything_about(full));
    card.top = 9;

    let (_, state) = screen_with(state, card);

    assert_snapshot!(screen(&state));
}

#[test]
fn time_spent_is_written_in_hours_and_minutes() {
    let written = |minutes: u64| hours_and_minutes(Duration::from_mins(minutes));
    assert_eq!([5, 60, 125].map(written), ["5m", "1h", "2h 5m"]);
}

#[test]
fn a_wide_window() {
    let mut board = open(items());
    board.move_cursor_right(1);

    assert_snapshot!(picture(&state(Some(board), 120, 34)));
}

#[test]
fn the_smallest_window() {
    let mut board = open(items());
    board.move_cursor_right(1);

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
    board.move_cursor_right(5);

    assert_snapshot!(picture(&state(Some(board), 160, 20)));
}

#[test]
fn long_names_of_hidden_columns_are_cut() {
    let mut board = columns(9);
    for column in &mut board.board.columns {
        column.name = Text::clean("Waiting for somebody else");
    }
    board.move_cursor_right(4);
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
    board.move_cursor_down(6);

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
    state.next_board = Some(BoardId::new("7"));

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
        (
            Connection::Lost { until: now },
            "● no connection, trying again",
        ),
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
    state.first_of_two_keys = Some("g".into());

    assert!(screen(&state).contains("LA-147  g …"));
}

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

#[test]
fn a_subtask_without_its_item_here_names_it_on_the_narrowest_column() {
    let board = open(vec![subtask("144", "142", "done")]);
    let screen = screen(&state(Some(board), 60, 20));

    let shown = ["LA-144", "LA-142"].map(|number| screen.contains(number));
    assert_eq!(shown, [true, true], "{screen}");
}

fn twenty_subtasks() -> OpenBoard {
    let statuses = ["done", "doing", "open", "testing"];
    let subtasks = (201..=220).zip(statuses.iter().cycle());
    let subtasks = subtasks.map(|(number, status)| {
        let title = format!("Part {number} of the work");
        Item {
            blocked: number == 203,
            due: (number == 206).then(|| "2026-12-25".parse().unwrap()),
            person: Some(person("mira", "Mira")),
            ..titled(subtask(&number.to_string(), "142", status), &title)
        }
    });
    let mut items = items();
    items.retain(|item| !item.is_subtask());
    items[1].subtasks = (201..=220).map(|id| ItemId::new(id.to_string())).collect();
    items.extend(subtasks);
    let mut board = open(items);
    board.move_cursor_right(1);
    board
}

#[test]
fn twenty_subtasks_with_the_cursor_elsewhere() {
    let mut board = twenty_subtasks();
    board.move_cursor_right(-1);

    assert_snapshot!(picture(&state(Some(board), 120, 34)));
}

#[test]
fn a_subtask_under_the_cursor_on_a_wide_column() {
    let mut board = twenty_subtasks();
    board.move_cursor_down(6);

    assert_snapshot!(picture(&state(Some(board), 120, 24)));
}

#[test]
fn a_subtask_under_the_cursor_on_a_narrow_column() {
    let mut board = twenty_subtasks();
    board.move_cursor_down(6);

    assert_snapshot!(picture(&state(Some(board), 60, 20)));
}

#[test]
fn every_subtask_can_be_brought_into_sight() {
    for (width, height) in [(60, 20), (80, 24), (120, 34)] {
        let mut state = state(Some(twenty_subtasks()), width, height);
        for number in 201..=220 {
            state.board.as_mut().unwrap().move_cursor_down(1);
            let number = format!("LA-{number}  Mira");
            assert!(
                screen(&state).contains(&number),
                "{number} in {width}x{height}"
            );
        }
    }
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
    let mut board = OpenBoard::new(sample_board(), me(), Instant::now());
    board.order_loaded(vec![]);

    let screen = screen(&state(Some(board), 80, 20));

    assert_eq!(screen.matches("empty").count(), 3);
}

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
    let board = OpenBoard::new(sample_board(), me(), Instant::now());
    let numbers: Vec<_> = ["1", "2", "3"].map(rules::ItemId::new).into();
    let before = screen(&state(Some(board), 80, 20));
    assert!(before.contains("Loading the board"), "{before}");
    assert!(!before.contains("empty") && !before.contains("to go"));

    let mut board = OpenBoard::new(sample_board(), me(), Instant::now());
    board.order_loaded(numbers.clone());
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
        board.move_cursor_right(1);
    }
}

fn window(window: Window, width: u16, height: u16) -> State {
    let mut state = state(None, width, height);
    state.windows = vec![window];
    state
}

fn sign_in_at(step: Step) -> SignIn {
    let mut sign_in = SignIn {
        step,
        address: TextField::new("acme.atlassian.net"),
        email: TextField::new("me@acme.test"),
        token: TextField::new("secret token"),
        expires: TextField::new("2027-03-01"),
        address_in_question: Address::read("acme.atlassian.net").ok(),
        ..SignIn::default()
    };
    if let Some(field) = sign_in.active_field() {
        field.press("left");
    }
    sign_in
}

#[test]
fn signing_in() {
    let mut sign_in = sign_in_at(Step::Token);
    sign_in.problem = Some("Paste a token.".into());
    let state = window(Window::SignIn(Box::new(sign_in)), 60, 20);

    assert_snapshot!(picture(&state));
}

#[test]
fn a_token_never_shows() {
    let steps = [
        Step::Address,
        Step::Trust,
        Step::Email,
        Step::Token,
        Step::Expires,
    ];
    for step in steps {
        for waiting in [false, true] {
            let mut sign_in = sign_in_at(step);
            sign_in.waiting = waiting;
            let state = window(Window::SignIn(Box::new(sign_in)), 100, 30);
            let screen = screen(&state);
            assert!(!screen.contains("secret"), "{step:?}");
            assert!(screen.contains("••••••••••••"), "{step:?}");
            assert_eq!(screen.contains("Asking acme.atlassian.net"), waiting);
        }
    }
}

#[test]
fn a_long_answer_shows_the_part_at_the_cursor() {
    let mut sign_in = sign_in_at(Step::Address);
    sign_in.address = TextField::new(format!("{}end", "x".repeat(200)));
    let screen = screen(&window(Window::SignIn(Box::new(sign_in)), 60, 20));

    let line = screen
        .lines()
        .find(|line| line.contains("Address"))
        .unwrap();
    assert!(line.contains("xend  "), "{line}");
}

#[test]
fn an_answer_scrolls_only_when_the_cursor_needs_the_room() {
    let shown = |address: String| {
        let mut sign_in = sign_in_at(Step::Address);
        sign_in.address = TextField::new(address);
        screen(&window(Window::SignIn(Box::new(sign_in)), 60, 20))
    };
    let longest = format!("a{}", "x".repeat(36));

    assert!(shown(longest.clone()).contains(&format!("  {longest}    │")));

    assert!(shown(format!("b{longest}")).contains(&format!("  {longest}    │")));
}

#[test]
fn the_question_about_a_file() {
    let token = Token::new("secret");

    assert_snapshot!(screen(&window(Window::KeepInFile(token), 80, 20)));
}

#[test]
fn the_list_of_boards() {
    let entry = |id: &str, name: &str| BoardName {
        id: BoardId::new(id),
        name: Text::clean(name),
    };
    let mut names = vec![
        entry("7", "Platform"),
        entry("8", "Website"),
        entry("9", "Apps"),
    ];
    names.extend((10..14).map(|id| entry(&id.to_string(), "Another board")));
    let without_sprints = Board {
        sprints: None,
        ..sample_board()
    };
    let list = BoardList {
        names: Some(names),
        details: HashMap::from([
            (BoardId::new("7"), sample_board()),
            (BoardId::new("8"), without_sprints),
        ]),
        selected: 1,
    };
    let state = window(Window::Boards(list), 80, 20);
    assert_eq!(super::boards_that_fit(state.size), 5);

    assert_snapshot!(picture(&state));
}

#[test]
fn a_list_without_boards() {
    let list = |names| {
        screen(&window(
            Window::Boards(BoardList {
                names,
                ..BoardList::default()
            }),
            80,
            20,
        ))
    };

    assert!(list(None).contains("Asking Jira for your boards"));
    assert!(list(Some(vec![])).contains("Jira shows you no boards"));
}

#[test]
fn my_account_and_the_people_on_the_board() {
    let mut state = state(Some(open(items())), 80, 30);
    state.me = Some(me());
    state.account = Some(Account {
        address: Address::read("acme.atlassian.net").unwrap(),
        email: "me@acme.test".into(),
        expires: "2027-03-01".parse().unwrap(),
    });
    let rights = Rights {
        move_items: true,
        assign: true,
        order: false,
    };
    state
        .board
        .as_mut()
        .unwrap()
        .rights
        .insert(ProjectId::new("LA"), rights);
    state.windows = vec![Window::Account { top: 0 }];

    assert_snapshot!(screen(&state));
}

#[test]
fn says_what_happens_before_the_board_is_there() {
    let mut state = state(None, 80, 20);
    assert!(screen(&state).contains("Starting"));
    state.connection = Connection::Lost {
        until: state.now.instant,
    };
    assert!(screen(&state).contains("Lazyagile keeps trying"));
}

fn menu_with(statuses: usize) -> State {
    let names = ["Review", "Deploying", "Released"];
    let more = (0..statuses).map(|index| {
        let name = names.get(index).copied().unwrap_or("Another status");
        status(&format!("s{index}"), name, Group::InProgress)
    });
    let mut board = sample_board();
    board.columns[1].statuses.extend(more);
    let mut menu = Menu::new(1, item("1", "open"), &board);
    menu.allowed_now = Some(vec![StatusId::new("doing")]);
    menu.selected = 1;
    let mut state = window(Window::Move(Box::new(menu)), 80, 24);
    state.board = Some(open(items()));
    let steps = [("open", "doing"), ("doing", "done")];
    let workflow = Workflow {
        moves: steps
            .map(|(from, to)| (Some(StatusId::new(from)), StatusId::new(to)))
            .to_vec(),
    };
    let story = (ProjectId::new("LA"), KindId::new("story"));
    state.workflows.insert(story, Some(workflow));
    state
}

#[test]
fn the_menu_to_move_an_item() {
    assert_snapshot!(picture(&menu_with(0)));
}

#[test]
fn a_long_name_in_the_menu_leaves_room_for_the_note() {
    let mut state = menu_with(0);
    let Some(Window::Move(menu)) = state.windows.last_mut() else {
        panic!("the menu should be open");
    };
    menu.destinations[0].name = Text::clean(&"x".repeat(100));

    let board = &mut state.board.as_mut().unwrap().board;
    board.columns[1].statuses[0].name = Text::clean(&"y".repeat(100));

    let screen = screen(&state);
    assert!(screen.contains("x…  it is here  │"), "{screen}");
    assert!(
        screen.contains("Done  ") && screen.contains("y…  │"),
        "{screen}"
    );
}

#[test]
fn a_long_menu_scrolls_with_the_selection() {
    let mut state = menu_with(20);
    let shows = |state: &State, text: &str| screen(state).contains(text);
    assert!(shows(&state, "In progress") && !shows(&state, "Backlog   "));

    let Some(Window::Move(menu)) = state.windows.last_mut() else {
        panic!("the menu should be open");
    };
    menu.move_selection(99);

    let last_row = screen(&state);
    assert!(last_row.contains("b  Backlog") && !last_row.contains("i  In progress"));
    assert!(!last_row.contains(" more "));
}

fn question(name: &str, kind: FieldKind) -> FieldQuestion {
    let field = Field {
        id: FieldId::new(name),
        name: Text::clean(name),
        kind,
        sent_with_move: true,
    };
    FieldQuestion::new(field, &[])
}

fn form(questions: Vec<FieldQuestion>, message: &str) -> Form {
    let mut open = open(items());
    let change = Change::AssignToMe {
        item: ItemId::new("1"),
    };
    Form {
        change: open.add_change(change),
        number: Text::clean("LA-1"),
        message: Text::clean(message),
        questions,
        current: 0,
        problem: None,
    }
}

fn choices(count: usize) -> Vec<Choice> {
    let choice = |index| Choice {
        id: format!("{index}"),
        name: Text::clean(&format!("Choice {index}.")),
    };
    (0..count).map(choice).collect()
}

#[test]
fn a_question_before_a_move() {
    let mut reason = question("Reason", FieldKind::Line);
    reason.input = Input::Text(TextField::new("Because"));
    let labels = question("Labels", FieldKind::Line);
    let mut form = form(vec![reason, labels], "Jira wants to know why.");
    form.problem = Some("Jira needs an answer here.");

    assert_snapshot!(screen(&window(Window::Form(form), 80, 20)));
}

#[test]
fn a_list_of_choices_scrolls_and_shows_what_is_picked() {
    let mut question = question("Labels", FieldKind::SeveralOf(choices(30)));
    let Input::Pick(pick) = &mut question.input else {
        panic!("it should be a list");
    };
    pick.move_selection(19);
    pick.toggle();
    pick.move_selection(1);
    let form = form(vec![question], &"A long message from Jira. ".repeat(30));

    assert_snapshot!(screen(&window(Window::Form(form), 80, 24)));
}

#[test]
fn a_long_name_of_a_field_leaves_room_for_the_count() {
    let long = question(&"x".repeat(100), FieldKind::Line);
    let screen = screen(&window(Window::Form(form(vec![long], "")), 60, 20));

    assert!(screen.contains("x…  1 of 1  │"), "{screen}");
}

#[test]
fn a_long_choice_ends_in_front_of_the_border() {
    let mut choices = choices(2);
    choices[0].name = Text::clean(&"x".repeat(100));
    let form = form(vec![question("Labels", FieldKind::SeveralOf(choices))], "");
    let screen = screen(&window(Window::Form(form), 60, 20));

    assert!(
        screen.contains("│  [ ] xxxxx") && screen.contains("x…  │"),
        "{screen}"
    );
}

#[test]
fn only_the_choice_under_the_cursor_is_highlighted() {
    let form = form(vec![question("Why", FieldKind::OneOf(choices(3)))], "");
    let state = window(Window::Form(form), 60, 20);
    let shown = terminal(&state).backend().buffer().clone();

    let rows = shown.content.chunks(60).filter(|row| {
        let line: String = row.iter().map(Cell::symbol).collect();
        line.contains("Choice") && row.iter().any(|cell| cell.bg != Color::Reset)
    });

    assert_eq!(rows.count(), 1);
}

#[test]
fn a_single_choice_has_no_boxes() {
    let form = form(vec![question("Why", FieldKind::OneOf(choices(2)))], "");
    let screen = screen(&window(Window::Form(form), 60, 20));

    assert!(screen.contains("│  Choice 0.") && !screen.contains("[ ]"));
}

#[test]
fn says_what_it_waits_for_before_leaving() {
    let mut state = state(Some(open(items())), 80, 24);
    let board = state.board.as_mut().unwrap();
    board.add_change(Change::AssignToMe {
        item: ItemId::new("1"),
    });
    state.after_saving = Some(AfterSaving::Quit);
    assert!(screen(&state).contains("Saving 1 change. ctrl-c again leaves without waiting"));

    let board = state.board.as_mut().unwrap();
    board.add_change(Change::AssignToMe {
        item: ItemId::new("2"),
    });
    state.after_saving = Some(AfterSaving::Open(BoardId::new("8")));
    assert!(screen(&state).contains("Saving 2 changes before the other board opens"));
}

#[test]
fn long_texts_stay_inside_the_sign_in_window() {
    let mut sign_in = sign_in_at(Step::Token);
    sign_in.email = TextField::new("x".repeat(200));
    sign_in.problem = Some("wide words ".repeat(16));

    let screen = screen(&window(Window::SignIn(Box::new(sign_in)), 60, 20));

    let email = screen.lines().find(|line| line.contains("Email")).unwrap();
    assert!(email.contains("x…  │"), "{email}");
    let problem: Vec<_> = screen
        .lines()
        .filter(|line| line.contains("wide words"))
        .collect();
    assert_eq!(problem.len(), 4, "{screen}");
    let words: usize = problem
        .iter()
        .map(|line| line.matches("wide").count())
        .sum();
    assert_eq!(words, 16, "{screen}");
    assert!(problem.iter().all(|line| line.contains("  │")), "{screen}");
}

#[test]
fn a_long_board_name_stays_inside_the_list() {
    let list = BoardList {
        names: Some(vec![BoardName {
            id: BoardId::new("7"),
            name: Text::clean(&"x".repeat(200)),
        }]),
        ..BoardList::default()
    };

    let screen = screen(&window(Window::Boards(list), 60, 20));

    assert!(screen.contains("x…  │"), "{screen}");
}
