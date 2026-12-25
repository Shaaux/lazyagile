use jiff::civil::Date;
use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use rules::{Board, ItemId, ProjectId, Rights, Text};

use super::*;
use crate::board::Checked;
use crate::board::sample::{self as board, item, me, open, person, subtask};
use crate::jira::{Address, BoardName};
use crate::screen;
use crate::text_field::PastedText;

pub fn state() -> State {
    let mut state = sample::state(80, 24);
    state.jira = Some(jira());
    state.connection = Connection::Live {
        checked: state.now.instant,
    };
    state.asking.last_checked = Some(state.now.instant);
    state.last_board = Some(BoardId::new("7"));
    state.board = Some(open(vec![
        item("1", "open"),
        subtask("11", "1", "open"),
        item("2", "open"),
        item("3", "doing"),
    ]));
    state
}

pub fn type_keys(state: &mut State, keys: &str) -> Vec<Task> {
    let press = |state: &mut State, char| {
        let event = KeyEvent::new(KeyCode::Char(char), KeyModifiers::NONE);
        let now = state.now.clone();
        update(state, Message::Key(event), now)
    };
    keys.chars().flat_map(|char| press(state, char)).collect()
}

fn cursor(state: &State) -> &str {
    let cursor = state.board.as_ref().unwrap().cursor();
    cursor.item.as_ref().unwrap().as_str()
}

pub fn message(state: &State) -> &str {
    state.message.as_deref().unwrap_or_default()
}

#[test]
fn vim_keys_move_the_cursor() {
    let mut state = state();

    for (keys, item) in [
        ("j", "11"),
        ("j", "2"),
        ("k", "11"),
        ("G", "2"),
        ("gg", "1"),
        ("l", "3"),
        ("h", "1"),
    ] {
        type_keys(&mut state, keys);
        assert_eq!(cursor(&state), item, "after {keys}");
    }
}

#[test]
fn hides_and_shows_subtasks() {
    let mut state = state();

    type_keys(&mut state, "zj");
    assert_eq!(cursor(&state), "2");
    type_keys(&mut state, "zk");
    assert_eq!(cursor(&state), "11");
}

#[test]
fn another_key_ends_the_wait_and_does_its_own_work() {
    let mut state = state();

    type_keys(&mut state, "g");
    assert_eq!(state.first_of_two_keys.as_deref(), Some("g"));
    type_keys(&mut state, "j");

    assert_eq!(
        (cursor(&state), state.first_of_two_keys.as_deref()),
        ("11", None)
    );
}

#[test]
fn a_key_without_a_letter_does_nothing_and_says_so() {
    let mut state = state();
    type_keys(&mut state, "Gg");
    let down = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
    let now = state.now.clone();

    update(&mut state, Message::Key(down), now);

    assert_eq!(message(&state), "down does nothing here. ? shows all keys");
    type_keys(&mut state, "g");
    assert_eq!(
        (cursor(&state), state.first_of_two_keys.as_deref()),
        ("2", Some("g"))
    );
}

#[test]
fn says_so_when_a_key_does_nothing() {
    let mut state = state();

    type_keys(&mut state, "X");
    assert_eq!(message(&state), "X does nothing here. ? shows all keys");
    type_keys(&mut state, "j");
    assert_eq!(state.message, None);
    type_keys(&mut state, "q");
    assert_eq!(message(&state), "Nothing to close. ctrl-c leaves Lazyagile");
}

#[test]
fn a_tab_that_is_not_there_says_when_it_comes() {
    let mut state = state();

    for (keys, expected) in [
        ("1", "Home comes in v0.4"),
        ("3", "Backlog comes in v0.3"),
        ("6", "Dev comes in v0.5"),
        ("gt", "Backlog comes in v0.3"),
        ("gT", "Home comes in v0.4"),
        ("2", ""),
    ] {
        type_keys(&mut state, keys);
        assert_eq!(message(&state), expected, "after {keys}");
    }
}

#[test]
fn opens_and_closes_the_list_of_keys() {
    let mut state = state();

    type_keys(&mut state, "??");
    assert_eq!(state.windows, [Window::Keys { top: 0 }]);
    type_keys(&mut state, "q");
    assert_eq!(state.windows, Vec::new());
    type_keys(&mut state, "?2");
    assert_eq!(state.windows, Vec::new());
}

