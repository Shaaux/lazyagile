use reqwest::StatusCode;
use rules::{FieldId, ItemId, Kind, KindId, Level, ProjectId, StatusId, Text, first_stop};

use super::*;
use crate::board::sample;
use crate::change::{Answer, Change, Field, FieldKind, Side, Target, Value as Answered};
use crate::jira::{ChangeError, JiraError};

const ITEM: &str = "/rest/api/3/issue/1";
const MOVES: &str = "/rest/api/3/issue/1/transitions";

/// Item 1 is open, and Jira allows these moves.
async fn on_item(server: &MockServer, moves: Value) {
    on_status(server, "open").await;
    on_get(server, MOVES, json!({ "transitions": moves })).await;
}

async fn on_status(server: &MockServer, status: &str) {
    let answer = json!({ "fields": { "status": { "id": status } } });
    server
        .mock_async(|when, then| {
            when.method(GET).path(ITEM).query_param("fields", "status");
            then.status(200).json_body(answer);
        })
        .await;
}

async fn on_values(server: &MockServer, names: &str, values: Value) {
    server
        .mock_async(|when, then| {
            when.method(GET).path(ITEM).query_param("fields", names);
            then.status(200).json_body(json!({ "fields": values }));
        })
        .await;
}

async fn refuse(server: &MockServer, method: httpmock::Method, path: &str, answer: Value) {
    server
        .mock_async(|when, then| {
            when.method(method)
                .path(path)
                .query_param("preferFieldAssociatedErrors", "true");
            then.status(400).json_body(answer);
        })
        .await;
}

fn step(id: &str, to: &str, fields: &Value) -> Value {
    json!({ "id": id, "name": "Go", "to": { "id": to }, "fields": fields })
}

fn required(name: &str, schema: &Value) -> Value {
    json!({ "required": true, "hasDefaultValue": false, "name": name, "schema": schema })
}

fn date(on_move: bool) -> Field {
    field("duedate", "Due date", FieldKind::Date, on_move)
}

fn field(id: &str, name: &str, kind: FieldKind, on_move: bool) -> Field {
    Field {
        id: FieldId::new(id),
        name: Text::clean(name),
        kind,
        on_move,
    }
}

fn move_to(to: Target, answers: Vec<Answer>) -> Change {
    Change::Move {
        item: ItemId::new("1"),
        to,
        answers,
    }
}

async fn save(server: &MockServer, change: Change) -> Result<Option<StatusId>, ChangeError> {
    let (board, me) = (sample::board(), sample::me());
    jira(server).save(&change, &board, &me).await
}

fn refused(reason: &str) -> ChangeError {
    ChangeError::Jira(JiraError::Refused(Text::clean(reason)))
}

#[tokio::test]
async fn picks_the_first_status_of_the_column_that_jira_allows() {
    let server = MockServer::start_async().await;
    let moves = json!([
        step("5", "done", &json!({})),
        step("6", "testing", &json!({}))
    ]);
    on_item(&server, moves).await;
    let body = json!({ "transition": { "id": "6" }, "fields": {} });
    let sent = on_post(&server, MOVES, body, json!({})).await;

    let saved = save(&server, move_to(Target::Column(1), vec![])).await;

    assert_eq!(saved, Ok(Some(StatusId::new("testing"))));
    sent.assert_async().await;
}

#[tokio::test]
async fn says_that_jira_does_not_allow_a_move() {
    let server = MockServer::start_async().await;
    on_item(&server, json!([step("5", "testing", &json!({}))])).await;

    let to = Target::Status(StatusId::new("done"));

    assert_eq!(
        save(&server, move_to(to, vec![])).await,
        Err(refused("Jira doesn't allow this move"))
    );
}

#[tokio::test]
async fn an_item_that_is_already_there_is_saved() {
    let server = MockServer::start_async().await;
    on_status(&server, "testing").await;
    on_get(&server, MOVES, json!({ "transitions": [] })).await;

    let saved = save(&server, move_to(Target::Column(1), vec![])).await;

    assert_eq!(saved, Ok(Some(StatusId::new("testing"))));
}

