use rules::{FieldId, Item, Rights, Text};

use super::changes::{AfterSaving, SentChange};
use super::tests::{
    account, answer, attempt, get, ids, message, press, sign_in, state, type_keys, wait,
};
use super::*;
use crate::board::Checked;
use crate::board::sample::{self as board, item, open, person};
use crate::change::{Choice, Field, FieldAnswer, FieldKind, Side, Target, Value};
use crate::jira::{Move, Moves};
use ratatui::crossterm::event::{KeyCode, KeyModifiers};

fn sent(state: &State, id: ChangeId) -> SentChange {
    SentChange {
        id,
        session: state.asking.session,
        board_session: state.asking.board_session,
    }
}

fn reply(
    state: &mut State,
    id: ChangeId,
    result: Result<Option<StatusId>, ChangeError>,
) -> Vec<Task> {
    let sent = sent(state, id);
    get(state, Message::ChangeAnswered(sent, result))
}

fn refuse(state: &mut State, id: ChangeId, error: JiraError) -> Vec<Task> {
    reply(state, id, Err(ChangeError::Jira(error)))
}

fn saves(tasks: Vec<Task>) -> Vec<(ChangeId, Change)> {
    let mut saves = Vec::new();
    for task in tasks {
        if let Task::Save(id, change) = task {
            saves.push((id, change));
        }
    }
    saves
}

fn only_save(tasks: Vec<Task>) -> (ChangeId, Change) {
    let mut saves = saves(tasks);
    assert_eq!(saves.len(), 1, "{saves:?}");
    saves.remove(0)
}

fn shown_status(state: &State, item: &str) -> String {
    let open = state.board.as_ref().unwrap();
    let item = open.shown(&ItemId::new(item)).unwrap();
    item.status.as_str().to_owned()
}

fn shown_order(state: &State) -> Vec<String> {
    let order = state.board.as_ref().unwrap().shown_order();
    order.iter().map(|id| id.as_str().to_owned()).collect()
}

fn column_under_cursor(state: &State) -> usize {
    state.board.as_ref().unwrap().cursor().column
}

fn ctrl_c(state: &mut State) -> Vec<Task> {
    let event = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    get(state, Message::Key(event))
}

fn move_to_column(item: &str, column: usize) -> Change {
    Change::Move {
        item: ItemId::new(item),
        to: Target::Column(column),
        answers: vec![],
    }
}

fn rank(item: &str, next_to: &str, side: Side) -> Change {
    Change::Rank {
        item: ItemId::new(item),
        next_to: ItemId::new(next_to),
        side,
    }
}

fn field(id: &str, kind: FieldKind) -> Field {
    Field {
        id: FieldId::new(id),
        name: Text::clean(id),
        kind,
        sent_with_move: true,
    }
}

fn needs(fields: Vec<Field>) -> Result<Option<StatusId>, ChangeError> {
    Err(ChangeError::NeedsFields(Text::clean("Fill it in"), fields))
}

fn on_top(state: &State) -> &'static str {
    match state.windows.last() {
        None => "board",
        Some(Window::Form(_)) => "form",
        Some(Window::Move(_)) => "menu",
        Some(_) => "other",
    }
}

#[test]
fn one_key_moves_the_card_and_the_cursor_to_the_next_column() {
    let mut state = state();

    let (_, change) = only_save(type_keys(&mut state, "L"));

    assert_eq!(change, move_to_column("1", 1));
    assert_eq!(shown_status(&state, "1"), "doing");
    assert_eq!(column_under_cursor(&state), 1);
}

#[test]
fn a_card_moves_back_to_the_left() {
    let mut state = state();

    let (_, change) = only_save(type_keys(&mut state, "lH"));

    assert_eq!(change, move_to_column("3", 0));
}

fn state_with_subtask_in(status: &str) -> State {
    let mut state = state();
    let subtask = board::subtask("11", "1", status);
    let open = state.board.as_mut().unwrap();
    open.items_loaded(&[ItemId::new("11")], vec![subtask]);
    state
}