#[test]
fn scrolls_the_list_of_keys_as_far_as_it_goes() {
    let mut state = state();
    let top = |state: &State| match state.windows.last() {
        Some(Window::Keys { top }) => *top,
        other => panic!("{other:?} is on top"),
    };
    let resize = |state: &mut State, height| {
        let now = state.now.clone();
        update(state, Message::Resize(Size::new(60, height)), now);
    };
    resize(&mut state, 20);
    type_keys(&mut state, "?");
    let last = screen::hidden_lines(&state);
    assert!(last > 0);

    type_keys(&mut state, "kj");
    assert_eq!(top(&state), 1);
    type_keys(&mut state, &"j".repeat(99));
    assert_eq!(top(&state), last);
    type_keys(&mut state, "k");
    assert_eq!(top(&state), last - 1);
    type_keys(&mut state, "gg");
    assert_eq!(top(&state), 0);
    type_keys(&mut state, "G");
    assert_eq!(top(&state), last);
    resize(&mut state, 90);

    assert_eq!((top(&state), cursor(&state)), (0, "1"));
}

#[test]
fn ctrl_c_quits_from_everywhere() {
    let mut state = state();
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    type_keys(&mut state, "?");
    let now = state.now.clone();

    let tasks = update(&mut state, Message::Key(ctrl_c), now);

    assert_eq!(tasks, [Task::Quit]);
}

#[test]
fn keys_do_nothing_before_a_board_is_open() {
    let mut state = state();
    state.board = None;

    state.next_board = Some(BoardId::new("7"));

    type_keys(&mut state, "jlGz");
    assert!(state.board.is_none());
}

#[test]
fn a_resize_keeps_the_cursor() {
    let mut state = state();
    type_keys(&mut state, "jj");
    let now = state.now.clone();

    update(&mut state, Message::Resize(Size::new(200, 60)), now);

    assert_eq!((state.size.width, cursor(&state)), (200, "2"));
}

#[test]
fn measures_time_in_both_directions() {
    let mut state = state();
    let start = state.now.instant;
    let later = start + Duration::from_secs(4);
    assert_eq!(state.time_to_or_since(later).as_secs(), 4);
    let mut now = state.now.clone();
    now.instant = later;

    update(&mut state, Message::Tick, now);

    assert_eq!(state.time_to_or_since(start).as_secs(), 4);
}

fn jira() -> Jira {
    Jira::signed_in_for_test(account().address.atlassian().unwrap())
}

pub fn account() -> Account {
    Account {
        address: Address::read("acme.atlassian.net").unwrap(),
        email: "me@acme.test".into(),
        expires: Date::constant(2027, 3, 1),
    }
}

pub fn attempt() -> SignInAttempt {
    SignInAttempt {
        site: account().address.atlassian().unwrap(),
        account: account(),
        token: Token::new("secret"),
        save_when_accepted: true,
    }
}

pub fn press(state: &mut State, code: KeyCode) -> Vec<Task> {
    let now = state.now.clone();
    let event = KeyEvent::new(code, KeyModifiers::NONE);
    update(state, Message::Key(event), now)
}

pub fn get(state: &mut State, message: Message) -> Vec<Task> {
    let now = state.now.clone();
    update(state, message, now)
}

pub fn wait(state: &mut State, seconds: u64) -> Vec<Task> {
    let mut now = state.now.clone();
    now.instant += Duration::from_secs(seconds);
    update(state, Message::Tick, now)
}

pub fn answer(
    state: &mut State,
    question: Question,
    result: Result<Answer, JiraError>,
) -> Vec<Task> {
    let session = state.asking.session;
    get(
        state,
        Message::Answered {
            session,
            question,
            result,
        },
    )
}

pub fn sign_in(state: &mut State, result: Result<(), JiraError>) -> Vec<Task> {
    let session = state.asking.session;
    let result = result.map(|()| Box::new((jira(), me())));
    get(state, Message::SignedIn { session, result })
}

fn remembered(board: Option<&str>) -> Remembered {
    Remembered {
        account: account(),
        board: board.map(BoardId::new),
    }
}

fn started(board: Option<&str>) -> State {
    let mut state = sample::state(80, 24);
    let token = Token::new("secret");
    let found = Message::RememberedLoaded(Some(remembered(board)), Some(token));
    assert_eq!(get(&mut state, found), [Task::Ask(Question::SignIn)]);
    state
}

fn names(ids: &[&str]) -> Vec<BoardName> {
    ids.iter()
        .map(|id| BoardName {
            id: BoardId::new(*id),
            name: Text::clean(id),
        })
        .collect()
}

fn with_id(id: &str) -> Board {
    Board {
        id: BoardId::new(id),
        ..board::board()
    }
}

fn seven() -> Question {
    Question::Board(BoardId::new("7"))
}

pub fn ids(ids: &[&str]) -> Vec<ItemId> {
    ids.iter().map(|id| ItemId::new(*id)).collect()
}

fn problem(state: &mut State) -> String {
    let sign_in = state.sign_in_window().expect("the sign-in window is open");
    sign_in.problem.clone().unwrap_or_default()
}

