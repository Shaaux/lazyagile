use std::time::Duration;

use rules::ItemId;

use super::*;
use crate::board::sample;
use crate::document::DocumentLine;
use crate::jira::{Details, FieldValue, JiraError};

const ISSUE: &str = "/rest/api/3/issue/1";

fn issue(fields: &Value, editable: &Value) -> Value {
    let mut all = json!({
        "summary": "Invite someone",
        "issuetype": { "id": "5", "name": "Story" },
        "project": { "id": "LA" },
        "status": { "id": "open" },
        "updated": "2026-12-24T13:00:00.000+0100"
    });
    let all_fields = all.as_object_mut().unwrap();
    all_fields.extend(fields.as_object().unwrap().clone());
    json!({ "id": "1", "key": "LA-1", "fields": all, "editmeta": { "fields": editable } })
}

fn document(text: &str) -> Value {
    let text = json!({ "type": "text", "text": text });
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [text] }] })
}

fn text_of(lines: &[DocumentLine]) -> String {
    let pieces = lines.iter().flat_map(|line| &line.pieces);
    pieces.map(|piece| piece.text.as_str()).collect()
}

async fn details(issue: Value, comments: Value) -> Details {
    let server = MockServer::start_async().await;
    let mut asked = Vec::new();
    asked.push(
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path(ISSUE)
                    .query_param("fields", "*all,-comment")
                    .query_param("expand", "editmeta");
                then.status(200).json_body(issue);
            })
            .await,
    );
    asked.push(
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path(format!("{ISSUE}/comment"))
                    .query_param("orderBy", "-created")
                    .query_param("maxResults", "1");
                then.status(200).json_body(comments);
            })
            .await,
    );
    let jira = jira(&server);
    let details = jira.details(&ItemId::new("1"), &sample::board()).await;
    for mock in asked {
        mock.assert_async().await;
    }
    details.unwrap()
}

fn no_comments() -> Value {
    json!({ "comments": [], "total": 0 })
}

#[tokio::test]
async fn reads_what_the_board_does_not_know() {
    let link = |side: &str, key: &str| {
        json!({
            "type": { "inward": "is blocked by", "outward": "blocks" },
            side: { "key": key, "fields": { "summary": "Other" } }
        })
    };
    let fields = json!({
        "description": document("Why we do this"),
        "timespent": 5400,
        "issuelinks": [link("outwardIssue", "LA-2"), link("inwardIssue", "LA-3")]
    });
    let comment = json!({
        "author": { "accountId": "mira", "displayName": "Mira" },
        "body": document("Looks good"),
        "created": "2026-12-23T10:00:00.000+0100"
    });
    let comments = json!({ "comments": [comment], "total": 4 });

    let details = details(issue(&fields, &json!({})), comments).await;

    assert_eq!(text_of(&details.description), "Why we do this");
    assert_eq!(details.spent, Some(Duration::from_mins(90)));
    let links = details.links.iter();
    let links: Vec<_> = links
        .map(|link| format!("{} {} {}", link.how, link.number, link.title))
        .collect();
    assert_eq!(links, ["blocks LA-2 Other", "is blocked by LA-3 Other"]);
    assert_eq!(details.item.comments, 4);
    let comment = details.newest_comment.unwrap();
    assert_eq!(comment.person.unwrap().name.as_str(), "Mira");
    assert_eq!(text_of(&comment.text), "Looks good");
    assert_eq!(comment.at.to_string(), "2026-12-23T09:00:00Z");
}

#[tokio::test]
async fn an_item_without_anything_more_has_empty_details() {
    let fields = json!({ "description": null, "timespent": 0, "resolution": null });

    let details = details(issue(&fields, &json!({})), no_comments()).await;

    assert_eq!(details.description, []);
    assert_eq!((details.links, details.other), (vec![], vec![]));
    assert_eq!((details.spent, details.newest_comment), (None, None));
}

#[tokio::test]
async fn shows_the_answers_to_required_fields() {
    let fields = json!({
        "resolution": { "id": "1", "name": "Won't do" },
        "customfield_1": { "value": "Hardware", "child": { "value": "Laptop" } },
        "customfield_2": null,
        "customfield_3": [{ "name": "1.0" }, { "displayName": "Mira" }],
        "customfield_4": document("Because it broke"),
        "customfield_5": 2.5,
        "customfield_6": [],
        "customfield_7": "0|i0001:",
        "customfield_8": { "self": "unknown" },
        "customfield_9": true,
        "due": "2027-03-01",
        "seen": "2026-12-24T13:00:00.000+0100",
        "unclear": "soon",
        "rank": "0|i0001:",
        "points": 3,
        "sprint": [{ "name": "Sprint 14" }],
        "labels": ["web"]
    });
    let name = |name: &str| json!({ "name": name });
    let typed = |name: &str, kind: &str| json!({ "name": name, "schema": { "type": kind } });
    let editable = json!({
        "customfield_1": name("Cause"),
        "customfield_2": name("Empty"),
        "customfield_3": name("Several"),
        "customfield_4": name("Reason"),
        "customfield_5": name("Hours lost"),
        "customfield_6": name("Empty list"),
        "customfield_8": name("Unknown"),
        "customfield_9": name("Yes or no"),
        "due": typed("Ends", "date"),
        "seen": typed("Seen", "datetime"),
        "unclear": typed("Unclear", "date"),
        "rank": { "name": "Rank", "schema": { "custom": "com.pyxis:gh-lexo-rank" } },
        "points": name("Story points"),
        "sprint": name("Sprint"),
        "labels": name("Labels"),
        "resolution": name("Resolution")
    });

    let details = details(issue(&fields, &editable), no_comments()).await;

    let other = details.other.iter();
    let other: Vec<_> = other
        .map(|(name, value)| match value {
            FieldValue::Text(text) => format!("{name}: {text}"),
            FieldValue::Day(day) => format!("{name} on {day}"),
            FieldValue::Moment(moment) => format!("{name} at {moment}"),
        })
        .collect();
    let expected = [
        "Closed as: Won't do",
        "Cause: Hardware, Laptop",
        "Several: 1.0, Mira",
        "Reason: Because it broke",
        "Hours lost: 2.5",
        "Ends on 2027-03-01",
        "Seen at 2026-12-24T12:00:00Z",
        "Unclear: soon",
    ];
    assert_eq!(other, expected);
}

#[tokio::test]
async fn a_missing_item_is_not_found() {
    let server = MockServer::start_async().await;

    let (jira, id) = (jira(&server), ItemId::new("1"));

    let details = jira.details(&id, &sample::board()).await;

    assert_eq!(details, Err(JiraError::NotFound));
}