#[test]
fn a_subtask_gets_another_status_and_stays_on_the_card_of_its_item() {
    let to_done = Change::Move {
        item: ItemId::new("11"),
        to: Target::Status(StatusId::new("done")),
        answers: vec![],
    };
    for (status, keys, expected) in [
        ("open", "L", move_to_column("11", 1)),
        ("doing", "L", move_to_column("11", 2)),
        ("doing", "H", move_to_column("11", 0)),
        ("open", "md", to_done),
    ] {
        let mut state = state_with_subtask_in(status);
        type_keys(&mut state, "j");

        let (_, change) = only_save(type_keys(&mut state, keys));

        assert_eq!(change, expected);
        let cursor = state.board.as_ref().unwrap().cursor();
        assert_eq!((cursor.column, cursor.position), (0, 1));
        assert_eq!(cursor.item, Some(ItemId::new("11")));
    }

    let mut state = state_with_subtask_in("done");
    assert_eq!(saves(type_keys(&mut state, "jL")), []);
    assert_eq!(message(&state), "There is no column on that side");
}

#[test]
fn a_subtask_whose_status_is_in_no_column_only_moves_with_the_menu() {
    let mut state = state_with_subtask_in("hidden");

    assert_eq!(saves(type_keys(&mut state, "jL")), []);

    let expected = "Its status isn't in a column of this board. m moves it";
    assert_eq!(message(&state), expected);
    type_keys(&mut state, "m");
    assert_eq!(on_top(&state), "menu");
}

#[test]
fn says_why_a_card_cannot_move_aside() {
    let mut state = state();
    let last = &mut state.board.as_mut().unwrap().board.columns[2];
    last.statuses.clear();

    assert_eq!(saves(type_keys(&mut state, "H")), []);
    assert_eq!(message(&state), "There is no column on that side");
    assert_eq!(saves(type_keys(&mut state, "lL")), []);
    assert_eq!(message(&state), "Done has no status in Jira");
    type_keys(&mut state, "l");
    assert_eq!(saves(type_keys(&mut state, "HLJm")), []);
    assert_eq!(message(&state), "There is no card here");
}

#[test]
fn a_card_changes_places_with_its_neighbor() {
    let mut state = state();

    let (id, change) = only_save(type_keys(&mut state, "J"));

    assert_eq!(change, rank("1", "2", Side::After));
    assert_eq!(shown_order(&state)[..2], ["11", "2"]);
    reply(&mut state, id, Ok(None));
    let (_, change) = only_save(type_keys(&mut state, "K"));
    assert_eq!(change, rank("1", "2", Side::Before));
}

#[test]
fn says_why_a_card_cannot_change_places() {
    let mut state = state();

    for (keys, expected) in [
        ("K", "There is no card on that side"),
        ("jK", "A subtask can't be placed from here yet"),
        ("jJ", "There is no card on that side"),
    ] {
        assert_eq!(saves(type_keys(&mut state, keys)), [], "{keys}");
        assert_eq!(message(&state), expected, "{keys}");
    }

    state.board.as_mut().unwrap().board.order_can_change = false;
    assert_eq!(saves(type_keys(&mut state, "K")), []);
    assert_eq!(message(&state), "This board isn't sorted by hand in Jira");
}

#[test]
fn nothing_changes_without_a_connection() {
    for (connection, expected) in [
        (Connection::SignedOut, "signed out"),
        (
            Connection::Lost {
                until: Instant::now() + Duration::from_secs(60),
            },
            "no connection",
        ),
    ] {
        for key in ["L", "J", "m"] {
            let mut state = state();
            state.connection = connection;

            assert_eq!(saves(type_keys(&mut state, key)), []);

            assert!(message(&state).contains(expected), "{key}");
            assert_eq!((state.count_unsaved(), on_top(&state)), (0, "board"));
        }
    }
}

#[test]
fn each_change_needs_its_own_right() {
    let rights = |move_items, order| Rights {
        move_items,
        order,
        assign: true,
    };
    for (rights, allowed, refused) in [
        (rights(true, false), ["L", "m"], "J"),
        (rights(false, true), ["J", "J"], "L"),
    ] {
        for key in allowed {
            let mut state = state();
            let open = state.board.as_mut().unwrap();
            open.rights.insert(ProjectId::new("LA"), rights);
            type_keys(&mut state, key);
            assert!(!message(&state).contains("right"), "{key}");
        }
        let mut state = state();
        let open = state.board.as_mut().unwrap();
        open.rights.insert(ProjectId::new("LA"), rights);
        assert_eq!(saves(type_keys(&mut state, refused)), []);
        assert!(message(&state).contains("right"), "{refused}");
    }
}