#[test]
fn opens_the_board_i_used_last() {
    let mut state = started(Some("7"));

    let tasks = sign_in(&mut state, Ok(()));
    assert_eq!(tasks, [Task::Ask(seven())]);
    let board = Answer::Board(Box::new(board::board()));
    let tasks = answer(&mut state, seven(), Ok(board));
    let remember = Task::Remember(remembered(Some("7")));
    assert_eq!(tasks, [remember, Task::Ask(Question::Order)]);
    let numbers = Answer::Order(ids(&["1", "2"]));
    let tasks = answer(&mut state, Question::Order, Ok(numbers));
    let items = Question::Items(ids(&["1", "2"]));
    assert_eq!(tasks, [Task::Ask(items.clone())]);
    let arrived = Answer::Items(ids(&["1", "2"]), vec![item("1", "open"), item("2", "open")]);
    let tasks = answer(&mut state, items, Ok(arrived));
    let rights = Question::Rights(ProjectId::new("LA"));
    assert_eq!(tasks, [Task::Ask(rights.clone())]);
    let may = Rights {
        move_items: true,
        assign: false,
        order: true,
    };
    let may = Answer::Rights(ProjectId::new("LA"), may);
    assert_eq!(answer(&mut state, rights, Ok(may)), []);

    assert_eq!((cursor(&state), state.place()), ("1", Place::Board));
    assert!(matches!(state.connection, Connection::Live { .. }));
    assert_eq!(state.board.unwrap().rights.len(), 1);
}

#[test]
fn asks_for_items_in_groups_of_a_hundred() {
    let mut state = state();
    state.board = Some(OpenBoard::new(board::board(), me(), state.now.instant));
    state.asking.last_checked = None;
    assert_eq!(wait(&mut state, 0), [Task::Ask(Question::Order)]);

    let all: Vec<_> = (0..650).map(|id| ItemId::new(id.to_string())).collect();
    let tasks = answer(&mut state, Question::Order, Ok(Answer::Order(all.clone())));

    let groups: Vec<_> = all
        .chunks(100)
        .map(|ids| Question::Items(ids.to_vec()))
        .collect();
    let expected: Vec<_> = groups[..4].iter().cloned().map(Task::Ask).collect();
    assert_eq!(tasks, expected);
    assert_eq!(wait(&mut state, 0), []);
    let failed = answer(&mut state, groups[1].clone(), Err(JiraError::NoConnection));
    assert_eq!(failed, []);
    let tasks = wait(&mut state, 10);
    assert!(tasks.contains(&Task::Ask(groups[1].clone())), "{tasks:?}");
    assert!(!tasks.contains(&Task::Ask(groups[0].clone())));
}

#[test]
fn looks_for_changes_ten_seconds_after_the_last_time() {
    let mut state = state();
    let rights = Question::Rights(ProjectId::new("LA"));
    assert_eq!(wait(&mut state, 9), [Task::Ask(rights)]);

    let tasks = wait(&mut state, 1);
    let check = Question::Check {
        known: ids(&["1", "11", "2", "3"]).into_iter().collect(),
        changed_by_me: vec![],
        minutes_back: 2,
    };
    assert_eq!(tasks, [Task::Ask(check.clone())]);
    assert_eq!(wait(&mut state, 60), []);
    let checked = Answer::Checked(Checked {
        started: state.now.instant,
        sprints: None,
        order: ids(&["2"]),
        items: vec![],
        gone: vec![],
    });
    assert_eq!(answer(&mut state, check, Ok(checked)), []);

    assert_eq!(
        state.time_to_or_since(state.asking.last_checked.unwrap()),
        Duration::ZERO
    );
    assert_eq!(cursor(&state), "2");
    let now = state.now.instant;
    assert_eq!(state.connection, Connection::Live { checked: now });
    assert_eq!(wait(&mut state, 9), []);
    assert_eq!(wait(&mut state, 1).len(), 1);
}

#[test]
fn tries_again_when_the_connection_is_lost() {
    let mut state = started(Some("7"));
    let lost = |state: &State, seconds| {
        let until = state.now.instant + Duration::from_secs(seconds);
        assert_eq!(state.connection, Connection::Lost { until });
    };

    assert_eq!(sign_in(&mut state, Err(JiraError::NoConnection)), []);
    lost(&state, 10);
    assert_eq!(wait(&mut state, 9), []);
    assert_eq!(wait(&mut state, 1), [Task::Ask(Question::SignIn)]);
    assert_eq!(state.connection, Connection::Connecting);
    sign_in(&mut state, Err(JiraError::NoConnection));
    lost(&state, 20);
    wait(&mut state, 20);
    let tasks = sign_in(&mut state, Ok(()));

    assert_eq!(tasks, [Task::Ask(seven())]);
}

#[test]
fn failures_at_the_same_moment_count_once() {
    let mut state = state();
    state.next_board = Some(BoardId::new("7"));
    wait(&mut state, 10);

    answer(&mut state, seven(), Err(JiraError::NoConnection));
    let lost = state.connection;
    let rights = Question::Rights(ProjectId::new("LA"));
    answer(&mut state, rights, Err(JiraError::NoConnection));

    assert_eq!(state.connection, lost);
}

