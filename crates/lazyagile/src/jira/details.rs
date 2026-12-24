use std::collections::BTreeMap;
use std::time::Duration;

use jiff::Timestamp;
use rules::{Board, Estimate, FieldId, Item, ItemId, Person, Text};
use serde::Deserialize;
use serde_json::Value;

use super::document::{plain_text, read_document};
use super::items::{RawItem, jira_time, to_item};
use super::{Jira, JiraError, RawPerson};
use crate::document::DocumentLine;

const FIELDS_WITH_THEIR_OWN_LINE: [&str; 17] = [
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
    pub other: Vec<(Text, Text)>,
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
    fields: BTreeMap<String, FieldName>,
}

#[derive(Deserialize)]
struct FieldName {
    #[serde(default)]
    name: String,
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
        let (raw, comments) = tokio::join!(
            self.get::<RawDetails>(
                &path,
                &[("fields", "*all,-comment"), ("expand", "editmeta")]
            ),
            self.get::<CommentPage>(&comments, &[("orderBy", "-created"), ("maxResults", "1")]),
        );
        let (raw, comments) = (raw?, comments?);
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
    let (how, other) = if raw["outwardIssue"].is_object() {
        (&raw["type"]["outward"], &raw["outwardIssue"])
    } else {
        (&raw["type"]["inward"], &raw["inwardIssue"])
    };
    Some(Link {
        how: Text::clean(how.as_str()?),
        number: Text::clean(other["key"].as_str()?),
        title: Text::clean(other["fields"]["summary"].as_str().unwrap_or_default()),
    })
}

fn other_fields(fields: &Value, editable: &EditableFields, board: &Board) -> Vec<(Text, Text)> {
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
        FIELDS_WITH_THEIR_OWN_LINE.contains(&id) || of_board.any(|field| field == id)
    };
    let mut other = Vec::new();
    if let Some(reason) = written(&fields["resolution"]) {
        other.push((Text::clean("Closed as"), Text::clean(&reason)));
    }
    for (id, field) in &editable.fields {
        if !has_own_line(id)
            && let Some(value) = written(&fields[id])
        {
            other.push((Text::clean(&field.name), Text::clean(&value)));
        }
    }
    other
}

fn written(value: &Value) -> Option<String> {
    let text = match value {
        Value::Null | Value::Bool(_) => return None,
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Array(values) => {
            let values: Vec<_> = values.iter().filter_map(written).collect();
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