#[tokio::test]
async fn asks_for_required_fields_that_are_empty() {
    let server = MockServer::start_async().await;
    let text = || json!({ "type": "string" });
    let mut with_default = required("Team", &text());
    with_default["hasDefaultValue"] = json!(true);
    let mut optional = required("Note", &text());
    optional["required"] = json!(false);
    let fields = json!({
        "a_reason": required("Reason", &text()),
        "b_filled": required("Filled", &text()),
        "c_team": with_default,
        "d_note": optional
    });
    on_item(&server, json!([step("5", "done", &fields)])).await;
    let values = json!({ "a_reason": " ", "b_filled": "yes" });
    on_values(&server, "a_reason,b_filled", values).await;

    let error = save(&server, move_to(Target::Column(2), vec![])).await;

    let reason = field("a_reason", "Reason", FieldKind::Line, true);
    assert_eq!(
        error,
        Err(ChangeError::NeedsFields(Text::default(), vec![reason]))
    );
}

#[tokio::test]
async fn asks_only_for_what_i_did_not_answer() {
    let server = MockServer::start_async().await;
    let text = json!({ "type": "string" });
    let fields = json!({ "a": required("A", &text), "b": required("B", &text) });
    on_item(&server, json!([step("5", "done", &fields)])).await;
    on_values(&server, "b", json!({ "b": null })).await;
    let answer = Answer {
        field: field("a", "A", FieldKind::Line, true),
        value: Answered::Text("yes".into()),
    };

    let error = save(&server, move_to(Target::Column(2), vec![answer])).await;

    let b = field("b", "B", FieldKind::Line, true);
    assert_eq!(
        error,
        Err(ChangeError::NeedsFields(Text::default(), vec![b]))
    );
}

#[tokio::test]
async fn sends_answers_with_the_move_or_before_it() {
    let server = MockServer::start_async().await;
    let reason = required("Reason", &json!({ "type": "string" }));
    on_item(
        &server,
        json!([step("5", "done", &json!({ "reason": reason }))]),
    )
    .await;
    let first = json!({ "fields": { "duedate": "2026-12-31" } });
    let on_item = on_put(&server, ITEM, first).await;
    let body = json!({ "transition": { "id": "5" }, "fields": { "reason": "Shipped" } });
    let sent = on_post(&server, MOVES, body, json!({})).await;
    let answers = vec![
        Answer {
            field: field("reason", "Reason", FieldKind::Line, true),
            value: Answered::Text("Shipped".into()),
        },
        Answer {
            field: date(false),
            value: Answered::Text("2026-12-31".into()),
        },
    ];

    let saved = save(&server, move_to(Target::Column(2), answers)).await;

    assert_eq!(saved, Ok(Some(StatusId::new("done"))));
    on_item.assert_async().await;
    sent.assert_async().await;
}

#[tokio::test]
async fn asks_for_a_field_that_jira_only_names_when_it_refuses() {
    let named = json!({ "errorMessages": [], "errors": { "duedate": "Due date is required" } });
    let due = required("Due date", &json!({ "type": "date" }));
    let mut optional = due.clone();
    optional["required"] = json!(false);
    for (on_move, fields) in [(true, json!({ "duedate": optional })), (false, json!({}))] {
        let server = MockServer::start_async().await;
        on_item(&server, json!([step("5", "done", &fields)])).await;
        refuse(&server, POST, MOVES, named.clone()).await;
        let meta = json!({ "fields": { "duedate": due } });
        let asked = on_get(&server, "/rest/api/3/issue/1/editmeta", meta).await;

        let error = save(&server, move_to(Target::Column(2), vec![])).await;

        assert_eq!(asked.calls_async().await, usize::from(!on_move));
        let reason = Text::clean("Due date is required");
        assert_eq!(
            error,
            Err(ChangeError::NeedsFields(reason, vec![date(on_move)]))
        );
    }
}

#[tokio::test]
async fn shows_the_reason_if_there_is_nothing_to_ask() {
    let unknown = json!({ "errors": { "secret": "Secret is required" } });
    let hard = json!({ "errors": { "sprint": "Sprint is required" } });
    let vague = json!({ "errorMessages": ["Not now!"] });
    for (answer, reason) in [
        (
            unknown,
            "Secret is required. If something has to be filled in first, do that in Jira",
        ),
        (hard, "Sprint is required. Fill in Sprint in Jira first"),
        (
            vague,
            "Not now! If something has to be filled in first, do that in Jira",
        ),
    ] {
        let server = MockServer::start_async().await;
        on_item(&server, json!([step("5", "done", &json!({}))])).await;
        refuse(&server, POST, MOVES, answer).await;
        let sprint = required("Sprint", &json!({ "type": "array", "items": "json" }));
        let meta = json!({ "fields": { "sprint": sprint } });
        on_get(&server, "/rest/api/3/issue/1/editmeta", meta).await;

        let error = save(&server, move_to(Target::Column(2), vec![])).await;

        assert_eq!(error, Err(refused(reason)));
    }
}