#[test]
fn sends_nothing_while_jira_asks_to_wait() {
    let mut state = started(Some("7"));
    sign_in(&mut state, Ok(()));
    let slow = JiraError::SlowDown(Duration::from_secs(25));

    assert_eq!(answer(&mut state, seven(), Err(slow)), []);
    assert!(matches!(state.connection, Connection::Slowed { .. }));
    assert_eq!(wait(&mut state, 24), []);
    assert_eq!(wait(&mut state, 1), [Task::Ask(seven())]);
}

#[test]
fn a_refused_question_rests_for_a_minute() {
    let mut state = state();
    let rights = Question::Rights(ProjectId::new("LA"));
    assert_eq!(wait(&mut state, 0), [Task::Ask(rights.clone())]);

    let refused = JiraError::Refused(Text::clean("Not today."));
    assert_eq!(answer(&mut state, rights.clone(), Err(refused)), []);
    assert_eq!(message(&state), "Not today.");

    assert!(!wait(&mut state, 59).contains(&Task::Ask(rights.clone())));
    assert!(wait(&mut state, 1).contains(&Task::Ask(rights)));
}

#[test]
fn a_board_that_is_gone_opens_the_list() {
    let mut state = started(Some("7"));
    sign_in(&mut state, Ok(()));

    let tasks = answer(&mut state, seven(), Err(JiraError::NotFound));

    assert_eq!(tasks, [Task::Ask(Question::Boards)]);
    assert!(message(&state).contains("can't be opened"));
    assert_eq!(state.place(), Place::Boards);
}

#[test]
fn one_board_opens_without_asking() {
    let mut state = started(None);
    assert_eq!(sign_in(&mut state, Ok(())), [Task::Ask(Question::Boards)]);

    let one = Answer::Boards(names(&["7"]));
    let tasks = answer(&mut state, Question::Boards, Ok(one));
    assert!(tasks.contains(&Task::Ask(seven())));
    answer(
        &mut state,
        seven(),
        Ok(Answer::Board(Box::new(board::board()))),
    );

    assert_eq!(state.windows, Vec::new());
    type_keys(&mut state, "S");
    let one = Answer::Boards(names(&["7"]));
    answer(&mut state, Question::Boards, Ok(one));
    assert_eq!((state.place(), &state.next_board), (Place::Boards, &None));
    press(&mut state, KeyCode::Enter);
    assert!(state.windows.is_empty() && state.board.is_some());
}

#[test]
fn the_list_of_boards_closes_when_a_board_is_open() {
    let mut state = state();

    type_keys(&mut state, "S");
    assert_eq!(state.place(), Place::Boards);
    type_keys(&mut state, "q");

    assert_eq!((state.place(), state.message), (Place::Board, None));
}

#[test]
fn picks_a_board_from_the_list() {
    let mut state = started(None);
    sign_in(&mut state, Ok(()));
    let list = Answer::Boards(names(&["7", "8", "9"]));
    let details = |id| Question::BoardDetails(BoardId::new(id));

    let tasks = answer(&mut state, Question::Boards, Ok(list));
    assert_eq!(tasks, ["7", "8", "9"].map(|id| Task::Ask(details(id))));
    let eight = Answer::BoardDetails(Box::new(with_id("8")));
    assert_eq!(answer(&mut state, details("8"), Ok(eight)), []);
    type_keys(&mut state, "q");
    assert_eq!(message(&state), "Pick a board, or leave with ctrl-c");
    type_keys(&mut state, "2Ggg");
    type_keys(&mut state, "jjk");
    let list = state.board_list().unwrap();
    assert_eq!((list.selected, list.details.len()), (1, 1));
    let old = state.asking.session;

    let tasks = press(&mut state, KeyCode::Enter);

    let eight = Question::Board(BoardId::new("8"));
    assert_eq!(tasks, [Task::Ask(eight.clone())]);
    assert_eq!(state.windows, Vec::new());
    get(
        &mut state,
        Message::Answered {
            session: old,
            question: eight,
            result: Ok(Answer::Board(Box::new(with_id("7")))),
        },
    );
    assert!(state.board.is_none());
}

#[test]
fn another_board_replaces_the_open_one() {
    let mut state = state();
    type_keys(&mut state, "S");
    let list = Answer::Boards(names(&["7", "8"]));
    answer(&mut state, Question::Boards, Ok(list));
    type_keys(&mut state, "G");

    let tasks = press(&mut state, KeyCode::Enter);

    assert_eq!(tasks, [Task::Ask(Question::Board(BoardId::new("8")))]);
    assert!(state.board.is_none());
}