#[test]
fn a_refused_move_goes_back_with_the_one_after_it() {
    let mut state = state();
    let (first, _) = only_save(type_keys(&mut state, "L"));
    assert_eq!(saves(type_keys(&mut state, "L")), []);
    assert_eq!(shown_status(&state, "1"), "done");
    let refusal = JiraError::Refused(Text::clean("Not now"));

    let tasks = refuse(&mut state, first, refusal);

    assert_eq!(saves(tasks), []);
    assert_eq!(shown_status(&state, "1"), "open");
    assert!(message(&state).starts_with("LA-1 wasn't moved."));
    assert!(message(&state).contains("Not now"));
}

#[test]
fn a_refused_place_and_a_refused_person_say_what_they_are_about() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "J"));
    refuse(&mut state, id, JiraError::NotFound);
    assert!(message(&state).starts_with("LA-1 keeps its place."));

    let (id, _) = only_save(type_keys(&mut state, "L"));
    let (id, change) = only_save(reply(&mut state, id, Ok(Some(StatusId::new("doing")))));
    assert_eq!(
        change,
        Change::AssignToMe {
            item: ItemId::new("1")
        }
    );
    refuse(&mut state, id, JiraError::NotFound);

    assert!(message(&state).starts_with("LA-1 was moved, but not assigned to you."));
    assert_eq!(shown_status(&state, "1"), "doing");
}

#[test]
fn sends_a_change_again_when_jira_is_ready_for_it() {
    let mut state = state();
    let (id, change) = only_save(type_keys(&mut state, "L"));
    let slow = JiraError::SlowDown(Duration::from_secs(5));

    assert_eq!(refuse(&mut state, id, slow), []);
    assert!(matches!(state.connection, Connection::Slowed { .. }));
    assert_eq!(saves(wait(&mut state, 4)), []);

    assert_eq!(only_save(wait(&mut state, 1)), (id, change));
}

#[test]
fn a_change_waits_while_i_sign_in_again() {
    let mut state = state();
    state.account = Some(account());
    let (id, change) = only_save(type_keys(&mut state, "L"));

    refuse(&mut state, id, JiraError::SignedOut);

    assert_eq!((state.windows.len(), state.count_unsaved()), (1, 1));
    assert_eq!(shown_status(&state, "1"), "doing");
    state.sign_in_attempt = Some(SignInAttempt {
        site: account().address.atlassian().unwrap(),
        account: account(),
        token: Token::new("new"),
        save_when_accepted: false,
    });
    state.connection = Connection::Connecting;
    assert_eq!(only_save(sign_in(&mut state, Ok(()))), (id, change));
}

#[test]
fn another_account_does_not_send_my_changes() {
    let mut state = state();
    type_keys(&mut state, "L");
    state.sign_in_attempt = Some(SignInAttempt {
        site: account().address.atlassian().unwrap(),
        account: account(),
        token: Token::new("new"),
        save_when_accepted: false,
    });
    state.after_saving = Some(AfterSaving::Quit);

    let tasks = sign_in(&mut state, Ok(()));

    assert!(!tasks.contains(&Task::Quit));
    assert_eq!(saves(tasks), []);
    assert_eq!(
        message(&state),
        "Not saved, because this is another account: 1"
    );
    assert_eq!(state.count_unsaved(), 0);
}

#[test]
fn another_account_without_changes_of_mine_hears_nothing_about_them() {
    let mut state = state();
    state.sign_in_attempt = Some(attempt());
    sign_in(&mut state, Ok(()));

    assert_eq!((state.board.is_none(), state.message), (true, None));
}

#[test]
fn gives_up_when_jira_keeps_failing() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "L"));
    for _ in 0..2 {
        refuse(&mut state, id, JiraError::Unexpected);
        assert!(message(&state).contains("unclear"));
        wait(&mut state, 11);
        let tasks = a_check_that_finds(&mut state, &["1", "2", "3"], vec![item("1", "open")]);
        assert_eq!(only_save(tasks).0, id);
    }

    refuse(&mut state, id, JiraError::Unexpected);

    assert!(message(&state).contains("LA-1 wasn't moved. Jira failed"));
    assert_eq!(
        (shown_status(&state, "1"), state.count_unsaved()),
        ("open".into(), 0)
    );
}

