use std::collections::BTreeMap;
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::Date;
use rules::{Board, Estimate, FieldId, Item, ItemId, Person, Text};
use serde::Deserialize;
use serde_json::Value;

use super::document::{plain_text, read_document};
use super::items::{RawItem, jira_time, read_time, to_item};
use super::{Jira, JiraError, RawPerson};
use crate::document::DocumentLine;

const FIELDS_NOT_LISTED: [&str; 17] = [
    "assignee",
    "attachment",
    "comment",
    "description",
    "duedate",
    "issuelinks",
    "issuetype",
    "labels",
    "parent",
    "priority",
    "project",
    "resolution",
    "status",
    "subtasks",
    "summary",
    "timetracking",
    "updated",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Details {
    pub item: Item,
    pub description: Vec<DocumentLine>,
    pub links: Vec<Link>,
    pub spent: Option<Duration>,
    pub newest_comment: Option<Comment>,
    pub other: Vec<(Text, FieldValue)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldValue {
    Text(Text),
    Day(Date),
    Moment(Timestamp),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub how: Text,
    pub number: Text,
    pub title: Text,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    pub person: Option<Person>,
    pub text: Vec<DocumentLine>,
    pub at: Timestamp,
}

#[derive(Deserialize)]
struct RawDetails {
    #[serde(flatten)]
    item: RawItem,
    #[serde(default)]
    editmeta: EditableFields,
}

#[derive(Default, Deserialize)]
struct EditableFields {
    #[serde(default)]
    fields: BTreeMap<String, EditableField>,
}

#[derive(Deserialize)]
struct EditableField {
    #[serde(default)]
    name: String,
    #[serde(default)]
    schema: FieldSchema,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct FieldSchema {
    #[serde(rename = "type")]
    kind: String,
    custom: String,
}

#[derive(Deserialize)]
struct CommentPage {
    comments: Vec<RawComment>,
    total: u32,
}

#[derive(Deserialize)]
struct RawComment {
    author: Option<RawPerson>,
    #[serde(default)]
    body: Value,
    #[serde(deserialize_with = "jira_time")]
    created: Timestamp,
}

impl Jira {
    pub async fn details(&self, id: &ItemId, board: &Board) -> Result<Details, JiraError> {
        let path = format!("/rest/api/3/issue/{}", id.as_str());
        let comments = format!("{path}/comment");
        let raw: RawDetails = self
            .get(
                &path,
                &[("fields", "*all,-comment"), ("expand", "editmeta")],
            )
            .await?;
        // Later than the item, so that a comment in between gives the item a newer time.
        let comments: CommentPage = self
            .get(&comments, &[("orderBy", "-created"), ("maxResults", "1")])
            .await?;
        let fields = raw.item.other_fields();
        let description = read_document(&fields["description"]);
        let links = fields["issuelinks"]
            .as_array()
            .map_or(&[][..], Vec::as_slice);
        let links = links.iter().filter_map(link).collect();
        let spent = fields["timespent"].as_u64().filter(|seconds| *seconds > 0);
        let other = other_fields(&fields, &raw.editmeta, board);
        Ok(Details {
            description,
            links,
            spent: spent.map(Duration::from_secs),
            other,
            item: Item {
                comments: comments.total,
                ..to_item(raw.item, board)
            },
            newest_comment: comments.comments.into_iter().next().map(Comment::from),
        })
    }
}

impl From<RawComment> for Comment {
    fn from(raw: RawComment) -> Self {
        Self {
            person: raw.author.map(Into::into),
            text: read_document(&raw.body),
            at: raw.created,
        }
    }
}

fn link(raw: &Value) -> Option<Link> {
    let (how, linked) = if raw["outwardIssue"].is_object() {
        (&raw["type"]["outward"], &raw["outwardIssue"])
    } else {
        (&raw["type"]["inward"], &raw["inwardIssue"])
    };
    Some(Link {
        how: Text::clean(how.as_str()?),
        number: Text::clean(linked["key"].as_str()?),
        title: Text::clean(linked["fields"]["summary"].as_str().unwrap_or_default()),
    })
}

fn other_fields(
    fields: &Value,
    editable: &EditableFields,
    board: &Board,
) -> Vec<(Text, FieldValue)> {
    let estimate = match &board.estimate {
        Estimate::Points(field) => Some(field),
        Estimate::None | Estimate::Hours => None,
    };
    let of_board = [
        estimate,
        board.flag_field.as_ref(),
        board.sprint_field.as_ref(),
    ];
    let has_own_line = |id: &str| {
        let mut of_board = of_board.into_iter().flatten().map(FieldId::as_str);
        FIELDS_NOT_LISTED.contains(&id) || of_board.any(|field| field == id)
    };
    let mut other = Vec::new();
    if let Some(reason) = text_of(&fields["resolution"]) {
        other.push((
            Text::clean("Closed as"),
            FieldValue::Text(Text::clean(&reason)),
        ));
    }
    for (id, field) in &editable.fields {
        let is_rank = field.schema.custom.ends_with(":gh-lexo-rank");
        if !has_own_line(id)
            && !is_rank
            && let Some(value) = field_value(&fields[id], &field.schema.kind)
        {
            other.push((Text::clean(&field.name), value));
        }
    }
    other
}

fn field_value(value: &Value, kind: &str) -> Option<FieldValue> {
    let text = text_of(value)?;
    let known = match kind {
        "date" => text.parse().ok().map(FieldValue::Day),
        "datetime" => read_time(&text).ok().map(FieldValue::Moment),
        _ => None,
    };
    known.or_else(|| Some(FieldValue::Text(Text::clean(&text))))
}

fn text_of(value: &Value) -> Option<String> {
    let text = match value {
        Value::Null | Value::Bool(_) => return None,
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Array(values) => {
            let values: Vec<_> = values.iter().filter_map(text_of).collect();
            values.join(", ")
        }
        Value::Object(object) if object.contains_key("content") => plain_text(value),
        Value::Object(object) => {
            let names = ["displayName", "name", "value"];
            let name = names.iter().find_map(|name| object.get(*name)?.as_str())?;
            match value["child"]["value"].as_str() {
                Some(child) => format!("{name}, {child}"),
                None => name.to_owned(),
            }
        }
    };
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}