#[test]
fn starts_with_the_list_when_asked() {
    let mut state = sample::state(80, 24);
    state.start_with_board_list = true;
    let found = Message::RememberedLoaded(Some(remembered(Some("7"))), Some(Token::new("secret")));
    get(&mut state, found);

    assert_eq!(sign_in(&mut state, Ok(())), [Task::Ask(Question::Boards)]);
}

fn typed() -> State {
    let mut state = sample::state(80, 24);
    assert_eq!(get(&mut state, Message::RememberedLoaded(None, None)), []);
    assert_eq!(state.connection, Connection::SignedOut);
    assert_eq!(state.place(), Place::Text);
    type_keys(&mut state, "acme.atlassian.net");
    let address = account().address;
    let tasks = press(&mut state, KeyCode::Enter);
    assert_eq!(tasks, [Task::CheckSite(address.clone())]);
    get(&mut state, Message::SiteChecked(address, Ok(())));
    type_keys(&mut state, "me@acme.tess");
    press(&mut state, KeyCode::Backspace);
    type_keys(&mut state, "t");
    press(&mut state, KeyCode::Enter);
    get(&mut state, Message::Paste(PastedText("secret\n".into())));
    press(&mut state, KeyCode::Enter);
    type_keys(&mut state, "2027-03-01");
    let tasks = press(&mut state, KeyCode::Enter);
    assert_eq!(tasks, [Task::Ask(Question::SignIn)]);
    let attempt = SignInAttempt {
        site: account().address.atlassian().unwrap(),
        account: account(),
        token: Token::new("secret"),
        save_when_accepted: true,
    };
    assert_eq!(state.sign_in_attempt, Some(attempt));
    assert_eq!(state.connection, Connection::Connecting);
    state
}

#[test]
fn signs_in_and_keeps_the_token() {
    let mut state = typed();

    let tasks = sign_in(&mut state, Ok(()));

    let keep = Task::Keep(Token::new("secret"), remembered(None));
    assert_eq!(tasks, [keep, Task::Ask(Question::Boards)]);
    assert_eq!(
        (state.place(), &state.sign_in_attempt),
        (Place::Boards, &None)
    );
}

#[test]
fn says_why_i_could_not_sign_in() {
    let mut state = typed();
    assert_eq!(sign_in(&mut state, Err(JiraError::SignedOut)), []);
    assert!(problem(&mut state).contains("email or the token"));

    let mut state = typed();
    assert_eq!(sign_in(&mut state, Err(JiraError::NoConnection)), []);
    assert!(problem(&mut state).contains("No connection"));
    assert_eq!(state.connection, Connection::SignedOut);
    assert_eq!(wait(&mut state, 60), []);
    let again = press(&mut state, KeyCode::Enter);
    assert_eq!(again, [Task::Ask(Question::SignIn)]);
}

#[test]
fn stops_signing_in_with_esc() {
    let mut state = typed();
    let session = state.asking.session;
    type_keys(&mut state, "ignored");
    press(&mut state, KeyCode::Esc);

    let result = Ok(Box::new((jira(), me())));
    get(&mut state, Message::SignedIn { session, result });

    assert!(state.jira.is_none() && state.sign_in_attempt.is_none());
    assert_eq!(state.connection, Connection::SignedOut);
    for _ in 0..3 {
        press(&mut state, KeyCode::Esc);
        assert_eq!(state.message, None);
    }
    press(&mut state, KeyCode::Esc);
    assert!(message(&state).contains("first question"));
    assert_eq!(state.windows.len(), 1);
}

#[test]
fn keys_in_a_text_field_are_text() {
    let mut state = sample::state(80, 24);
    get(&mut state, Message::RememberedLoaded(None, None));
    type_keys(&mut state, "q2?S,gg");

    assert_eq!(state.sign_in_window().unwrap().address.text(), "q2?S,gg");
    let now = state.now.clone();
    let ctrl_x = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL);
    update(&mut state, Message::Key(ctrl_x), now);
    assert_eq!(message(&state), "ctrl-x does nothing here");
}

#[test]
fn asks_before_it_trusts_another_site() {
    let mut state = sample::state(80, 24);
    get(&mut state, Message::RememberedLoaded(None, None));
    type_keys(&mut state, "jira.acme.com");
    press(&mut state, KeyCode::Enter);
    let address = Address::read("jira.acme.com").unwrap();
    get(&mut state, Message::SiteChecked(address, Ok(())));

    assert_eq!(state.place(), Place::Question);
    type_keys(&mut state, "x");
    assert_eq!(message(&state), "Press y for yes, or n for no");
    type_keys(&mut state, "y");
    assert_eq!(state.sign_in_window().unwrap().step, Step::Email);
}