#[test]
fn a_refusal_stays_readable_while_i_type_on() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "L"));
    refuse(&mut state, id, JiraError::NotFound);

    type_keys(&mut state, "jk");
    assert!(message(&state).contains("LA-1 wasn't moved"));
    wait(&mut state, 3);
    type_keys(&mut state, "j");

    assert_eq!(state.message, None);
}

#[test]
fn picking_a_place_needs_a_connection() {
    let until = state().now.instant;
    let lost = Connection::Lost { until };
    for connection in [lost, Connection::SignedOut] {
        let mut state = state();
        type_keys(&mut state, "m");
        state.connection = connection;

        type_keys(&mut state, "t");

        assert_eq!(state.count_unsaved(), 0);
        assert!(message(&state).contains("nothing can change"));
        assert_eq!(state.place(), Place::Menu);
    }
}

#[test]
fn windows_that_open_by_themselves_wait_below_what_i_answer() {
    let line = || needs(vec![field("Reason", FieldKind::Line)]);

    let (mut typing, _) = asked_for(vec![field("Reason", FieldKind::Line)]);
    typing.account = Some(account());
    let question = Question::Rights(rules::ProjectId::new("LA"));
    wait(&mut typing, 1);
    answer(&mut typing, question, Err(JiraError::SignedOut));
    assert_eq!((on_top(&typing), typing.windows.len()), ("form", 2));

    let (mut typing, _) = asked_for(vec![field("Reason", FieldKind::Line)]);
    typing.account = Some(account());
    let no_keychain = Message::NoKeychain(Token::new("secret"), account());
    get(&mut typing, no_keychain);
    assert_eq!((on_top(&typing), typing.windows.len()), ("form", 2));

    let mut choosing = state();
    let (id, _) = only_save(type_keys(&mut choosing, "L"));
    type_keys(&mut choosing, "m");
    reply(&mut choosing, id, line());
    assert_eq!((choosing.place(), choosing.windows.len()), (Place::Menu, 2));
}

#[test]
fn a_lost_answer_leaves_the_card_where_i_put_it() {
    for (error, is_lost) in [
        (JiraError::NoConnection, true),
        (JiraError::Unexpected, false),
    ] {
        let mut state = state();
        let (id, _) = only_save(type_keys(&mut state, "L"));

        refuse(&mut state, id, error);

        assert_eq!(matches!(state.connection, Connection::Lost { .. }), is_lost);
        assert_eq!(
            (shown_status(&state, "1"), state.count_unsaved()),
            ("doing".into(), 1)
        );
        let asks_for_it = |task: &Task| {
            matches!(task, Task::Ask(Question::Check { changed_by_me, .. })
                if *changed_by_me == ids(&["1"]))
        };
        let tasks = [wait(&mut state, 11), wait(&mut state, 11)].concat();
        assert!(tasks.iter().any(asks_for_it), "{tasks:?}");
    }
}

#[test]
fn a_check_only_asks_for_changes_that_may_have_arrived() {
    let mut state = state();
    let (first, _) = only_save(type_keys(&mut state, "J"));
    type_keys(&mut state, "K");
    reply(&mut state, first, Ok(None));
    let changed_by_me = |tasks: Vec<Task>| {
        tasks.into_iter().find_map(|task| {
            if let Task::Ask(Question::Check { changed_by_me, .. }) = task {
                Some(changed_by_me)
            } else {
                None
            }
        })
    };

    assert_eq!(changed_by_me(wait(&mut state, 11)), Some(ids(&["1"])));

    let mut waiting = super::tests::state();
    type_keys(&mut waiting, "L");
    assert_eq!(changed_by_me(wait(&mut waiting, 11)), Some(vec![]));
}

#[test]
fn says_so_when_a_check_shows_that_something_else_happened() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "L"));
    refuse(&mut state, id, JiraError::Unexpected);
    wait(&mut state, 11);
    let done = Item {
        updated: "2026-12-24T12:00:00Z".parse().unwrap(),
        ..item("1", "done")
    };

    a_check_that_finds(&mut state, &["1", "2", "3"], vec![done]);

    assert!(message(&state).contains("LA-1 wasn't moved. Something else"));
}