#[tokio::test]
async fn knows_what_kind_of_answer_a_field_needs() {
    let server = MockServer::start_async().await;
    let text = |custom: &str| json!({ "type": "string", "custom": custom });
    let mut size = required("Size", &json!({ "type": "option" }));
    size["allowedValues"] =
        json!([{ "id": "1", "value": "Small" }, { "id": "3", "name": "Big", "value": "L" }]);
    let mut parts = required("Parts", &json!({ "type": "array", "items": "component" }));
    parts["allowedValues"] = json!([{ "id": "2", "name": "Web" }]);
    let fields = json!({
        "a": required("a", &text("x:textfield")),
        "b": required("b", &text("x:textarea")),
        "c": required("c", &json!({ "type": "string", "system": "description" })),
        "d": required("d", &json!({ "type": "number" })),
        "e": required("e", &json!({ "type": "user" })),
        "f": size,
        "g": parts,
        "h": required("h", &json!({ "type": "option" }))
    });
    on_item(&server, json!([step("5", "done", &fields)])).await;
    let choice = |id: &str, name| crate::change::Choice {
        id: id.into(),
        name: Text::clean(name),
    };

    let found = jira(&server).moves(&ItemId::new("1")).await.unwrap();

    assert_eq!(found.status, StatusId::new("open"));
    let kinds: Vec<_> = found
        .moves
        .first()
        .unwrap()
        .fields()
        .map(|field| field.kind.clone())
        .collect();
    assert_eq!(
        kinds,
        [
            FieldKind::Line,
            FieldKind::Paragraph,
            FieldKind::Paragraph,
            FieldKind::Number,
            FieldKind::Person,
            FieldKind::OneOf(vec![choice("1", "Small"), choice("3", "Big")]),
            FieldKind::SeveralOf(vec![choice("2", "Web")]),
            FieldKind::Unsupported,
        ]
    );
}

#[tokio::test]
async fn sends_every_kind_of_answer_as_jira_wants_it() {
    let server = MockServer::start_async().await;
    on_item(&server, json!([step("5", "done", &json!({}))])).await;
    let answers = [
        ("a", FieldKind::Number, Answered::Number(2.5)),
        ("b", FieldKind::Paragraph, Answered::Text("Hi".into())),
        ("c", FieldKind::OneOf(vec![]), chosen(&["1"])),
        ("d", FieldKind::SeveralOf(vec![]), chosen(&["1", "2"])),
        ("e", FieldKind::Person, chosen(&["ann"])),
    ];
    let answers = answers.map(|(id, kind, value)| Answer {
        field: field(id, id, kind, false),
        value,
    });
    let body = json!({ "fields": {
        "a": 2.5,
        "b": { "type": "doc", "version": 1, "content": [
            { "type": "paragraph", "content": [{ "type": "text", "text": "Hi" }] }
        ]},
        "c": { "id": "1" },
        "d": [{ "id": "1" }, { "id": "2" }],
        "e": { "accountId": "ann" }
    }});
    let sent = on_put(&server, ITEM, body).await;
    let body = json!({ "transition": { "id": "5" }, "fields": {} });
    on_post(&server, MOVES, body, json!({})).await;

    let saved = save(&server, move_to(Target::Column(2), answers.into())).await;

    assert_eq!(saved, Ok(Some(StatusId::new("done"))));
    sent.assert_async().await;
}

fn chosen(ids: &[&str]) -> Answered {
    Answered::Chosen(ids.iter().map(ToString::to_string).collect())
}

#[tokio::test]
async fn moves_to_a_sprint_or_the_backlog() {
    let server = MockServer::start_async().await;
    let body = json!({ "issues": ["1"] });
    let paths = [
        "/rest/agile/1.0/sprint/15/issue",
        "/rest/agile/1.0/backlog/issue",
        "/rest/agile/1.0/backlog/7/issue",
    ];
    let mut sent = vec![];
    for path in paths {
        sent.push(on_post(&server, path, body.clone(), json!({})).await);
    }

    let sprint = Target::Sprint(rules::SprintId::new("15"));
    assert_eq!(save(&server, move_to(sprint, vec![])).await, Ok(None));
    let backlog = move_to(Target::Backlog, vec![]);
    assert_eq!(save(&server, backlog.clone()).await, Ok(None));
    let mut board = sample::board();
    board.sprints = None;
    let saved = jira(&server).save(&backlog, &board, &sample::me()).await;
    assert_eq!(saved, Ok(None));

    for request in sent {
        request.assert_async().await;
    }
}