#[test]
fn another_site_gets_no_token_before_i_trust_it() {
    let mut state = sample::state(80, 24);
    get(&mut state, Message::RememberedLoaded(None, None));
    let address = Address::read("jira.acme.com").unwrap();
    let all = "me@acme.test\nsecret\n2027-03-01\n";

    type_keys(&mut state, "jira.acme.com");
    let mut tasks = press(&mut state, KeyCode::Enter);
    tasks.extend(get(
        &mut state,
        Message::SiteChecked(address.clone(), Ok(())),
    ));
    tasks.extend(type_keys(&mut state, "me@acme.test"));
    tasks.extend(get(&mut state, Message::Paste(PastedText(all.into()))));
    tasks.extend(wait(&mut state, 60));
    assert_eq!(tasks, [Task::CheckSite(address)]);
    assert_eq!(state.sign_in_window().unwrap().step, Step::Trust);
    assert!(state.sign_in_attempt.is_none());

    type_keys(&mut state, "n");
    assert_eq!(state.sign_in_window().unwrap().step, Step::Address);
}

#[test]
fn a_remembered_site_that_is_not_from_atlassian_is_asked_about_again() {
    let mut remembered = remembered(Some("7"));
    remembered.account.address = Address::read("jira.acme.com").unwrap();
    for token in [None, Some(Token::new("secret"))] {
        let mut state = sample::state(80, 24);
        let found = Message::RememberedLoaded(Some(remembered.clone()), token.clone());

        assert_eq!(get(&mut state, found), []);
        assert_eq!(wait(&mut state, 600), []);
        assert_eq!(state.sign_in_window().unwrap().step, Step::Trust);
        assert!(state.sign_in_attempt.is_none());

        let mut tasks = type_keys(&mut state, "y");
        if token.is_none() {
            assert_eq!(tasks, []);
            press(&mut state, KeyCode::Enter);
            type_keys(&mut state, "secret");
            press(&mut state, KeyCode::Enter);
            tasks = press(&mut state, KeyCode::Enter);
        }
        assert_eq!(tasks, [Task::Ask(Question::SignIn)]);
        let attempt = state.sign_in_attempt.unwrap();
        assert_eq!(attempt.site.address().host(), "jira.acme.com");
        assert_eq!(attempt.token, Token::new("secret"));
        assert_eq!(attempt.save_when_accepted, token.is_none());
    }
}

#[test]
fn another_site_is_asked_about_again_when_its_token_expires() {
    let mut state = state();
    let mut account = account();
    account.address = Address::read("jira.acme.com").unwrap();
    state.account = Some(account);
    wait(&mut state, 10);

    let rights = Question::Rights(ProjectId::new("LA"));
    answer(&mut state, rights, Err(JiraError::SignedOut));

    assert_eq!(state.sign_in_window().unwrap().step, Step::Trust);
}

#[test]
fn asks_whether_the_token_may_go_in_a_file() {
    let token = || Token::new("secret");
    let asked = || {
        let mut state = started(Some("7"));
        sign_in(&mut state, Ok(()));
        get(&mut state, Message::NoKeychain(token(), account()));
        type_keys(&mut state, "2");
        assert_eq!(state.windows, [Window::KeepInFile(token())]);
        state
    };

    let mut state = asked();
    let tasks = type_keys(&mut state, "y");
    assert_eq!(tasks, [Task::KeepInFile(token(), remembered(Some("7")))]);
    assert_eq!(state.windows, Vec::new());
    let mut state = asked();
    let tasks = type_keys(&mut state, "n");
    assert_eq!(tasks, [Task::KeepNowhere(remembered(Some("7")))]);
    assert_eq!(state.windows, Vec::new());
}

#[test]
fn asks_for_a_token_if_only_that_is_missing() {
    let mut state = sample::state(80, 24);
    get(
        &mut state,
        Message::RememberedLoaded(Some(remembered(Some("7"))), None),
    );

    assert_eq!(state.connection, Connection::SignedOut);
    assert_eq!(state.sign_in_window().unwrap().step, Step::Token);
    assert_eq!(problem(&mut state), "");
}

#[test]
fn a_token_that_expired_leaves_the_board_open() {
    let mut state = state();
    state.account = Some(account());
    state.board.as_mut().unwrap().me = person("old", "Old name");
    wait(&mut state, 10);
    let rights = Question::Rights(ProjectId::new("LA"));
    assert_eq!(answer(&mut state, rights, Err(JiraError::SignedOut)), []);
    assert_eq!(state.connection, Connection::SignedOut);
    assert!(problem(&mut state).contains("doesn't accept"));
    assert_eq!(wait(&mut state, 600), []);

    type_keys(&mut state, "new");
    press(&mut state, KeyCode::Enter);
    press(&mut state, KeyCode::Enter);
    let tasks = sign_in(&mut state, Ok(()));

    let keep = Task::Keep(Token::new("new"), remembered(Some("7")));
    assert_eq!((&tasks[0], tasks.len()), (&keep, 3), "{tasks:?}");
    assert_eq!(state.windows, Vec::new());
    assert_eq!(state.board.unwrap().me, me());
}

