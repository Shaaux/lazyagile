use std::collections::HashSet;

use rules::{Board, Estimate, FieldId, ItemId, Level, Sprints};

use super::*;
use crate::board::sample;
use crate::jira::JiraError;

const SPRINT: &str = "/rest/software/1.0/sprint/14/issue";
const BOARD: &str = "/rest/software/1.0/board/7/issue";
const BACKLOG: &str = "/rest/software/1.0/board/7/backlog";
const ITEMS: &str = "/rest/api/3/issue/bulkfetch";
const SEARCH: &str = "/rest/api/3/search/jql";

fn without_sprints() -> Board {
    Board {
        sprints: None,
        ..sample::board()
    }
}

fn ids(ids: &[&str]) -> Vec<ItemId> {
    ids.iter().copied().map(ItemId::new).collect()
}

fn found(ids: &[ItemId]) -> Vec<&str> {
    ids.iter().map(ItemId::as_str).collect()
}

fn numbers(ids: &[&str]) -> Value {
    let issues: Vec<_> = ids.iter().map(|id| json!({ "id": id })).collect();
    json!({ "issues": issues, "isLast": true })
}

/// An item as Jira sends it, with nothing that can be left out.
fn raw(id: &str) -> Value {
    json!({
        "id": id,
        "key": format!("LA-{id}"),
        "fields": {
            "summary": format!("Item {id}"),
            "issuetype": { "id": "5", "name": "Story" },
            "project": { "id": "10002" },
            "status": { "id": "open" },
            "updated": "2026-12-24T13:00:00.000+0100"
        }
    })
}

fn with(mut item: Value, fields: &Value) -> Value {
    for (name, value) in fields.as_object().unwrap() {
        item["fields"][name] = value.clone();
    }
    item
}

/// Gives these items if someone asks for exactly these.
async fn on_items<'a>(server: &'a MockServer, items: &[Value]) -> Mock<'a> {
    let ids: Vec<_> = items.iter().map(|item| item["id"].clone()).collect();
    let answer = json!({ "issues": items });
    server
        .mock_async(|when, then| {
            when.method(POST)
                .path(ITEMS)
                .json_body_includes(json!({ "issueIdsOrKeys": ids }).to_string())
                .is_true(move |request| {
                    let body: Value = serde_json::from_slice(request.body_ref()).unwrap();
                    body["issueIdsOrKeys"].as_array().unwrap().len() == ids.len()
                });
            then.status(200).json_body(answer);
        })
        .await
}

/// The bare numbers, and what changed lately.
async fn on_sprint(server: &MockServer, all: &[&str], changed: &[&str]) {
    server
        .mock_async(|when, then| {
            when.path(SPRINT).query_param_missing("jql");
            then.status(200).json_body(numbers(all));
        })
        .await;
    server
        .mock_async(|when, then| {
            when.path(SPRINT).query_param("jql", "updated >= -3m");
            then.status(200).json_body(numbers(changed));
        })
        .await;
    on_subtasks(server, &[]).await;
}

/// The subtasks that changed lately, on the whole site.
async fn on_subtasks(server: &MockServer, changed: &[&str]) {
    server
        .mock_async(|when, then| {
            when.path(SEARCH)
                .query_param("jql", "hierarchyLevel = -1 AND updated >= -3m");
            then.status(200).json_body(numbers(changed));
        })
        .await;
}

async fn on_sprints(server: &MockServer, running: u32) {
    let sprints = json!({ "isLast": true, "values": [
        { "id": running, "state": "active", "name": "Running" }
    ]});
    on_get(server, "/rest/agile/1.0/board/7/sprint", sprints).await;
}