#[test]
fn an_answer_about_an_earlier_board_changes_nothing() {
    let mut state = state();
    state.me = Some(board::me());
    let (id, _) = only_save(type_keys(&mut state, "L"));
    let earlier = sent(&state, id);
    state.board = None;
    state.next_board = Some(BoardId::new("8"));
    wait(&mut state, 1);
    let another = Answer::Board(Box::new(board::board()));
    answer(&mut state, Question::Board(BoardId::new("8")), Ok(another));
    let open = state.board.as_mut().unwrap();
    assert_eq!(open.add_change(move_to_column("1", 1)), id);

    let gone = Err(ChangeError::Jira(JiraError::NotFound));
    get(&mut state, Message::ChangeAnswered(earlier, gone));

    assert_eq!(state.count_unsaved(), 1);
}

#[test]
fn the_menu_moves_an_item_anywhere() {
    for (keys, to) in [
        ("mt", Target::Status(StatusId::new("testing"))),
        ("m1", Target::Sprint(rules::SprintId::new("15"))),
        ("mb", Target::Backlog),
        ("mjjj", Target::Status(StatusId::new("done"))),
        ("mjk1", Target::Sprint(rules::SprintId::new("15"))),
    ] {
        let mut state = state();
        let mut tasks = type_keys(&mut state, keys);
        if state.place() == Place::Menu {
            tasks.extend(press(&mut state, KeyCode::Enter));
        }

        let (_, change) = only_save(tasks);

        let expected = Change::Move {
            item: ItemId::new("1"),
            to,
            answers: vec![],
        };
        assert_eq!((change, on_top(&state)), (expected, "board"), "{keys}");
    }
}

fn allow(state: &mut State, now: &str, allowed: &[&str]) {
    let menu = state.asking.menus_opened;
    let step = |to: &&str| Move::for_test(StatusId::new(*to));
    let moves = Moves {
        status: StatusId::new(now),
        moves: allowed.iter().map(step).collect(),
    };
    let item = ItemId::new("1");
    let question = Question::Moves { menu, item };
    answer(state, question, Ok(Answer::Moves { menu, moves }));
}

fn workflow_question() -> Question {
    Question::Workflow(ProjectId::new("LA"), item("1", "open").kind)
}

#[test]
fn the_menu_asks_jira_what_is_allowed() {
    let mut state = state();

    let tasks = type_keys(&mut state, "m");

    assert!(tasks.contains(&Task::Ask(Question::Moves {
        menu: 1,
        item: ItemId::new("1"),
    })));
    assert!(tasks.contains(&Task::Ask(workflow_question())));
    allow(&mut state, "open", &["doing"]);
    assert_eq!(saves(type_keys(&mut state, "d")), []);
    assert_eq!(message(&state), "Jira doesn't allow this move");
    let steps = [("open", "doing"), ("doing", "done")];
    let workflow = Workflow {
        moves: steps
            .map(|(from, to)| (Some(StatusId::new(from)), StatusId::new(to)))
            .to_vec(),
    };
    let found = Answer::Workflow(ProjectId::new("LA"), KindId::new("story"), workflow);
    answer(&mut state, workflow_question(), Ok(found));
    type_keys(&mut state, "d");
    assert_eq!(message(&state), "Jira wants it in In progress first");
    type_keys(&mut state, "o");
    assert_eq!(message(&state), "LA-1 is already there");
    assert_eq!(on_top(&state), "menu");
    only_save(type_keys(&mut state, "i"));
}

#[test]
fn the_menu_works_without_the_right_to_see_the_workflow() {
    let mut state = state();
    type_keys(&mut state, "m");
    let refusal = JiraError::NotAllowed(Text::clean("Admins only"));

    answer(&mut state, workflow_question(), Err(refusal));

    assert_eq!(state.message, None);
    let asks_again = |task: &Task| matches!(task, Task::Ask(Question::Workflow(..)));
    let tasks = [type_keys(&mut state, "q"), type_keys(&mut state, "m")].concat();
    assert!(!tasks.iter().any(asks_again));
}

#[test]
fn the_menu_shows_where_a_colleague_moved_the_item_meanwhile() {
    let mut state = state();
    type_keys(&mut state, "m");

    allow(&mut state, "doing", &["open"]);
    type_keys(&mut state, "i");

    assert_eq!(message(&state), "LA-1 is already there");
}

#[test]
fn the_menu_waits_with_its_question_until_my_last_move_is_saved() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "L"));
    let asks = |task: &Task| matches!(task, Task::Ask(Question::Moves { .. }));

    assert!(!type_keys(&mut state, "m").iter().any(asks));

    let saved = reply(&mut state, id, Ok(None));
    let (id, _) = only_save(saved);
    assert!(reply(&mut state, id, Ok(None)).iter().any(asks));
}