#[test]
fn another_account_starts_again() {
    for change in ["email", "site"] {
        let mut state = state();
        let mut old = account();
        if change == "email" {
            old.email = "old@acme.test".into();
        } else {
            old.address = Address::read("old.atlassian.net").unwrap();
        }
        state.account = Some(old);
        state.jira = None;
        state.sign_in_attempt = Some(SignInAttempt {
            site: account().address.atlassian().unwrap(),
            account: account(),
            token: Token::new("secret"),
            save_when_accepted: true,
        });

        sign_in(&mut state, Ok(()));

        assert!(state.board.is_none(), "{change}");
        assert_eq!(state.account, Some(account()));
    }
}

#[test]
fn a_remembered_token_that_is_refused_asks_for_another() {
    let mut state = started(Some("7"));

    assert_eq!(sign_in(&mut state, Err(JiraError::SignedOut)), []);

    assert_eq!(state.sign_in_window().unwrap().step, Step::Token);
    assert_eq!((state.windows.len(), &state.sign_in_attempt), (1, &None));
}

#[test]
fn a_window_opens_once_and_comes_on_top() {
    let mut state = state();
    type_keys(&mut state, "S?,?");

    let kinds = state.windows.iter().map(|window| match window {
        Window::Boards(_) => "boards",
        Window::Keys { .. } => "keys",
        Window::Account { .. } => "account",
        Window::SignIn(_)
        | Window::Card(_)
        | Window::Move(_)
        | Window::Form(_)
        | Window::KeepInFile(_) => "other",
    });
    assert_eq!(kinds.collect::<Vec<_>>(), ["boards", "account", "keys"]);
    type_keys(&mut state, "2");
    assert_eq!(state.windows, Vec::new());
}

#[test]
fn says_what_went_wrong_outside() {
    let mut state = state();
    get(&mut state, Message::NotSaved("The disk is full".into()));
    assert!(message(&state).contains("The disk is full"));
    get(&mut state, Message::Paste(PastedText("text".into())));
    assert_eq!(message(&state), "There is nothing to paste into here");
    assert_eq!(get(&mut state, Message::NoTerminal)[0], Task::Quit);
}

#[test]
fn trouble_at_jira_while_starting_keeps_the_token_and_tries_again() {
    for error in [
        JiraError::Unexpected,
        JiraError::NotFound,
        JiraError::NotAllowed(Text::clean("Not now.")),
    ] {
        let mut state = started(Some("7"));

        assert_eq!(sign_in(&mut state, Err(error.clone())), []);

        assert_eq!(message(&state), error.explain());
        assert_eq!(state.windows, Vec::new());
        assert_eq!(wait(&mut state, 60), [Task::Ask(Question::SignIn)]);
    }
}

#[test]
fn asks_for_the_boards_again_with_the_same_key() {
    let mut state = started(None);
    sign_in(&mut state, Ok(()));
    let none = Answer::Boards(vec![]);
    answer(&mut state, Question::Boards, Ok(none));

    assert_eq!(type_keys(&mut state, "S"), [Task::Ask(Question::Boards)]);
    assert_eq!(state.windows.len(), 1);
}

#[test]
fn another_account_closes_every_window_of_the_old_one() {
    let mut state = state();
    let mut old = account();
    old.address = Address::read("old.atlassian.net").unwrap();
    state.account = Some(old);
    let boards = BoardList {
        names: Some(names(&["7", "8"])),
        ..BoardList::default()
    };
    state.windows = vec![
        Window::Boards(boards),
        Window::Account { top: 0 },
        Window::KeepInFile(Token::new("old")),
    ];
    state.sign_in_attempt = Some(attempt());

    let tasks = sign_in(&mut state, Ok(()));

    assert!(tasks.contains(&Task::Ask(Question::Boards)));
    assert_eq!(state.windows, [Window::Boards(BoardList::default())]);
}

#[test]
fn a_new_token_replaces_the_question_about_the_old_one() {
    let mut state = state();
    state.account = Some(account());
    state.windows = vec![Window::KeepInFile(Token::new("old"))];
    state.sign_in_attempt = Some(attempt());

    sign_in(&mut state, Ok(()));

    assert_eq!(state.windows, Vec::new());
}

#[test]
fn a_question_only_takes_its_own_keys() {
    let mut state = sample::state(80, 24);
    get(&mut state, Message::RememberedLoaded(None, None));
    type_keys(&mut state, "jira.acme.com");
    press(&mut state, KeyCode::Enter);
    let address = Address::read("jira.acme.com").unwrap();
    get(&mut state, Message::SiteChecked(address, Ok(())));

    type_keys(&mut state, "S,?2");

    assert_eq!(state.windows.len(), 1);
    assert_eq!(message(&state), "Press y for yes, or n for no");
    press(&mut state, KeyCode::Esc);
    assert_eq!(state.sign_in_window().unwrap().step, Step::Address);
}