#[tokio::test]
async fn changes_the_place() {
    for (side, name) in [
        (Side::Before, "rankBeforeIssue"),
        (Side::After, "rankAfterIssue"),
    ] {
        let server = MockServer::start_async().await;
        let body = json!({ "issues": ["1"], name: "2" });
        let sent = on_put(&server, "/rest/agile/1.0/issue/rank", body).await;

        assert_eq!(save(&server, rank(side)).await, Ok(None));
        sent.assert_async().await;
    }
}

fn rank(side: Side) -> Change {
    Change::Rank {
        item: ItemId::new("1"),
        next_to: ItemId::new("2"),
        side,
    }
}

#[tokio::test]
async fn finds_a_refusal_inside_a_good_answer() {
    for (status, errors, expected) in [
        (400, json!(["No rank here"]), Err(refused("No rank here"))),
        (400, json!([]), Err(refused("Jira gave no reason"))),
        (200, json!([]), Ok(None)),
    ] {
        let server = MockServer::start_async().await;
        server
            .mock_async(|when, then| {
                when.path_includes("/rest/agile/1.0/");
                then.status(StatusCode::MULTI_STATUS.as_u16())
                    .json_body(json!({ "entries": [
                        { "issueId": 1, "status": status, "errors": errors }
                    ]}));
            })
            .await;

        assert_eq!(save(&server, rank(Side::After)).await, expected);
        let backlog = move_to(Target::Backlog, vec![]);
        assert_eq!(save(&server, backlog).await, expected);
    }
}

#[tokio::test]
async fn assigns_only_what_nobody_has() {
    let assign = || Change::AssignToMe {
        item: ItemId::new("1"),
    };
    let body = json!({ "accountId": "me" });
    let ann = json!({ "accountId": "ann", "displayName": "Ann" });
    let me = json!({ "accountId": "me", "displayName": "Shaaux" });
    for (person, expected, sent) in [
        (Value::Null, Ok(None), 1),
        (me, Ok(None), 0),
        (ann, Err(refused("Ann already has it")), 0),
    ] {
        let server = MockServer::start_async().await;
        on_values(&server, "assignee", json!({ "assignee": person })).await;
        let assigned = on_put(&server, "/rest/api/3/issue/1/assignee", body.clone()).await;

        assert_eq!(save(&server, assign()).await, expected);
        assert_eq!(assigned.calls_async().await, sent);
    }
}

#[tokio::test]
async fn a_refused_change_does_not_sign_me_out() {
    let server = MockServer::start_async().await;
    i_am_me(&server).await;
    server
        .mock_async(|when, then| {
            when.method(POST);
            then.status(401);
        })
        .await;

    let error = save(&server, move_to(Target::Backlog, vec![])).await;

    let not_allowed = matches!(error, Err(ChangeError::Jira(JiraError::NotAllowed(_))));
    assert!(not_allowed, "{error:?}");
}

#[tokio::test]
async fn reads_the_workflow() {
    let server = MockServer::start_async().await;
    let question = json!({ "projectAndIssueTypes": [{ "projectId": "1", "issueTypeId": "5" }] });
    let answer = json!({
        "statuses": [
            { "id": "open", "statusReference": "a" },
            { "id": "doing", "statusReference": "b" },
            { "id": "done", "statusReference": "c" }
        ],
        "workflows": [{ "transitions": [
            { "type": "INITIAL", "toStatusReference": "a", "links": [] },
            { "type": "GLOBAL", "toStatusReference": "a" },
            { "type": "DIRECTED", "toStatusReference": "b",
              "links": [{ "fromStatusReference": "a", "fromPort": 1 }] },
            { "type": "DIRECTED", "toStatusReference": "c",
              "links": [{ "fromStatusReference": "b" }, { "fromStatusReference": "gone" }] },
            { "type": "GLOBAL", "toStatusReference": "gone" },
            { "type": "GLOBAL" }
        ]}]
    });
    on_post(&server, "/rest/api/3/workflows", question, answer).await;
    let kind = Kind {
        id: KindId::new("5"),
        name: Text::clean("Story"),
        level: Level::Item,
    };

    let workflow = jira(&server)
        .workflow(&ProjectId::new("1"), &kind)
        .await
        .unwrap();

    let status = StatusId::new;
    assert_eq!(
        workflow.moves,
        [
            (None, status("open")),
            (Some(status("open")), status("doing")),
            (Some(status("doing")), status("done")),
        ]
    );
    let first = first_stop(&workflow, &status("open"), &status("done"));
    assert_eq!(first, Some(status("doing")));
}

