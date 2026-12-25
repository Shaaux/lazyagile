use std::fs;

use httpmock::Method::POST;
use httpmock::MockServer;
use jiff::civil::Date;
use rules::BoardId;
use serde_json::{Value, json};
use tokio::time::timeout;

use super::*;
use crate::account::Account;
use crate::jira::Address;
use crate::state::{Connection, SignInAttempt, Step, Window, sample};
use crate::test_folder::TestFolder;

fn app(folder: &TestFolder, has_keychain: bool) -> App {
    let computer = folder.computer(has_keychain);
    App::new(sample::state(80, 24), move || computer)
}

fn settings(folder: &TestFolder) -> Value {
    let text = fs::read(folder.0.join("settings.json")).unwrap_or_default();
    serde_json::from_slice(&text).unwrap_or_default()
}

async fn until(app: &mut App, is_true: impl Fn(&State) -> bool) {
    let wait = async {
        while !is_true(&app.state) {
            assert!(app.next().await);
            tokio::task::yield_now().await;
        }
    };
    let waited = timeout(Duration::from_secs(5), wait).await;
    assert!(waited.is_ok(), "{:?}", app.state);
}

fn account(server: &MockServer) -> Account {
    Account {
        address: Address::unencrypted_for_test(&server.base_url()),
        email: "me@acme.test".into(),
        expires: Date::constant(2027, 3, 1),
    }
}

async fn sign_in(app: &mut App, server: &MockServer) {
    until(app, |state| !state.windows.is_empty()).await;
    app.state.sign_in_attempt = Some(SignInAttempt {
        site: account(server).address.confirmed_by_user(),
        account: account(server),
        token: Token::new("secret"),
        save_when_accepted: true,
    });
    app.state.connection = Connection::Connecting;
    app.sender.send(Message::Tick).unwrap();
    until(app, |state| state.jira.is_some()).await;
}

async fn on(server: &MockServer, path: &str, status: u16, answer: Value) {
    server
        .mock_async(|when, then| {
            when.path(path);
            then.status(status).json_body(answer);
        })
        .await;
}

async fn jira() -> MockServer {
    let server = MockServer::start_async().await;
    let me = json!({ "accountId": "me", "displayName": "Shaaux" });
    on(&server, "/rest/api/3/myself", 200, me).await;
    let boards = json!({ "values": [{ "id": 7, "name": "LA board" }], "isLast": true });
    on(&server, "/rest/agile/1.0/board", 200, boards).await;
    let configuration = json!({
        "name": "LA board",
        "columnConfig": { "columns": [{ "name": "To Do", "statuses": [{ "id": "1" }] }] }
    });
    let board = "/rest/agile/1.0/board/7";
    on(
        &server,
        &format!("{board}/configuration"),
        200,
        configuration,
    )
    .await;
    for missing in ["features", "sprint"] {
        let refusal = json!({ "errorMessages": ["No"], "errors": {} });
        on(&server, &format!("{board}/{missing}"), 400, refusal).await;
    }
    let statuses = json!([{ "id": "1", "name": "Open", "statusCategory": { "key": "new" } }]);
    on(&server, "/rest/api/3/status", 200, statuses).await;
    on(&server, "/rest/api/3/field", 200, json!([])).await;
    let backlog = json!({ "issues": [], "isLast": true });
    on(&server, "/rest/software/1.0/board/7/backlog", 200, backlog).await;
    let numbers = json!({ "issues": [{ "id": "1" }], "isLast": true });
    on(&server, "/rest/software/1.0/board/7/issue", 200, numbers).await;
    let rights = json!({ "permissions": { "TRANSITION_ISSUES": { "havePermission": true } } });
    on(&server, "/rest/api/3/mypermissions", 200, rights).await;
    let item = json!({ "issues": [{ "id": "1", "key": "LA-1", "fields": {
        "summary": "Invite someone",
        "issuetype": { "id": "5", "name": "Story" },
        "project": { "id": "10002" },
        "status": { "id": "1" },
        "updated": "2026-12-24T13:00:00.000+0100"
    }}]});
    server
        .mock_async(|when, then| {
            when.method(POST).path("/rest/api/3/issue/bulkfetch");
            then.status(200).json_body(item);
        })
        .await;
    server
}