#[test]
fn picking_another_board_first_keeps_the_last_one_until_then() {
    let mut state = sample::state(80, 24);
    state.start_with_board_list = true;
    let known = remembered(Some("7"));
    get(&mut state, Message::RememberedLoaded(Some(known), None));
    type_keys(&mut state, "secret");
    press(&mut state, KeyCode::Enter);
    press(&mut state, KeyCode::Enter);

    let tasks = sign_in(&mut state, Ok(()));

    let keep = Task::Keep(Token::new("secret"), remembered(Some("7")));
    assert_eq!(tasks, [keep, Task::Ask(Question::Boards)]);
}

#[test]
fn the_board_stays_readable_after_the_token_expired() {
    let mut state = state();
    state.account = Some(account());
    let rights = Question::Rights(ProjectId::new("LA"));
    wait(&mut state, 10);
    answer(&mut state, rights, Err(JiraError::SignedOut));

    for _ in 0..3 {
        press(&mut state, KeyCode::Esc);
    }

    assert_eq!(state.windows, Vec::new());
    assert_eq!(message(&state), "You can still read. S signs in again");
    type_keys(&mut state, "j");
    assert_eq!(cursor(&state), "11");
    type_keys(&mut state, "S");
    assert_eq!(state.sign_in_window().unwrap().step, Step::Token);
}

#[test]
fn a_missing_keychain_of_another_account_no_longer_matters() {
    let mut state = state();
    state.account = Some(account());
    let old = Account {
        email: "old@acme.test".into(),
        ..account()
    };

    get(&mut state, Message::NoKeychain(Token::new("old"), old));

    assert_eq!(state.windows, Vec::new());
}

#[test]
fn another_account_can_sign_in_while_jira_does_not_answer() {
    for error in [JiraError::NotFound, JiraError::NoConnection] {
        let mut state = started(Some("7"));
        sign_in(&mut state, Err(error));

        assert_eq!(type_keys(&mut state, "S"), []);

        let sign_in = state.sign_in_window().unwrap();
        assert_eq!(sign_in.step, Step::Token);
        assert_eq!(sign_in.token.text(), "secret");
        assert_eq!(state.sign_in_attempt, None);
        assert_eq!(wait(&mut state, 600), []);
    }
}

#[test]
fn trouble_while_opening_a_board_tries_the_same_board_again() {
    let mut state = started(Some("7"));
    sign_in(&mut state, Ok(()));

    assert_eq!(answer(&mut state, seven(), Err(JiraError::Unexpected)), []);

    assert_eq!(state.windows, Vec::new());
    assert_eq!(message(&state), JiraError::Unexpected.explain());
    assert_eq!(wait(&mut state, 60), [Task::Ask(seven())]);
}

#[test]
fn keeps_the_open_board_when_another_one_cannot_load() {
    let with_list = || {
        let mut state = state();
        type_keys(&mut state, "S");
        let list = Answer::Boards(names(&["7", "8"]));
        answer(&mut state, Question::Boards, Ok(list));
        type_keys(&mut state, "j");
        state
    };
    let mut signed_out = with_list();
    signed_out.jira = None;
    let mut lost = with_list();
    lost.connection = Connection::Lost {
        until: lost.now.instant + Duration::from_secs(10),
    };

    for mut state in [signed_out, lost] {
        press(&mut state, KeyCode::Enter);

        assert!(state.board.is_some());
        assert!(message(&state).contains("when Jira answers"));
    }
}

#[test]
fn does_not_ask_twice_for_items_that_are_on_their_way() {
    let mut state = state();
    state.board = Some(OpenBoard::new(board::board(), me(), state.now.instant));
    let numbers: Vec<_> = (0..150).map(|id| id.to_string()).collect();
    let numbers: Vec<_> = numbers.iter().map(String::as_str).collect();
    state.board.as_mut().unwrap().order_loaded(ids(&numbers));
    let (first, second) = (ids(&numbers[..100]), ids(&numbers[100..]));
    let tasks = wait(&mut state, 0);
    let ask = |ids: &[ItemId]| Task::Ask(Question::Items(ids.to_vec()));
    assert_eq!(tasks, [ask(&first), ask(&second)]);

    let mut items: Vec<_> = numbers[..100].iter().map(|id| item(id, "open")).collect();
    items[0].subtasks = ids(&["500"]);
    let loaded = Answer::Items(first.clone(), items);
    let tasks = answer(&mut state, Question::Items(first), Ok(loaded));

    let items_asked = tasks
        .into_iter()
        .filter(|task| matches!(task, Task::Ask(Question::Items(_))));
    assert_eq!(items_asked.collect::<Vec<_>>(), [ask(&ids(&["500"]))]);
}