/// Sends an answer that belongs to the item first, then moves it.
fn move_with_date() -> Change {
    let answer = Answer {
        field: date(false),
        value: Answered::Text("2026-12-31".into()),
    };
    move_to(Target::Column(2), vec![answer])
}

#[tokio::test]
async fn does_not_move_an_item_that_refused_my_answer() {
    let server = MockServer::start_async().await;
    on_item(&server, json!([step("5", "done", &json!({}))])).await;
    let named = json!({ "errors": { "duedate": "Too late" } });
    refuse(&server, PUT, ITEM, named).await;
    let due = required("Due date", &json!({ "type": "date" }));
    let meta = json!({ "fields": { "duedate": due } });
    on_get(&server, "/rest/api/3/issue/1/editmeta", meta).await;
    let moved = on_post(&server, MOVES, json!({}), json!({})).await;

    let error = save(&server, move_with_date()).await;

    let again = ChangeError::NeedsFields(Text::clean("Too late"), vec![date(false)]);
    assert_eq!(error, Err(again));
    assert_eq!(moved.calls_async().await, 0);
}

/// Without knowing the fields, a refusal would look final.
#[tokio::test]
async fn waits_when_jira_asks_for_it_between_a_refusal_and_its_fields() {
    let server = MockServer::start_async().await;
    on_item(&server, json!([step("5", "done", &json!({}))])).await;
    let named = json!({ "errors": { "duedate": "Fill it in" } });
    refuse(&server, POST, MOVES, named).await;
    server
        .mock_async(|when, then| {
            when.path("/rest/api/3/issue/1/editmeta");
            then.status(429).header("Retry-After", "20");
        })
        .await;

    let error = save(&server, move_to(Target::Column(2), vec![])).await;

    let wait = JiraError::SlowDown(std::time::Duration::from_secs(20));
    assert_eq!(error, Err(ChangeError::Jira(wait)));
}

/// Then the app doesn't know whether the change arrived, and must find out.
#[tokio::test]
async fn a_broken_answer_is_never_a_refusal() {
    let assign = Change::AssignToMe {
        item: ItemId::new("1"),
    };
    for (change, method, path) in [
        (move_with_date(), GET, ITEM),
        (move_with_date(), GET, MOVES),
        (move_with_date(), PUT, ITEM),
        (move_with_date(), POST, MOVES),
        (rank(Side::After), PUT, "/rest/agile/1.0/issue/rank"),
        (
            move_to(Target::Backlog, vec![]),
            POST,
            "/rest/agile/1.0/backlog/issue",
        ),
        (assign.clone(), GET, ITEM),
        (assign, PUT, "/rest/api/3/issue/1/assignee"),
    ] {
        let server = MockServer::start_async().await;
        let name = format!("{method} {path}");
        server
            .mock_async(|when, then| {
                when.method(method).path(path);
                then.status(500);
            })
            .await;
        on_item(&server, json!([step("5", "done", &json!({}))])).await;
        on_values(&server, "assignee", json!({ "assignee": null })).await;
        server
            .mock_async(|when, then| {
                when.any_request();
                then.status(204);
            })
            .await;

        let error = save(&server, change).await;

        let broken = ChangeError::Jira(JiraError::Unexpected);
        assert_eq!(error, Err(broken), "{name}");
    }
}

/// The first request finds what is missing, and the second what it needs.
#[tokio::test]
async fn a_broken_answer_about_fields_is_never_a_refusal() {
    let reason = required("Reason", &json!({ "type": "string" }));
    for fields in [json!({ "reason": reason }), json!({})] {
        let server = MockServer::start_async().await;
        on_item(&server, json!([step("5", "done", &fields)])).await;
        let named = json!({ "errors": { "duedate": "Fill it in" } });
        refuse(&server, POST, MOVES, named).await;
        server
            .mock_async(|when, then| {
                when.method(GET);
                then.status(500);
            })
            .await;

        let error = save(&server, move_to(Target::Column(2), vec![])).await;

        assert_eq!(error, Err(ChangeError::Jira(JiraError::Unexpected)));
    }
}

#[tokio::test]
async fn shows_the_reason_if_i_may_not_see_the_fields() {
    let server = MockServer::start_async().await;
    on_item(&server, json!([step("5", "done", &json!({}))])).await;
    let named = json!({ "errors": { "duedate": "Fill it in!" } });
    refuse(&server, POST, MOVES, named).await;

    // The stand-in for Jira answers 404.
    let error = save(&server, move_to(Target::Column(2), vec![])).await;

    let expected = "Fill it in! If something has to be filled in first, do that in Jira";
    assert_eq!(error, Err(refused(expected)));
}