fn is_loaded(state: &State) -> bool {
    let loaded =
        |open: &crate::board::OpenBoard| open.items().count() == 1 && open.rights.len() == 1;
    state.board.as_ref().is_some_and(loaded)
}

#[tokio::test]
async fn signs_in_once_and_opens_the_only_board() {
    let (server, folder) = (jira().await, TestFolder::new());
    let mut app = app(&folder, true);

    sign_in(&mut app, &server).await;
    until(&mut app, is_loaded).await;

    assert!(matches!(app.state.connection, Connection::Live { .. }));
    assert_eq!(app.state.windows, Vec::new());
    app.finish_saving().unwrap();
    assert_eq!(settings(&folder)["board"], json!("7"));
    assert!(!folder.0.join("token.json").exists());
}

#[tokio::test]
async fn keeps_the_token_in_a_file_after_asking() {
    let (server, folder) = (jira().await, TestFolder::new());
    let mut app = app(&folder, false);
    sign_in(&mut app, &server).await;
    let asks = |state: &State| {
        let is_question = |window: &Window| matches!(window, Window::KeepInFile(_));
        state.windows.iter().any(is_question)
    };
    until(&mut app, asks).await;
    assert!(!folder.0.join("token.json").exists());

    let remembered = Remembered {
        account: account(&server),
        board: None,
    };
    app.state.windows.clear();
    app.start_task(Task::KeepInFile(Token::new("secret"), remembered));
    app.finish_saving().unwrap();

    let kept = folder.computer(false).load_token(&account(&server));
    assert_eq!(kept, Some(Token::new("secret")));
    assert_eq!(settings(&folder)["email"], json!("me@acme.test"));
}

#[tokio::test]
async fn finds_changes_later() {
    let (server, folder) = (jira().await, TestFolder::new());
    let mut app = app(&folder, true);
    sign_in(&mut app, &server).await;
    until(&mut app, is_loaded).await;

    let earlier = app
        .state
        .asking
        .last_checked
        .unwrap()
        .checked_sub(Duration::from_secs(10));
    app.state.asking.last_checked = earlier;
    app.sender.send(Message::Tick).unwrap();

    until(&mut app, |state| state.asking.last_checked != earlier).await;
    assert!(is_loaded(&app.state));
}

#[tokio::test]
async fn lists_boards_with_their_columns() {
    let (server, folder) = (jira().await, TestFolder::new());
    let mut app = app(&folder, true);
    sign_in(&mut app, &server).await;
    until(&mut app, is_loaded).await;

    app.state.windows = vec![Window::Boards(crate::state::BoardList::default())];
    app.sender.send(Message::Tick).unwrap();

    until(&mut app, |state| match state.windows.as_slice() {
        [Window::Boards(list)] => list.details.contains_key(&BoardId::new("7")),
        _ => false,
    })
    .await;
}

#[tokio::test]
async fn says_so_if_a_site_is_not_jira() {
    let (server, folder) = (jira().await, TestFolder::new());
    let mut app = app(&folder, true);
    until(&mut app, |state| !state.windows.is_empty()).await;
    let address = account(&server).address;
    if let [Window::SignIn(sign_in)] = app.state.windows.as_mut_slice() {
        sign_in.address_in_question = Some(address.clone());
        sign_in.waiting = true;
    }

    app.start_task(Task::CheckSite(address));

    until(&mut app, |state| match state.windows.as_slice() {
        [Window::SignIn(sign_in)] => sign_in.step == Step::Address && sign_in.problem.is_some(),
        _ => false,
    })
    .await;
}

#[tokio::test]
async fn remembers_me_the_next_time() {
    let folder = TestFolder::new();
    let account = Account {
        address: Address::read("acme.atlassian.net").unwrap(),
        email: "me@acme.test".into(),
        expires: Date::constant(2027, 3, 1),
    };
    let computer = folder.computer(false);
    computer
        .keep_token_in_file(&account, &Token::new("secret"))
        .unwrap();
    let remembered = Remembered {
        account: account.clone(),
        board: Some(BoardId::new("7")),
    };
    computer.remember(&remembered).unwrap();

    let found = do_job(&computer, Job::Read);

    let Some(Message::RememberedLoaded(who, token)) = found else {
        panic!("{found:?}");
    };
    assert_eq!((who, token), (Some(remembered), Some(Token::new("secret"))));
}