#[test]
fn keys_of_the_board_and_the_tabs_do_nothing_in_the_menu() {
    let mut state = state();

    for key in ["3", "S", ",", "g", "J", "z"] {
        let tasks = type_keys(&mut state, &format!("m{key}"));
        assert_eq!((saves(tasks), on_top(&state)), (vec![], "menu"), "{key}");
        assert!(message(&state).contains("does nothing here"), "{key}");
        type_keys(&mut state, "q");
        assert_eq!(on_top(&state), "board");
    }
}

fn asked_for(fields: Vec<Field>) -> (State, ChangeId) {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "L"));
    reply(&mut state, id, needs(fields));
    assert_eq!(on_top(&state), "form");
    (state, id)
}

#[test]
fn asks_for_what_jira_needs_and_sends_the_move_again() {
    let choice = Choice {
        id: "5".into(),
        name: Text::clean("Fixed"),
    };
    let other = Choice {
        id: "6".into(),
        name: Text::clean("Later"),
    };
    let reason = field("Reason", FieldKind::Line);
    let labels = field("Labels", FieldKind::SeveralOf(vec![choice, other]));
    let (mut state, id) = asked_for(vec![reason.clone(), labels.clone()]);
    assert_eq!(state.place(), Place::Text);

    type_keys(&mut state, "jq? ");
    get(&mut state, Message::Paste(PastedText("done".into())));
    type_keys(&mut state, " now");
    assert_eq!(press(&mut state, KeyCode::Enter), []);
    assert_eq!(state.place(), Place::Choices);
    type_keys(&mut state, " j j ");
    assert_eq!(state.message, None);
    let (again, change) = only_save(press(&mut state, KeyCode::Enter));

    let answers = vec![
        FieldAnswer {
            field: reason,
            value: Value::Text("jq? done now".into()),
        },
        FieldAnswer {
            field: labels,
            value: Value::Chosen(vec!["5".into()]),
        },
    ];
    let expected = Change::Move {
        item: ItemId::new("1"),
        to: Target::Column(1),
        answers,
    };
    assert_eq!((again, change, on_top(&state)), (id, expected, "board"));
}

#[test]
fn space_says_that_there_is_one_answer() {
    let (mut state, _) = asked_for(vec![field("Who", FieldKind::Person)]);

    type_keys(&mut state, " ");

    assert_eq!(message(&state), "There is one answer here. enter picks it");
}

#[test]
fn leaving_the_questions_takes_the_move_back_and_keeps_the_answers() {
    let fields = vec![
        field("Reason", FieldKind::Line),
        field("Why", FieldKind::Line),
    ];
    let (mut state, _) = asked_for(fields.clone());
    type_keys(&mut state, "Because");
    press(&mut state, KeyCode::Enter);

    press(&mut state, KeyCode::Esc);
    assert_eq!(on_top(&state), "form");
    press(&mut state, KeyCode::Esc);

    assert_eq!(
        (on_top(&state), shown_status(&state, "1")),
        ("board", "open".into())
    );
    assert!(message(&state).contains("answers are kept"));
    let (id, _) = only_save(type_keys(&mut state, "L"));
    reply(&mut state, id, needs(fields));
    let Some(Window::Form(form)) = state.windows.last() else {
        panic!("the form should be open");
    };
    let earlier = Input::Text(crate::text_field::TextField::new("Because"));
    assert_eq!(form.questions[0].input, earlier);
    assert_eq!(form.number.as_str(), "LA-1");
}

#[test]
fn offers_me_and_everyone_with_work_on_the_board() {
    let mut state = state();
    let with = |id: &str, who| Item {
        person: Some(who),
        ..item(id, "open")
    };
    state.board = Some(open(vec![
        item("1", "open"),
        with("2", person("mira", "Mira")),
        with("3", person("ada", "Ada")),
        with("4", person("mira", "Mira")),
        with("5", board::me()),
    ]));
    let (id, _) = only_save(type_keys(&mut state, "L"));
    reply(&mut state, id, needs(vec![field("Who", FieldKind::Person)]));

    let Some(Window::Form(form)) = state.windows.last() else {
        panic!("the form should be open");
    };
    let Input::Pick(pick) = &form.questions[0].input else {
        panic!("it should be a list");
    };
    let names: Vec<_> = pick
        .choices
        .iter()
        .map(|choice| choice.name.as_str())
        .collect();
    assert_eq!(names, ["Shaaux", "Ada", "Mira"]);
}

