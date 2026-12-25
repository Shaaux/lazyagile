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

const MAX_ITEMS_PER_REQUEST: usize = 100;
const MAX_IDS_PER_REQUEST: &str = "5000";

const SECONDS_PER_HOUR: f64 = 3600.0;
const MAX_RECONCILED_ITEMS: usize = 50;
const WITHOUT_EPICS: &str = "hierarchyLevel < 1";

const CARD_FIELDS: [&str; 13] = [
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
struct ItemIdPage {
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
    #[serde(deserialize_with = "jira_time")]
    updated: Timestamp,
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

pub(super) fn jira_time<'de, D: Deserializer<'de>>(raw: D) -> Result<Timestamp, D::Error> {
    let text = String::deserialize(raw)?;
    read_time(&text).map_err(serde::de::Error::custom)
}

/// Jira writes `2026-12-24T13:00:00.000+0100`.
pub(super) fn read_time(text: &str) -> Result<Timestamp, jiff::Error> {
    Timestamp::strptime("%Y-%m-%dT%H:%M:%S%.f%z", text).or_else(|_| text.parse())
}

impl RawItem {
    pub(super) fn other_fields(&self) -> Value {
        Value::Object(self.fields.other.clone())
    }
}

impl Jira {
    pub async fn item_ids(&self, board: &Board) -> Result<Vec<ItemId>, JiraError> {
        self.up_to_date_item_ids(board, &[]).await
    }

    /// Jira silently leaves out items that are gone or hidden from me.
    pub async fn items(&self, ids: &[ItemId], board: &Board) -> Result<Vec<Item>, JiraError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<_> = ids.iter().map(ItemId::as_str).collect();
        let question = json!({ "issueIdsOrKeys": ids, "fields": fields(board) });
        let found: Issues = self
            .post_query("/rest/api/3/issue/bulkfetch", &question)
            .await?;
        Ok(to_items(found.issues, board))
    }

    async fn items_in_batches(
        &self,
        ids: &[ItemId],
        board: &Board,
    ) -> Result<Vec<Item>, JiraError> {
        let mut all = Vec::new();
        for ids in ids.chunks(MAX_ITEMS_PER_REQUEST) {
            all.extend(self.items(ids, board).await?);
        }
        Ok(all)
    }

    pub async fn check(
        &self,
        board: &Board,
        known: &HashSet<ItemId>,
        changed_by_me: &[ItemId],
        minutes_back: u32,
    ) -> Result<Checked, JiraError> {
        let started = Instant::now();
        let (now, own) = tokio::join!(
            self.current_board_and_item_ids(board, changed_by_me),
            self.items_in_batches(changed_by_me, board),
        );
        let ((board, order), mut items) = (now?, own?);
        let have: HashSet<_> = items.iter().map(|item| &item.id).collect();
        let gone = changed_by_me.iter().filter(|id| !have.contains(id));
        let gone = gone.cloned().collect();
        items.extend(self.recently_changed(&board, known, minutes_back).await?);
        let have: HashSet<_> = items.iter().map(|item| item.id.clone()).collect();
        let new = missing(order.iter(), known, &have);
        items.extend(self.items_in_batches(&new, &board).await?);
        let subtasks: Vec<_> = items
            .iter()
            .filter(|item| order.contains(&item.id))
            .flat_map(|item| item.subtasks.clone())
            .collect();
        let have: HashSet<_> = items.iter().map(|item| item.id.clone()).collect();
        let new = missing(subtasks.iter(), known, &have);
        items.extend(self.items_in_batches(&new, &board).await?);
        Ok(Checked {
            started,
            sprints: board.sprints,
            order,
            items,
            gone,
        })
    }

    async fn current_board_and_item_ids(
        &self,
        board: &Board,
        changed_by_me: &[ItemId],
    ) -> Result<(Board, Vec<ItemId>), JiraError> {
        if board.sprints.is_none() {
            return Ok((
                board.clone(),
                self.up_to_date_item_ids(board, changed_by_me).await?,
            ));
        }
        let expected = board.running_sprint().map(|sprint| &sprint.id);
        let (sprints, ids) = tokio::join!(
            self.sprints(&board.id),
            self.up_to_date_item_ids(board, changed_by_me)
        );
        let current = Board {
            sprints: sprints?,
            ..board.clone()
        };
        // Another sprint may be running by now, with other items.
        let ids = if current.running_sprint().map(|sprint| &sprint.id) == expected {
            ids?
        } else {
            self.up_to_date_item_ids(&current, changed_by_me).await?
        };
        Ok((current, ids))
    }

    pub(super) async fn up_to_date_item_ids(
        &self,
        board: &Board,
        changed_by_me: &[ItemId],
    ) -> Result<Vec<ItemId>, JiraError> {
        let id = board.id.as_str();
        if board.sprints.is_some() {
            let Some(sprint) = board.running_sprint() else {
                return Ok(Vec::new());
            };
            let path = format!("/rest/software/1.0/sprint/{}/issue", sprint.id.as_str());
            return self.list_item_ids(&path, None, changed_by_me).await;
        }
        let path = format!("/rest/software/1.0/board/{id}/issue");
        let cards = match &board.filter_jql {
            None => WITHOUT_EPICS.to_owned(),
            Some(filter) => format!("{WITHOUT_EPICS} AND ({filter})"),
        };
        let cards = Some(cards.as_str());
        if !board.backlog {
            return self.list_item_ids(&path, cards, changed_by_me).await;
        }
        let backlog = format!("/rest/software/1.0/board/{id}/backlog");
        let (all, backlog) = tokio::join!(
            self.list_item_ids(&path, cards, changed_by_me),
            self.list_item_ids(&backlog, None, changed_by_me)
        );
        let backlog: HashSet<_> = backlog?.into_iter().collect();
        Ok(all?
            .into_iter()
            .filter(|id| !backlog.contains(id))
            .collect())
    }

    async fn list_item_ids(
        &self,
        path: &str,
        jql: Option<&str>,
        changed_by_me: &[ItemId],
    ) -> Result<Vec<ItemId>, JiraError> {
        let mut all = Vec::new();
        let mut page: Option<String> = None;
        loop {
            let mut query = vec![("fields", "id"), ("maxResults", MAX_IDS_PER_REQUEST)];
            query.extend(
                changed_by_me
                    .iter()
                    .take(MAX_RECONCILED_ITEMS)
                    .map(|id| ("reconcileIssues", id.as_str())),
            );
            query.extend(jql.map(|jql| ("jql", jql)));
            query.extend(page.as_deref().map(|page| ("nextPageToken", page)));
            let found: ItemIdPage = self.get(path, &query).await?;
            if found.issues.is_empty() {
                return Ok(all);
            }
            let ids = found.issues.into_iter().map(|issue| issue.id);
            all.extend(ids.map(ItemId::new));
            page = found.next_page_token;
            if page.is_none() {
                return Ok(all);
            }
        }
    }

    /// Counts back from now, because Jira searches in the time zone of my account.
    async fn recently_changed(
        &self,
        board: &Board,
        known: &HashSet<ItemId>,
        minutes_back: u32,
    ) -> Result<Vec<Item>, JiraError> {
        let recent = format!("updated >= -{minutes_back}m");
        let ids = match (&board.sprints, board.running_sprint()) {
            (Some(_), None) => return Ok(Vec::new()),
            (Some(_), Some(sprint)) => {
                let path = format!("/rest/software/1.0/sprint/{}/issue", sprint.id.as_str());
                // Subtasks can be missing from that list.
                let subtasks = format!("hierarchyLevel = -1 AND {recent}");
                let (items, subtasks) = tokio::join!(
                    self.list_item_ids(&path, Some(&recent), &[]),
                    self.list_item_ids("/rest/api/3/search/jql", Some(&subtasks), &[]),
                );
                let mut ids = items?;
                ids.extend(subtasks?);
                ids
            }
            (None, _) => {
                let path = format!("/rest/software/1.0/board/{}/issue", board.id.as_str());
                self.list_item_ids(&path, Some(&recent), &[]).await?
            }
        };
        let mut seen = HashSet::new();
        let ids: Vec<_> = ids
            .into_iter()
            .filter(|id| known.contains(id) && seen.insert(id.clone()))
            .collect();
        self.items_in_batches(&ids, board).await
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
    let mut fields = CARD_FIELDS.to_vec();
    if let Estimate::Points(field) = &board.estimate {
        fields.push(field.as_str());
    }
    let own = [&board.flag_field, &board.sprint_field];
    fields.extend(own.into_iter().flatten().map(FieldId::as_str));
    fields
}

pub(super) fn to_items(raw: Vec<RawItem>, board: &Board) -> Vec<Item> {
    raw.into_iter().map(|raw| to_item(raw, board)).collect()
}

pub(super) fn to_item(raw: RawItem, board: &Board) -> Item {
    let fields = raw.fields;
    let number = |id: &str| fields.other.get(id).and_then(Value::as_f64);
    let estimate = match &board.estimate {
        Estimate::None => None,
        Estimate::Points(field) => number(field.as_str()),
        Estimate::Hours => number("timeoriginalestimate").map(|seconds| seconds / SECONDS_PER_HOUR),
    };
    // The flag is a list of boxes, and Jira has only one: "Impediment".
    let blocked = board
        .flag_field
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