#[tokio::test]
async fn says_so_if_it_cannot_save() {
    let folder = TestFolder::new();
    fs::write(&folder.0, "a file where the folder should be").unwrap();
    let mut app = app(&folder, false);
    until(&mut app, |state| !state.windows.is_empty()).await;
    let server = MockServer::start_async().await;
    let remembered = Remembered {
        account: account(&server),
        board: None,
    };

    app.start_task(Task::Remember(remembered));

    until(&mut app, |state| state.message.is_some()).await;
    fs::remove_file(&folder.0).unwrap();
}

#[tokio::test]
async fn ends_when_the_terminal_is_gone() {
    let folder = TestFolder::new();
    let mut app = app(&folder, false);
    until(&mut app, |state| !state.windows.is_empty()).await;

    app.sender().send(Message::NoTerminal).unwrap();

    assert!(!app.next().await);
}

#[tokio::test]
async fn a_token_that_may_not_be_kept_leaves_no_older_one_behind() {
    let (server, folder) = (MockServer::start_async().await, TestFolder::new());
    let mut app = app(&folder, false);
    until(&mut app, |state| !state.windows.is_empty()).await;
    folder
        .computer(false)
        .keep_token_in_file(&account(&server), &Token::new("old"))
        .unwrap();
    let remembered = Remembered {
        account: account(&server),
        board: None,
    };

    app.start_task(Task::KeepNowhere(remembered));
    app.finish_saving().unwrap();

    assert_eq!(folder.computer(false).load_token(&account(&server)), None);
    assert_eq!(settings(&folder)["email"], json!("me@acme.test"));
}

#[tokio::test]
async fn says_after_quitting_that_saving_failed() {
    let (server, folder) = (MockServer::start_async().await, TestFolder::new());
    fs::write(&folder.0, "a file where the folder should be").unwrap();
    let mut app = app(&folder, false);
    until(&mut app, |state| !state.windows.is_empty()).await;
    let remembered = Remembered {
        account: account(&server),
        board: None,
    };

    app.start_task(Task::Remember(remembered));
    let result = app.finish_saving();

    fs::remove_file(&folder.0).unwrap();
    assert!(result.is_err());
}

#[tokio::test]
async fn says_after_quitting_that_the_token_was_not_kept() {
    let (server, folder) = (MockServer::start_async().await, TestFolder::new());
    let remembered = Remembered {
        account: account(&server),
        board: None,
    };
    let mut unasked = app(&folder, false);
    until(&mut unasked, |state| !state.windows.is_empty()).await;
    unasked.start_task(Task::Keep(Token::new("secret"), remembered));

    let result = unasked.finish_saving();

    assert!(result.unwrap_err().contains("asks for your token"));
    assert_eq!(settings(&folder)["email"], json!("me@acme.test"));

    let mut unanswered = app(&folder, false);
    let question = Window::KeepInFile(Token::new("secret"));
    unanswered.state.windows = vec![question];
    assert!(unanswered.finish_saving().is_err());
}

#[tokio::test]
async fn a_newer_token_replaces_the_one_in_the_file_without_asking() {
    let (server, folder) = (MockServer::start_async().await, TestFolder::new());
    let (account, computer) = (account(&server), folder.computer(false));
    computer
        .keep_token_in_file(&account, &Token::new("old"))
        .unwrap();
    let remembered = Remembered {
        account: account.clone(),
        board: None,
    };

    let answer = do_job(&computer, Job::Keep(Token::new("new"), remembered));

    assert!(answer.is_none(), "{answer:?}");
    assert_eq!(computer.load_token(&account), Some(Token::new("new")));
}

#[test]
fn a_keychain_that_keeps_waiting_does_not_hold_up_quitting() {
    let (unlock, unlocked) = mpsc::channel::<()>();
    let app = App::new(sample::state(80, 24), move || {
        unlocked.recv().ok();
        Computer::with_folder_and_keychain(None, None)
    });

    assert_eq!(app.finish_saving(), Ok(()));
    drop(unlock);
}
