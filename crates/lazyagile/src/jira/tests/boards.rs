use rules::{BoardId, Estimate, FieldId, Group, ProjectId, Rights};

use super::*;
use crate::jira::JiraError;

const SPRINTS: &str = "/rest/agile/1.0/board/7/sprint";
const FEATURES: &str = "/rest/agile/1.0/board/7/features";
const BACKLOG: &str = "/rest/software/1.0/board/7/backlog";

async fn set_up(server: &MockServer, estimation: Value, jql: &str) {
    set_up_with_filter(server, estimation, jql, Value::Null).await;
}

async fn set_up_with_filter(server: &MockServer, estimation: Value, jql: &str, sub_query: Value) {
    let configuration = json!({
        "id": 7,
        "name": "LA board",
        "filter": { "id": "31" },
        "columnConfig": { "columns": [
            { "name": "To Do", "statuses": [{ "id": "1" }] },
            { "name": "In Progress", "statuses": [{ "id": "3" }, { "id": "99" }], "max": 5 },
            { "name": "Done", "statuses": [{ "id": "4" }] }
        ]},
        "estimation": estimation,
        "subQuery": sub_query
    });
    on_get(
        server,
        "/rest/agile/1.0/board/7/configuration",
        configuration,
    )
    .await;
    let status = |id: &str, name: &str, key: &str| json!({ "id": id, "name": name, "statusCategory": { "key": key } });
    let statuses = json!([
        status("1", "Open", "new"),
        status("3", "Doing", "indeterminate"),
        status("4", "Closed", "done"),
        status("5", "Canceled", "done")
    ]);
    on_get(server, "/rest/api/3/status", statuses).await;
    let fields = json!([
        { "id": "summary", "name": "Summary" },
        { "id": "customfield_21", "name": "Gemarkeerd", "untranslatedName": "Flagged" },
        { "id": "customfield_19", "name": "Sprint", "schema": { "custom": "x:textfield" } },
        { "id": "customfield_20", "name": "Iteratie",
          "schema": { "custom": "com.pyxis.greenhopper.jira:gh-sprint" } }
    ]);
    on_get(server, "/rest/api/3/field", fields).await;
    on_get(server, "/rest/api/3/filter/31", json!({ "jql": jql })).await;
}

async fn refuse(server: &MockServer, path: &str, status: u16) {
    server
        .mock_async(|when, then| {
            when.path(path);
            then.status(status)
                .json_body(json!({ "errorMessages": ["No"], "errors": {} }));
        })
        .await;
}

fn feature(name: &str, state: &str) -> Value {
    json!({ "feature": name, "state": state })
}

#[tokio::test]
async fn lists_every_board_by_name() {
    let server = MockServer::start_async().await;
    for (start, values, last) in [
        (
            "0",
            json!([{ "id": 1, "name": "web" }, { "id": 2, "name": "Apps" }]),
            false,
        ),
        ("2", json!([{ "id": 3, "name": "Platform" }]), true),
    ] {
        server
            .mock_async(|when, then| {
                when.path("/rest/agile/1.0/board")
                    .query_param("startAt", start);
                then.status(200)
                    .json_body(json!({ "values": values, "isLast": last }));
            })
            .await;
    }

    let boards = jira(&server).boards().await.unwrap();

    let names: Vec<_> = boards.iter().map(|board| board.name.as_str()).collect();
    assert_eq!(names, ["Apps", "Platform", "web"]);
    assert_eq!(boards.first().unwrap().id, BoardId::new("2"));
}

#[tokio::test]
async fn an_empty_page_ends_the_list() {
    let server = MockServer::start_async().await;
    let nothing = json!({ "values": [], "isLast": false });
    on_get(&server, "/rest/agile/1.0/board", nothing).await;

    assert_eq!(jira(&server).boards().await, Ok(vec![]));
}

#[tokio::test]
async fn reads_a_board_with_sprints() {
    let server = MockServer::start_async().await;
    let points = json!({ "type": "field", "field": { "fieldId": "customfield_36" } });
    set_up(&server, points, "project = LA ORDER BY Rank ASC").await;
    refuse(&server, FEATURES, 400).await;
    on_get(&server, BACKLOG, json!({ "issues": [] })).await;
    server
        .mock_async(|when, then| {
            when.path(SPRINTS).query_param("state", "active,future");
            then.status(200).json_body(json!({ "isLast": true, "values": [
                { "id": 14, "state": "active", "name": "Sprint 14", "goal": "Ship",
                  "startDate": "2026-12-24T08:00:00.000Z", "endDate": "2027-01-04T08:00:00.000Z" },
                { "id": 15, "state": "future", "name": "Sprint 15" }
            ]}));
        })
        .await;

    let board = jira(&server).board(&BoardId::new("7")).await.unwrap();

    assert_eq!(board.name.as_str(), "LA board");
    let columns: Vec<_> = board
        .columns
        .iter()
        .map(|column| (column.name.as_str(), column.statuses.len()))
        .collect();
    // Jira didn't tell what status 99 is.
    assert_eq!(columns, [("To Do", 1), ("In Progress", 1), ("Done", 1)]);
    let without_column = board.statuses_without_column.iter();
    let without_column: Vec<_> = without_column.map(|status| status.name.as_str()).collect();
    assert_eq!(without_column, ["Canceled"]);
    let groups: Vec<_> = board
        .columns
        .iter()
        .flat_map(|column| &column.statuses)
        .map(|status| (status.name.as_str(), status.group))
        .collect();
    assert_eq!(
        groups,
        [
            ("Open", Group::ToDo),
            ("Doing", Group::InProgress),
            ("Closed", Group::Done)
        ]
    );
    assert_eq!(
        board.estimate,
        Estimate::Points(FieldId::new("customfield_36"))
    );
    assert_eq!(board.filter_jql, None);
    assert_eq!(board.flag_field, Some(FieldId::new("customfield_21")));
    assert_eq!(board.sprint_field, Some(FieldId::new("customfield_20")));
    assert!(board.backlog && board.order_can_change);
    let sprints = board.sprints.unwrap();
    let running = sprints.running.first().unwrap();
    assert_eq!((running.id.as_str(), running.goal.as_str()), ("14", "Ship"));
    assert_eq!(running.start, "2026-12-24T08:00:00Z".parse().ok());
    let planned = sprints.planned.first().unwrap();
    assert_eq!((planned.name.as_str(), planned.end), ("Sprint 15", None));
}