#[tokio::test]
async fn asks_for_all_pages_of_numbers() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.path(SPRINT)
                .query_param("fields", "id")
                .query_param("maxResults", "5000")
                .query_param_missing("nextPageToken");
            then.status(200).json_body(json!({
                "issues": [{ "id": "2" }, { "id": "1" }], "nextPageToken": "a=/b", "isLast": false
            }));
        })
        .await;
    server
        .mock_async(|when, then| {
            when.path(SPRINT).query_param("nextPageToken", "a=/b");
            then.status(200).json_body(numbers(&["3"]));
        })
        .await;

    let order = jira(&server).numbers(&sample::board()).await.unwrap();

    assert_eq!(found(&order), ["2", "1", "3"]);
}

#[tokio::test]
async fn an_empty_page_ends_the_numbers() {
    let server = MockServer::start_async().await;
    let endless = json!({ "issues": [], "nextPageToken": "again" });
    on_get(&server, SPRINT, endless).await;

    let order = jira(&server).numbers(&sample::board()).await;

    assert_eq!(order, Ok(vec![]));
}

#[tokio::test]
async fn nothing_to_show_without_a_running_sprint() {
    let server = MockServer::start_async().await;
    let board = Board {
        sprints: Some(Sprints::default()),
        ..sample::board()
    };

    assert_eq!(jira(&server).numbers(&board).await, Ok(vec![]));
}

#[tokio::test]
async fn leaves_out_the_backlog_and_epics() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.path(BOARD).query_param("jql", "hierarchyLevel < 1");
            then.status(200).json_body(numbers(&["1", "2", "3"]));
        })
        .await;
    let backlog = on_get(&server, BACKLOG, numbers(&["2"])).await;

    let order = jira(&server).numbers(&without_sprints()).await.unwrap();
    assert_eq!(found(&order), ["1", "3"]);
    assert_eq!(backlog.calls_async().await, 1);

    let no_backlog = Board {
        backlog: false,
        ..without_sprints()
    };
    let order = jira(&server).numbers(&no_backlog).await.unwrap();
    assert_eq!(found(&order), ["1", "2", "3"]);
    assert_eq!(backlog.calls_async().await, 1);
}

#[tokio::test]
async fn reads_everything_on_a_card() {
    let server = MockServer::start_async().await;
    let full = with(
        raw("1"),
        &json!({
            "summary": "Share a \u{1b}[31mlink",
            "issuetype": { "id": "9", "name": "Bug", "subtask": false, "hierarchyLevel": 0 },
            "assignee": { "accountId": "ann", "displayName": "Ann" },
            "parent": { "id": "50", "key": "LA-50", "fields": { "summary": "Sharing" } },
            "subtasks": [{ "id": "11", "key": "LA-11" }],
            "priority": { "id": "2", "name": "Urgent" },
            "duedate": "2026-12-31",
            "labels": ["web"],
            "comment": { "comments": [], "total": 4 },
            "customfield_36": 5.0,
            "customfield_21": [{ "id": "1", "value": "Impediment" }],
            "timeoriginalestimate": 5400
        }),
    );
    let asked = on_items(&server, &[full]).await;
    let mut board = Board {
        estimate: Estimate::Points(FieldId::new("customfield_36")),
        flag: Some(FieldId::new("customfield_21")),
        ..sample::board()
    };
    let jira = jira(&server);

    let items = jira.items(&ids(&["1"]), &board).await.unwrap();

    let item = items.first().unwrap();
    assert_eq!(item.number.as_str(), "LA-1");
    assert_eq!(item.title.as_str(), "Share a [31mlink");
    assert_eq!(
        (item.kind.name.as_str(), item.kind.level),
        ("Bug", Level::Item)
    );
    assert_eq!(item.project.as_str(), "10002");
    assert_eq!(item.status.as_str(), "open");
    assert_eq!(item.person, Some(sample::person("ann", "Ann")));
    let parent = item.parent.as_ref().unwrap();
    assert_eq!(
        (
            parent.id.as_str(),
            parent.number.as_str(),
            parent.title.as_str()
        ),
        ("50", "LA-50", "Sharing")
    );
    assert_eq!(item.subtasks, ids(&["11"]));
    assert_eq!(item.priority.as_ref().unwrap().name.as_str(), "Urgent");
    assert_eq!(item.due, "2026-12-31".parse().ok());
    assert_eq!(item.estimate, Some(5.0));
    assert_eq!(item.labels.first().unwrap().as_str(), "web");
    assert!(item.blocked);
    assert_eq!(item.comments, 4);
    assert_eq!(item.updated, "2026-12-24T12:00:00Z".parse().unwrap());

    board.estimate = Estimate::Hours;
    let items = jira.items(&ids(&["1"]), &board).await.unwrap();
    assert_eq!(items.first().unwrap().estimate, Some(1.5));
    board.estimate = Estimate::None;
    let items = jira.items(&ids(&["1"]), &board).await.unwrap();
    assert_eq!(items.first().unwrap().estimate, None);
    asked.assert_calls_async(3).await;
}