#[test]
fn a_second_form_waits_below_the_one_i_am_typing_in() {
    let mut state = state();
    let first = only_save(type_keys(&mut state, "L")).0;
    let second = only_save(type_keys(&mut state, "hL")).0;
    reply(
        &mut state,
        first,
        needs(vec![field("One", FieldKind::Line)]),
    );
    type_keys(&mut state, "a");

    reply(
        &mut state,
        second,
        needs(vec![field("Two", FieldKind::Line)]),
    );

    let forms = state.windows.iter().filter_map(|window| {
        if let Window::Form(form) = window {
            Some(form.change)
        } else {
            None
        }
    });
    assert_eq!(forms.collect::<Vec<_>>(), [second, first]);
}

#[test]
fn a_form_closes_when_its_change_is_gone() {
    let (mut state, id) = asked_for(vec![field("Reason", FieldKind::Line)]);
    state.board.as_mut().unwrap().take_back(id);

    wait(&mut state, 0);

    assert_eq!(on_top(&state), "board");
}

#[test]
fn a_form_of_a_gone_change_closes_while_another_one_stays() {
    let mut state = state();
    let first = only_save(type_keys(&mut state, "L")).0;
    let second = only_save(type_keys(&mut state, "hL")).0;
    for id in [first, second] {
        reply(&mut state, id, needs(vec![field("Why", FieldKind::Line)]));
    }

    state.board.as_mut().unwrap().take_back(first);
    wait(&mut state, 0);

    let Some(Window::Form(form)) = state.windows.last() else {
        panic!("the other form should be open");
    };
    assert_eq!((form.change, state.windows.len()), (second, 1));
}

#[test]
fn quits_when_everything_is_saved() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "L"));

    assert_eq!(ctrl_c(&mut state), []);
    let assign = reply(&mut state, id, Ok(None));
    let (id, _) = only_save(assign);

    assert_eq!(reply(&mut state, id, Ok(None))[0], Task::Quit);
}

#[test]
fn quits_at_once_the_second_time() {
    let mut state = state();
    type_keys(&mut state, "L");

    assert_eq!(ctrl_c(&mut state), []);
    assert_eq!(ctrl_c(&mut state), [Task::Quit]);
}

#[test]
fn stays_when_the_last_change_is_refused() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "L"));
    ctrl_c(&mut state);

    assert_eq!(refuse(&mut state, id, JiraError::NotFound), []);

    assert_eq!(state.after_saving, None);
}

#[test]
fn another_board_opens_after_my_changes_are_saved() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "J"));
    let another = BoardId::new("8");
    state.after_saving = Some(AfterSaving::Open(another.clone()));

    wait(&mut state, 1);
    assert!(state.board.is_some());
    let tasks = reply(&mut state, id, Ok(None));

    assert!(state.board.is_none());
    assert!(tasks.contains(&Task::Ask(Question::Board(another))));
}

#[test]
fn late_answers_from_before_a_sign_in_only_change_the_card() {
    for (error, unsaved) in [
        (JiraError::SignedOut, 1),
        (JiraError::NoConnection, 1),
        (JiraError::SlowDown(Duration::from_secs(5)), 1),
        (JiraError::NotFound, 0),
    ] {
        let mut state = state();
        let (id, _) = only_save(type_keys(&mut state, "L"));
        let earlier = sent(&state, id);
        state.asking.start_over();
        let before = state.connection;

        let result = Err(ChangeError::Jira(error));
        get(&mut state, Message::ChangeAnswered(earlier, result));

        assert_eq!((state.connection, state.windows.len()), (before, 0));
        assert_eq!(
            (state.jira.is_some(), state.count_unsaved()),
            (true, unsaved)
        );
    }
}

#[test]
fn an_answer_for_an_earlier_menu_does_not_fill_the_next_one() {
    let mut state = state();
    type_keys(&mut state, "m");
    let earlier = Question::Moves {
        menu: 1,
        item: ItemId::new("1"),
    };
    let (id, _) = only_save(type_keys(&mut state, "i"));
    type_keys(&mut state, "m");
    let moves = Moves {
        status: StatusId::new("open"),
        moves: vec![],
    };

    answer(&mut state, earlier, Ok(Answer::Moves { menu: 1, moves }));

    let assign = reply(&mut state, id, Ok(None));
    let (id, _) = only_save(assign);
    let tasks = reply(&mut state, id, Ok(None));
    let next = Question::Moves {
        menu: 2,
        item: ItemId::new("1"),
    };
    assert!(tasks.contains(&Task::Ask(next)));
}