#[tokio::test]
async fn reads_a_board_without_sprints_or_backlog() {
    let server = MockServer::start_async().await;
    let hours = json!({ "type": "field", "field": { "fieldId": "timeoriginalestimate" } });
    set_up(&server, hours, "project = LA ORDER BY created").await;
    refuse(&server, FEATURES, 400).await;
    refuse(&server, SPRINTS, 400).await;
    refuse(&server, BACKLOG, 400).await;

    let board = jira(&server).board(&BoardId::new("7")).await.unwrap();

    assert_eq!(board.estimate, Estimate::Hours);
    assert_eq!(board.sprints, None);
    assert!(!board.backlog && !board.order_can_change);
}

#[tokio::test]
async fn asks_a_team_managed_board_what_is_turned_on() {
    for (sprints, backlog) in [("DISABLED", "ENABLED"), ("ENABLED", "DISABLED")] {
        let server = MockServer::start_async().await;
        set_up(&server, Value::Null, "").await;
        let features = json!({ "features": [
            feature("jsw.agility.sprints", sprints),
            feature("jsw.agility.backlog", backlog)
        ]});
        on_get(&server, FEATURES, features).await;
        on_get(&server, SPRINTS, json!({ "values": [], "isLast": true })).await;

        let board = jira(&server).board(&BoardId::new("7")).await.unwrap();

        assert_eq!(board.sprints.is_some(), sprints == "ENABLED");
        assert_eq!(board.backlog, backlog == "ENABLED");
        assert_eq!(board.estimate, Estimate::None);
    }
}

#[tokio::test]
async fn a_hidden_filter_does_not_stop_the_board() {
    for (status, opens) in [(400, true), (403, true), (404, true), (500, false)] {
        let server = MockServer::start_async().await;
        refuse(&server, "/rest/api/3/filter/31", status).await;
        set_up(&server, Value::Null, "").await;
        for path in [FEATURES, SPRINTS, BACKLOG] {
            refuse(&server, path, 400).await;
        }

        let board = jira(&server).board(&BoardId::new("7")).await;

        assert_eq!(
            board.map(|board| board.order_can_change).is_ok_and(|r| r),
            opens
        );
    }
}

#[tokio::test]
async fn a_failure_is_not_a_board_without_sprints() {
    for broken in [FEATURES, SPRINTS, BACKLOG] {
        let server = MockServer::start_async().await;
        refuse(&server, broken, 500).await;
        set_up(&server, Value::Null, "").await;
        for path in [FEATURES, SPRINTS, BACKLOG] {
            refuse(&server, path, 400).await;
        }

        let board = jira(&server).board(&BoardId::new("7")).await;

        assert_eq!(board, Err(JiraError::Unexpected), "{broken}");
    }
}

#[tokio::test]
async fn reads_my_rights() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.path("/rest/api/3/mypermissions")
                .query_param("projectId", "10002")
                .query_param(
                    "permissions",
                    "TRANSITION_ISSUES,ASSIGN_ISSUES,SCHEDULE_ISSUES",
                );
            then.status(200).json_body(json!({ "permissions": {
                "TRANSITION_ISSUES": { "havePermission": true },
                "ASSIGN_ISSUES": { "havePermission": false }
            }}));
        })
        .await;

    let rights = jira(&server).rights(&ProjectId::new("10002")).await;

    let expected = Rights {
        move_items: true,
        assign: false,
        order: false,
    };
    assert_eq!(rights, Ok(expected));
}

#[tokio::test]
async fn reads_which_old_items_a_board_hides() {
    for (query, expected) in [
        (" status != Closed ", Some("status != Closed")),
        (" ", None),
    ] {
        let server = MockServer::start_async().await;
        let sub_query = json!({ "query": query });
        set_up_with_filter(&server, Value::Null, "", sub_query).await;
        for path in [FEATURES, SPRINTS, BACKLOG] {
            refuse(&server, path, 400).await;
        }

        let board = jira(&server).board(&BoardId::new("7")).await.unwrap();

        assert_eq!(board.filter_jql.as_deref(), expected);
    }
}
