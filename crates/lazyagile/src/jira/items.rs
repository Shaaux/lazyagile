//! What is on a board, and what changed there.

use std::collections::HashSet;
use std::time::Instant;

use jiff::Timestamp;
use jiff::civil::Date;
use rules::{
    Board, Estimate, FieldId, Item, ItemId, Kind, KindId, Level, Parent, Priority, ProjectId,
    SprintId, StatusId, Text,
};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value, json};

use super::{Jira, JiraError, RawPerson};
use crate::board::Checked;

/// Jira gives at most this many items at once.
const PER_REQUEST: usize = 100;
/// And at most this many bare numbers.
const NUMBERS: &str = "5000";

/// Shown on a card. The field for points differs per site.
const FIELDS: [&str; 13] = [
    "summary",
    "issuetype",
    "project",
    "status",
    "assignee",
    "parent",
    "subtasks",
    "priority",
    "duedate",
    "labels",
    "comment",
    "updated",
    "timeoriginalestimate",
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Numbers {
    issues: Vec<Reference>,
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct Reference {
    id: String,
}

#[derive(Deserialize)]
struct Issues {
    issues: Vec<RawItem>,
}

#[derive(Deserialize)]
pub(super) struct RawItem {
    id: String,
    key: String,
    fields: RawFields,
}

#[derive(Deserialize)]
struct RawFields {
    #[serde(default, deserialize_with = "or_default")]
    summary: String,
    issuetype: RawKind,
    project: Reference,
    status: Reference,
    assignee: Option<RawPerson>,
    parent: Option<RawParent>,
    #[serde(default, deserialize_with = "or_default")]
    subtasks: Vec<Reference>,
    priority: Option<Named>,
    duedate: Option<Date>,
    #[serde(default, deserialize_with = "or_default")]
    labels: Vec<String>,
    comment: Option<Comments>,
    #[serde(deserialize_with = "time")]
    updated: Timestamp,
    /// Points, and other fields that a site made for itself.
    #[serde(flatten)]
    other: Map<String, Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawKind {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    subtask: bool,
    #[serde(default)]
    hierarchy_level: i32,
}

#[derive(Deserialize)]
struct Named {
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
struct RawParent {
    id: String,
    key: String,
    #[serde(default)]
    fields: ParentFields,
}

#[derive(Default, Deserialize)]
struct ParentFields {
    #[serde(default)]
    summary: String,
}

#[derive(Deserialize)]
struct Comments {
    #[serde(default)]
    total: u32,
}

/// Jira sends `null` for some fields that are empty.
fn or_default<'de, D: Deserializer<'de>, T: Default + Deserialize<'de>>(
    raw: D,
) -> Result<T, D::Error> {
    Ok(Option::deserialize(raw)?.unwrap_or_default())
}

/// Jira writes `2026-12-24T13:00:00.000+0100`.
pub(super) fn time<'de, D: Deserializer<'de>>(raw: D) -> Result<Timestamp, D::Error> {
    let text = String::deserialize(raw)?;
    Timestamp::strptime("%Y-%m-%dT%H:%M:%S%.f%z", &text)
        .or_else(|_| text.parse())
        .map_err(serde::de::Error::custom)
}

impl Jira {
    /// The id of everything on the board, in its order.
    pub async fn numbers(&self, board: &Board) -> Result<Vec<ItemId>, JiraError> {
        self.numbers_now(board, &[]).await
    }

    /// Up to 100 items. Those that are gone or hidden from me are left out.
    pub async fn items(&self, ids: &[ItemId], board: &Board) -> Result<Vec<Item>, JiraError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<_> = ids.iter().map(ItemId::as_str).collect();
        let question = json!({ "issueIdsOrKeys": ids, "fields": fields(board) });
        let found: Issues = self.ask("/rest/api/3/issue/bulkfetch", &question).await?;
        Ok(to_items(found.issues, board))
    }

    /// Any number of items, one request after another.
    async fn all_items(&self, ids: &[ItemId], board: &Board) -> Result<Vec<Item>, JiraError> {
        let mut all = Vec::new();
        for ids in ids.chunks(PER_REQUEST) {
            all.extend(self.items(ids, board).await?);
        }
        Ok(all)
    }

    /// What changed on the board in the last `minutes`. `known` are the items
    /// we have or are loading, and `mine` those with a change of my own that a
    /// search may not show yet.
    pub async fn check(
        &self,
        board: &Board,
        known: &HashSet<ItemId>,
        mine: &[ItemId],
        minutes: u32,
    ) -> Result<Checked, JiraError> {
        let started = Instant::now();
        let (now, own) = tokio::join!(
            self.now_and_numbers(board, mine),
            self.all_items(mine, board),
        );
        let ((board, order), mut items) = (now?, own?);
        let have: HashSet<_> = items.iter().map(|item| &item.id).collect();
        let gone = mine.iter().filter(|id| !have.contains(id));
        let gone = gone.cloned().collect();
        items.extend(self.changed(&board, known, minutes).await?);
        let have: HashSet<_> = items.iter().map(|item| item.id.clone()).collect();
        let new = missing(order.iter(), known, &have);
        items.extend(self.all_items(&new, &board).await?);
        let subtasks: Vec<_> = items
            .iter()
            .filter(|item| order.contains(&item.id))
            .flat_map(|item| item.subtasks.clone())
            .collect();
        let have: HashSet<_> = items.iter().map(|item| item.id.clone()).collect();
        let new = missing(subtasks.iter(), known, &have);
        items.extend(self.all_items(&new, &board).await?);
        Ok(Checked {
            started,
            sprints: board.sprints,
            order,
            items,
            gone,
        })
    }

    /// The board with its sprints as they are now, and what is on it.
    async fn now_and_numbers(
        &self,
        board: &Board,
        mine: &[ItemId],
    ) -> Result<(Board, Vec<ItemId>), JiraError> {
        if board.sprints.is_none() {
            return Ok((board.clone(), self.numbers_now(board, mine).await?));
        }
        let expected = board.running_sprint().map(|sprint| &sprint.id);
        let (sprints, numbers) =
            tokio::join!(self.sprints(&board.id), self.numbers_now(board, mine));
        let current = Board {
            sprints: sprints?,
            ..board.clone()
        };
        // Another sprint may be running by now, with other items.
        let numbers = if current.running_sprint().map(|sprint| &sprint.id) == expected {
            numbers?
        } else {
            self.numbers_now(&current, mine).await?
        };
        Ok((current, numbers))
    }

    /// Jira brings its search up to date for `mine` first.
    pub(super) async fn numbers_now(
        &self,
        board: &Board,
        mine: &[ItemId],
    ) -> Result<Vec<ItemId>, JiraError> {
        let id = board.id.as_str();
        if board.sprints.is_some() {
            let Some(sprint) = board.running_sprint() else {
                return Ok(Vec::new());
            };
            let path = format!("/rest/software/1.0/sprint/{}/issue", sprint.id.as_str());
            return self.list(&path, None, mine).await;
        }
        let path = format!("/rest/software/1.0/board/{id}/issue");
        // Epics have a list of their own, so they aren't cards.
        let cards = match &board.filter {
            None => "hierarchyLevel < 1".to_owned(),
            Some(filter) => format!("hierarchyLevel < 1 AND ({filter})"),
        };
        let cards = Some(cards.as_str());
        if !board.backlog {
            return self.list(&path, cards, mine).await;
        }
        let backlog = format!("/rest/software/1.0/board/{id}/backlog");
        let (all, backlog) = tokio::join!(
            self.list(&path, cards, mine),
            self.list(&backlog, None, mine)
        );
        let backlog: HashSet<_> = backlog?.into_iter().collect();
        Ok(all?
            .into_iter()
            .filter(|id| !backlog.contains(id))
            .collect())
    }

    async fn list(
        &self,
        path: &str,
        jql: Option<&str>,
        mine: &[ItemId],
    ) -> Result<Vec<ItemId>, JiraError> {
        let mut all = Vec::new();
        let mut page: Option<String> = None;
        loop {
            let mut query = vec![("fields", "id"), ("maxResults", NUMBERS)];
            // Jira takes at most 50 of these.
            query.extend(
                mine.iter()
                    .take(50)
                    .map(|id| ("reconcileIssues", id.as_str())),
            );
            query.extend(jql.map(|jql| ("jql", jql)));
            query.extend(page.as_deref().map(|page| ("nextPageToken", page)));
            let numbers: Numbers = self.get(path, &query).await?;
            if numbers.issues.is_empty() {
                return Ok(all);
            }
            let ids = numbers.issues.into_iter().map(|issue| issue.id);
            all.extend(ids.map(ItemId::new));
            page = numbers.next_page_token;
            if page.is_none() {
                return Ok(all);
            }
        }
    }

    /// Items we know that changed lately. It counts back from now, because
    /// Jira searches in the time zone of my account and only to the minute.
    async fn changed(
        &self,
        board: &Board,
        known: &HashSet<ItemId>,
        minutes: u32,
    ) -> Result<Vec<Item>, JiraError> {
        let recent = format!("updated >= -{minutes}m");
        let ids = match (&board.sprints, board.running_sprint()) {
            (Some(_), None) => return Ok(Vec::new()),
            (Some(_), Some(sprint)) => {
                let path = format!("/rest/software/1.0/sprint/{}/issue", sprint.id.as_str());
                // Subtasks can be missing from that list.
                let subtasks = format!("hierarchyLevel = -1 AND {recent}");
                let (items, subtasks) = tokio::join!(
                    self.list(&path, Some(&recent), &[]),
                    self.list("/rest/api/3/search/jql", Some(&subtasks), &[]),
                );
                let mut ids = items?;
                ids.extend(subtasks?);
                ids
            }
            (None, _) => {
                let path = format!("/rest/software/1.0/board/{}/issue", board.id.as_str());
                self.list(&path, Some(&recent), &[]).await?
            }
        };
        let mut seen = HashSet::new();
        let ids: Vec<_> = ids
            .into_iter()
            .filter(|id| known.contains(id) && seen.insert(id.clone()))
            .collect();
        self.all_items(&ids, board).await
    }
}

fn missing<'a>(
    ids: impl Iterator<Item = &'a ItemId>,
    known: &HashSet<ItemId>,
    have: &HashSet<ItemId>,
) -> Vec<ItemId> {
    let mut seen = HashSet::new();
    ids.filter(|id| !known.contains(id) && !have.contains(id) && seen.insert(*id))
        .cloned()
        .collect()
}

fn fields(board: &Board) -> Vec<&str> {
    let mut fields = FIELDS.to_vec();
    if let Estimate::Points(field) = &board.estimate {
        fields.push(field.as_str());
    }
    let own = [&board.flag, &board.sprint_field];
    fields.extend(own.into_iter().flatten().map(FieldId::as_str));
    fields
}

pub(super) fn to_items(raw: Vec<RawItem>, board: &Board) -> Vec<Item> {
    raw.into_iter().map(|raw| to_item(raw, board)).collect()
}

fn to_item(raw: RawItem, board: &Board) -> Item {
    let fields = raw.fields;
    let number = |id: &str| fields.other.get(id).and_then(Value::as_f64);
    let estimate = match &board.estimate {
        Estimate::None => None,
        Estimate::Points(field) => number(field.as_str()),
        // Jira keeps seconds.
        Estimate::Hours => number("timeoriginalestimate").map(|seconds| seconds / 3600.0),
    };
    // The flag is a list of boxes, and Jira has only one: "Impediment".
    let blocked = board
        .flag
        .as_ref()
        .and_then(|flag| fields.other.get(flag.as_str())?.as_array())
        .is_some_and(|boxes| !boxes.is_empty());
    let sprint = board
        .sprint_field
        .as_ref()
        .and_then(|field| fields.other.get(field.as_str()))
        .and_then(sprint);
    Item {
        id: ItemId::new(raw.id),
        number: Text::clean(&raw.key),
        title: Text::clean(&fields.summary),
        kind: kind(&fields.issuetype),
        project: ProjectId::new(fields.project.id),
        status: StatusId::new(fields.status.id),
        person: fields.assignee.map(Into::into),
        parent: fields.parent.map(|parent| Parent {
            id: ItemId::new(parent.id),
            number: Text::clean(&parent.key),
            title: Text::clean(&parent.fields.summary),
        }),
        sprint,
        subtasks: fields
            .subtasks
            .into_iter()
            .map(|subtask| ItemId::new(subtask.id))
            .collect(),
        priority: fields.priority.map(|priority| Priority {
            name: Text::clean(&priority.name),
        }),
        due: fields.duedate,
        estimate,
        labels: fields
            .labels
            .iter()
            .map(|label| Text::clean(label))
            .collect(),
        blocked,
        comments: fields.comment.map_or(0, |comments| comments.total),
        updated: fields.updated,
    }
}

/// Jira lists every sprint an item was ever in.
fn sprint(all: &Value) -> Option<SprintId> {
    let open = all
        .as_array()?
        .iter()
        .find(|sprint| sprint["state"] != "closed")?;
    Some(SprintId::new(open["id"].as_u64()?.to_string()))
}

fn kind(raw: &RawKind) -> Kind {
    let level = if raw.subtask {
        Level::Subtask
    } else if raw.hierarchy_level > 0 {
        Level::Epic
    } else {
        Level::Item
    };
    Kind {
        id: KindId::new(&raw.id),
        name: Text::clean(&raw.name),
        level,
    }
}