#[tokio::test]
async fn asks_for_the_fields_of_this_site() {
    let server = MockServer::start_async().await;
    let asked = server
        .mock_async(|when, then| {
            when.path(ITEMS)
                .body_includes("customfield_36")
                .body_includes("customfield_21")
                .body_includes("customfield_20");
            then.status(200).json_body(json!({ "issues": [] }));
        })
        .await;
    let board = Board {
        estimate: Estimate::Points(FieldId::new("customfield_36")),
        flag: Some(FieldId::new("customfield_21")),
        sprint_field: Some(FieldId::new("customfield_20")),
        ..sample::board()
    };

    let items = jira(&server).items(&ids(&["1"]), &board).await;

    assert_eq!(items, Ok(vec![]));
    asked.assert_async().await;
}

/// Jira also lists the sprints that ended.
#[tokio::test]
async fn an_item_is_in_the_sprint_that_is_not_closed() {
    let server = MockServer::start_async().await;
    let sprints = json!({ "customfield_20": [
        { "id": 13, "name": "Sprint 13", "state": "closed" },
        { "id": 14, "name": "Sprint 14", "state": "active" }
    ]});
    on_items(&server, &[with(raw("1"), &sprints), raw("2")]).await;
    let board = Board {
        sprint_field: Some(FieldId::new("customfield_20")),
        ..sample::board()
    };

    let items = jira(&server).items(&ids(&["1", "2"]), &board).await;

    let items = items.unwrap();
    let sprints: Vec<_> = items.iter().map(|item| item.sprint.as_ref()).collect();
    assert_eq!(sprints, [Some(&rules::SprintId::new("14")), None]);
}

#[tokio::test]
async fn an_item_can_have_empty_fields() {
    let server = MockServer::start_async().await;
    let empty = with(
        raw("1"),
        &json!({
            "summary": null, "assignee": null, "subtasks": null, "priority": null,
            "duedate": null, "labels": null, "customfield_21": null,
            "customfield_20": [{ "id": 13, "state": "closed" }],
            "updated": "2026-12-24T12:00:00Z"
        }),
    );
    let level = |id, level: i32| {
        with(
            raw(id),
            &json!({ "issuetype": { "id": "6", "subtask": level < 0, "hierarchyLevel": level } }),
        )
    };
    on_items(&server, &[empty, level("2", 1), level("3", -1)]).await;
    let board = Board {
        flag: Some(FieldId::new("customfield_21")),
        sprint_field: Some(FieldId::new("customfield_20")),
        ..sample::board()
    };

    let items = jira(&server)
        .items(&ids(&["1", "2", "3"]), &board)
        .await
        .unwrap();

    let levels: Vec<_> = items.iter().map(|item| item.kind.level).collect();
    assert_eq!(levels, [Level::Item, Level::Epic, Level::Subtask]);
    let item = items.first().unwrap();
    assert_eq!((item.title.as_str(), item.comments), ("", 0));
    assert_eq!(item.sprint, None);
    assert!(!item.blocked && item.labels.is_empty() && item.subtasks.is_empty());
}