#[test]
fn the_menu_closes_when_another_board_opens() {
    let mut state = state();
    type_keys(&mut state, "m?");
    state.after_saving = Some(AfterSaving::Open(BoardId::new("8")));

    wait(&mut state, 0);

    assert_eq!(state.windows, [Window::Keys { top: 0 }]);
}

#[test]
fn picking_a_board_waits_for_my_changes() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "J"));
    type_keys(&mut state, "S");
    let another = crate::jira::BoardName {
        id: BoardId::new("8"),
        name: Text::clean("Website"),
    };
    answer(
        &mut state,
        Question::Boards,
        Ok(Answer::Boards(vec![another])),
    );

    press(&mut state, KeyCode::Enter);

    assert!(state.board.is_some());
    reply(&mut state, id, Ok(None));
    assert_eq!(state.next_board, Some(BoardId::new("8")));
}

#[test]
fn each_place_in_the_menu_needs_its_own_right() {
    for (move_items, order, allowed, refused) in [(true, false, "i", "b"), (false, true, "b", "i")]
    {
        let mut state = state();
        let rights = Rights {
            move_items,
            order,
            assign: true,
        };
        let open = state.board.as_mut().unwrap();
        open.rights.insert(ProjectId::new("LA"), rights);

        assert_eq!(saves(type_keys(&mut state, &format!("m{refused}"))), []);
        assert_eq!(message(&state), "Jira doesn't allow this move");
        only_save(type_keys(&mut state, allowed));
    }
}

#[test]
fn a_hiccup_does_not_hide_the_workflow_for_long() {
    let mut state = state();
    type_keys(&mut state, "m");

    answer(&mut state, workflow_question(), Err(JiraError::Unexpected));

    assert_eq!(state.workflows.len(), 0);
    let tasks = wait(&mut state, 60);
    assert!(tasks.contains(&Task::Ask(workflow_question())));
}

#[test]
fn quits_after_a_waiting_change_is_sent_and_saved() {
    let mut state = state();
    let (first, _) = only_save(type_keys(&mut state, "JK"));
    ctrl_c(&mut state);

    let (second, _) = only_save(reply(&mut state, first, Ok(None)));

    assert_eq!(state.count_unsaved(), 1);
    assert!(reply(&mut state, second, Ok(None)).contains(&Task::Quit));
}

fn a_check_that_finds(state: &mut State, order: &[&str], items: Vec<Item>) -> Vec<Task> {
    let checked = Checked {
        started: state.now.instant,
        sprints: board::board().sprints,
        order: ids(order),
        items,
        gone: vec![],
    };
    let check = Question::Check {
        known: std::collections::HashSet::new(),
        changed_by_me: vec![],
        minutes_back: 1,
    };
    answer(state, check, Ok(Answer::Checked(checked)))
}

#[test]
fn quits_when_a_check_shows_that_an_unclear_change_arrived() {
    let mut state = state();
    let (id, _) = only_save(type_keys(&mut state, "J"));
    refuse(&mut state, id, JiraError::Unexpected);
    assert_eq!(ctrl_c(&mut state), []);
    wait(&mut state, 11);

    let tasks = a_check_that_finds(&mut state, &["2", "1", "3"], vec![]);

    assert!(tasks.contains(&Task::Quit));
}

#[test]
fn names_every_item_whose_change_was_taken_back() {
    let mut state = state();
    let (first, _) = only_save(type_keys(&mut state, "L"));
    type_keys(&mut state, "h");
    let (second, _) = only_save(type_keys(&mut state, "ggL"));
    refuse(&mut state, first, JiraError::Unexpected);
    refuse(&mut state, second, JiraError::Unexpected);
    wait(&mut state, 11);
    let elsewhere = Item {
        updated: "2026-12-24T12:00:00Z".parse().unwrap(),
        sprint: None,
        ..item("1", "done")
    };

    a_check_that_finds(&mut state, &["3"], vec![elsewhere]);

    let expected = "LA-1 wasn't moved. LA-2 wasn't moved. Something else happened in the meantime.";
    assert_eq!(message(&state), expected);
}