#[tokio::test]
async fn asks_nothing_about_no_items() {
    let server = MockServer::start_async().await;

    let items = jira(&server).items(&[], &sample::board()).await;

    assert_eq!(items, Ok(vec![]));
}

#[tokio::test]
async fn a_check_loads_what_changed_and_what_is_new() {
    let server = MockServer::start_async().await;
    on_sprints(&server, 14).await;
    // 1 changed, 3 is new and has a subtask, 4 is still loading, 9 is not ours.
    on_sprint(&server, &["3", "1", "2", "4"], &["1", "9"]).await;
    let changed = on_items(&server, &[raw("1")]).await;
    let new = with(raw("3"), &json!({ "subtasks": [{ "id": "31" }] }));
    let new = on_items(&server, &[new]).await;
    let subtask = on_items(&server, &[raw("31")]).await;
    let known: HashSet<_> = ids(&["1", "2", "4"]).into_iter().collect();

    let checked = jira(&server)
        .check(&sample::board(), &known, &[], 3)
        .await
        .unwrap();

    assert_eq!(found(&checked.order), ["3", "1", "2", "4"]);
    let items: Vec<_> = checked.items.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(items, ["1", "3", "31"]);
    let running = checked.sprints.unwrap().running;
    assert_eq!(running.first().unwrap().id.as_str(), "14");
    for request in [changed, new, subtask] {
        request.assert_async().await;
    }
}

#[tokio::test]
async fn a_check_reads_my_own_changes_directly() {
    let server = MockServer::start_async().await;
    on_sprints(&server, 14).await;
    let up_to_date = server
        .mock_async(|when, then| {
            when.path(SPRINT)
                .query_param("reconcileIssues", "1")
                .query_param("reconcileIssues", "2")
                .query_param_missing("jql");
            then.status(200).json_body(numbers(&["1", "2"]));
        })
        .await;
    on_sprint(&server, &[], &[]).await;
    // Jira leaves out number 3, because it was deleted.
    let mine = server
        .mock_async(|when, then| {
            when.path(ITEMS)
                .json_body_includes(json!({ "issueIdsOrKeys": ["1", "2", "3"] }).to_string());
            then.status(200)
                .json_body(json!({ "issues": [raw("1"), raw("2")] }));
        })
        .await;
    let known: HashSet<_> = ids(&["1", "2"]).into_iter().collect();

    let checked = jira(&server)
        .check(&sample::board(), &known, &ids(&["1", "2", "3"]), 3)
        .await
        .unwrap();

    up_to_date.assert_async().await;
    mine.assert_async().await;
    assert_eq!(checked.items.len(), 2);
    assert_eq!(checked.gone, ids(&["3"]));
}

#[tokio::test]
async fn asks_to_bring_at_most_fifty_items_up_to_date() {
    let server = MockServer::start_async().await;
    let fifty = server
        .mock_async(|when, then| {
            when.path(SPRINT)
                .query_param_count("reconcileIssues", ".*", 50);
            then.status(200).json_body(numbers(&["1"]));
        })
        .await;
    let many: Vec<_> = (0..60).map(|id| ItemId::new(id.to_string())).collect();

    let order = jira(&server).numbers_now(&sample::board(), &many).await;

    assert_eq!(order, Ok(ids(&["1"])));
    fifty.assert_async().await;
}

/// Item 2 came from the old sprint and changed since.
#[tokio::test]
async fn a_check_follows_to_the_next_sprint() {
    let server = MockServer::start_async().await;
    on_sprints(&server, 15).await;
    let next = "/rest/software/1.0/sprint/15/issue";
    server
        .mock_async(|when, then| {
            when.path(next).query_param("jql", "updated >= -3m");
            then.status(200).json_body(numbers(&["2"]));
        })
        .await;
    on_get(&server, next, numbers(&["2"])).await;
    on_sprint(&server, &["1"], &[]).await;
    on_items(&server, &[raw("2")]).await;
    let known: HashSet<_> = ids(&["1", "2"]).into_iter().collect();

    let checked = jira(&server)
        .check(&sample::board(), &known, &[], 3)
        .await
        .unwrap();

    assert_eq!(found(&checked.order), ["2"]);
    assert_eq!(numbers_of(&checked.items), ["2"]);
}

fn numbers_of(items: &[rules::Item]) -> Vec<&str> {
    items.iter().map(|item| item.id.as_str()).collect()
}

/// Jira leaves subtasks out of a sprint's list on a team-managed board.
#[tokio::test]
async fn a_check_finds_a_changed_subtask() {
    let server = MockServer::start_async().await;
    on_sprints(&server, 14).await;
    on_subtasks(&server, &["11", "99"]).await;
    on_sprint(&server, &["1"], &[]).await;
    on_items(&server, &[raw("11")]).await;
    let known: HashSet<_> = ids(&["1", "11"]).into_iter().collect();

    let checked = jira(&server)
        .check(&sample::board(), &known, &[], 3)
        .await
        .unwrap();

    assert_eq!(numbers_of(&checked.items), ["11"]);
}

#[tokio::test]
async fn follows_the_filter_of_a_board_without_sprints() {
    let server = MockServer::start_async().await;
    let jql = "hierarchyLevel < 1 AND (fixVersion is EMPTY OR status != done)";
    server
        .mock_async(|when, then| {
            when.path(BOARD).query_param("jql", jql);
            then.status(200).json_body(numbers(&["1"]));
        })
        .await;
    let board = Board {
        backlog: false,
        filter: Some("fixVersion is EMPTY OR status != done".into()),
        ..without_sprints()
    };

    let order = jira(&server).numbers(&board).await.unwrap();

    assert_eq!(found(&order), ["1"]);
}

#[tokio::test]
async fn a_check_without_sprints_asks_the_board() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.path(BOARD).query_param("jql", "hierarchyLevel < 1");
            then.status(200).json_body(numbers(&["1", "2"]));
        })
        .await;
    server
        .mock_async(|when, then| {
            when.path(BOARD).query_param("jql", "updated >= -3m");
            then.status(200).json_body(numbers(&["1"]));
        })
        .await;
    on_get(&server, BACKLOG, numbers(&["2"])).await;
    on_items(&server, &[raw("1")]).await;
    let known: HashSet<_> = ids(&["1"]).into_iter().collect();

    let checked = jira(&server)
        .check(&without_sprints(), &known, &[], 3)
        .await
        .unwrap();

    assert_eq!((found(&checked.order), checked.items.len()), (vec!["1"], 1));
    assert_eq!(checked.sprints, None);
}

#[tokio::test]
async fn a_check_that_stops_halfway_gives_nothing() {
    let server = MockServer::start_async().await;
    on_sprints(&server, 14).await;
    on_sprint(&server, &["1"], &[]).await;
    server
        .mock_async(|when, then| {
            when.path(ITEMS);
            then.status(500);
        })
        .await;

    let checked = jira(&server)
        .check(&sample::board(), &HashSet::new(), &[], 3)
        .await;

    assert_eq!(checked.err(), Some(JiraError::Unexpected));
}

#[tokio::test]
async fn loads_more_than_a_hundred_items_in_parts() {
    let server = MockServer::start_async().await;
    on_sprints(&server, 14).await;
    let many: Vec<_> = (0..250).map(|id| id.to_string()).collect();
    let many: Vec<_> = many.iter().map(String::as_str).collect();
    on_sprint(&server, &many, &[]).await;
    let parts: Vec<_> = many
        .chunks(100)
        .map(|ids| ids.iter().map(|id| raw(id)).collect::<Vec<_>>())
        .collect();
    for part in &parts {
        on_items(&server, part).await;
    }

    let checked = jira(&server)
        .check(&sample::board(), &HashSet::new(), &[], 3)
        .await
        .unwrap();

    assert_eq!(checked.items.len(), 250);
}
