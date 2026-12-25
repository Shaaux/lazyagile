use std::collections::HashMap;

use jiff::Timestamp;
use rules::{
    Board, BoardId, Column, Estimate, FieldId, Group, ProjectId, Rights, Sprint, SprintId, Sprints,
    Status, StatusId, Text,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::{Jira, JiraError, Site};

const HOURS: &str = "timeoriginalestimate";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardName {
    pub id: BoardId,
    pub name: Text,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page<T> {
    values: Vec<T>,
    is_last: bool,
}

#[derive(Deserialize)]
struct RawBoard {
    id: u64,
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Configuration {
    #[serde(default)]
    name: String,
    column_config: RawColumns,
    estimation: Option<Estimation>,
    filter: Option<Reference>,
    sub_query: Option<SubQuery>,
}

#[derive(Deserialize)]
struct SubQuery {
    #[serde(default)]
    query: String,
}

#[derive(Deserialize)]
struct RawColumns {
    columns: Vec<RawColumn>,
}

#[derive(Deserialize)]
struct RawColumn {
    #[serde(default)]
    name: String,
    #[serde(default)]
    statuses: Vec<Reference>,
}

#[derive(Deserialize)]
struct Reference {
    id: String,
}

#[derive(Deserialize)]
struct Estimation {
    field: Option<EstimationField>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EstimationField {
    field_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawStatus {
    id: String,
    #[serde(default)]
    name: String,
    status_category: Category,
}

#[derive(Deserialize)]
struct Category {
    key: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSprint {
    id: u64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    goal: Option<String>,
    state: String,
    start_date: Option<Timestamp>,
    end_date: Option<Timestamp>,
}

#[derive(Default, Deserialize)]
struct Features {
    #[serde(default)]
    features: Vec<Feature>,
}

#[derive(Deserialize)]
struct Feature {
    #[serde(default)]
    feature: String,
    #[serde(default)]
    state: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SiteField {
    id: String,
    #[serde(default)]
    name: String,
    untranslated_name: Option<String>,
    #[serde(default)]
    schema: FieldSchema,
}

#[derive(Default, Deserialize)]
struct FieldSchema {
    #[serde(default)]
    custom: String,
}

impl SiteField {
    fn is_flag(&self) -> bool {
        self.untranslated_name.as_ref().unwrap_or(&self.name) == "Flagged"
    }

    /// A site can have a field of its own that is also called "Sprint".
    fn is_sprint(&self) -> bool {
        self.schema.custom == "com.pyxis.greenhopper.jira:gh-sprint"
    }
}

#[derive(Deserialize)]
struct Filter {
    #[serde(default)]
    jql: String,
}

#[derive(Deserialize)]
struct Permissions {
    permissions: HashMap<String, Permission>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Permission {
    have_permission: bool,
}

impl Jira {
    pub fn site(&self) -> &Site {
        &self.site
    }

    pub async fn boards(&self) -> Result<Vec<BoardName>, JiraError> {
        let raw: Vec<RawBoard> = self.pages("/rest/agile/1.0/board", &[]).await?;
        let mut boards: Vec<_> = raw
            .into_iter()
            .map(|board| BoardName {
                id: BoardId::new(board.id.to_string()),
                name: Text::clean(&board.name),
            })
            .collect();
        boards.sort_by_key(|board| board.name.as_str().to_lowercase());
        Ok(boards)
    }

    pub async fn board(&self, id: &BoardId) -> Result<Board, JiraError> {
        let path = format!("/rest/agile/1.0/board/{}/configuration", id.as_str());
        let (configuration, statuses, features, special_fields) = tokio::join!(
            self.get::<Configuration>(&path, &[]),
            self.get::<Vec<RawStatus>>("/rest/api/3/status", &[]),
            self.features(id),
            self.flag_and_sprint_fields(),
        );
        let (configuration, features) = (configuration?, features?);
        let (flag, sprint_field) = special_fields?;
        let (sprints, backlog, ranked) = tokio::join!(
            self.sprints_if_used(id, features.as_ref()),
            self.has_backlog(id, features.as_ref()),
            self.is_ranked(configuration.filter.as_ref()),
        );
        let statuses = statuses?;
        let statuses = statuses.iter().map(Status::from);
        let mut statuses: HashMap<_, _> =
            statuses.map(|status| (status.id.clone(), status)).collect();
        let columns = columns(&configuration.column_config, &statuses);
        for status in columns.iter().flat_map(|column| &column.statuses) {
            statuses.remove(&status.id);
        }
        let filter = configuration.sub_query.map(|sub| sub.query.trim().into());
        Ok(Board {
            id: id.clone(),
            name: Text::clean(&configuration.name),
            columns,
            statuses_without_column: statuses.into_values().collect(),
            estimate: estimate(configuration.estimation),
            flag_field: flag,
            sprint_field,
            filter_jql: filter.filter(|filter: &String| !filter.is_empty()),
            sprints: sprints?,
            backlog: backlog?,
            order_can_change: ranked?,
        })
    }

    pub async fn sprints(&self, id: &BoardId) -> Result<Option<Sprints>, JiraError> {
        let path = format!("/rest/agile/1.0/board/{}/sprint", id.as_str());
        let raw = self
            .pages::<RawSprint>(&path, &[("state", "active,future")])
            .await;
        let raw = match raw {
            // Jira refuses the question for a board that has none.
            Err(JiraError::Refused(_)) => return Ok(None),
            other => other?,
        };
        let (running, planned) = raw
            .into_iter()
            .partition::<Vec<_>, _>(|s| s.state == "active");
        let sprints = |raw: Vec<RawSprint>| raw.into_iter().map(Sprint::from).collect();
        Ok(Some(Sprints {
            running: sprints(running),
            planned: sprints(planned),
        }))
    }

    pub async fn rights(&self, project: &ProjectId) -> Result<Rights, JiraError> {
        let query = [
            ("projectId", project.as_str()),
            (
                "permissions",
                "TRANSITION_ISSUES,ASSIGN_ISSUES,SCHEDULE_ISSUES",
            ),
        ];
        let raw: Permissions = self.get("/rest/api/3/mypermissions", &query).await?;
        let may = |name: &str| {
            raw.permissions
                .get(name)
                .is_some_and(|right| right.have_permission)
        };
        Ok(Rights {
            move_items: may("TRANSITION_ISSUES"),
            assign: may("ASSIGN_ISSUES"),
            order: may("SCHEDULE_ISSUES"),
        })
    }

    async fn flag_and_sprint_fields(
        &self,
    ) -> Result<(Option<FieldId>, Option<FieldId>), JiraError> {
        let fields: Vec<SiteField> = self.get("/rest/api/3/field", &[]).await?;
        let find = |is_wanted: fn(&SiteField) -> bool| {
            let field = fields.iter().find(|field| is_wanted(field))?;
            Some(FieldId::new(&field.id))
        };
        Ok((find(SiteField::is_flag), find(SiteField::is_sprint)))
    }

    /// Jira only answers this for boards that a team manages itself.
    async fn features(&self, id: &BoardId) -> Result<Option<Features>, JiraError> {
        let path = format!("/rest/agile/1.0/board/{}/features", id.as_str());
        match self.get(&path, &[]).await {
            Ok(features) => Ok(Some(features)),
            Err(JiraError::Refused(_) | JiraError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn sprints_if_used(
        &self,
        id: &BoardId,
        features: Option<&Features>,
    ) -> Result<Option<Sprints>, JiraError> {
        if features.is_some_and(|features| !features.has("jsw.agility.sprints")) {
            return Ok(None);
        }
        self.sprints(id).await
    }

    async fn has_backlog(
        &self,
        id: &BoardId,
        features: Option<&Features>,
    ) -> Result<bool, JiraError> {
        if let Some(features) = features {
            return Ok(features.has("jsw.agility.backlog"));
        }
        let path = format!("/rest/software/1.0/board/{}/backlog", id.as_str());
        let query = [("maxResults", "1"), ("fields", "id")];
        match self.get::<serde_json::Value>(&path, &query).await {
            Ok(_) => Ok(true),
            Err(JiraError::Refused(_) | JiraError::NotFound) => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// If I may not see the filter, Jira decides when I try to change the order.
    async fn is_ranked(&self, filter: Option<&Reference>) -> Result<bool, JiraError> {
        let Some(filter) = filter else {
            return Ok(true);
        };
        let path = format!("/rest/api/3/filter/{}", filter.id);
        match self.get::<Filter>(&path, &[]).await {
            Ok(filter) => Ok(sorted_by_rank(&filter.jql)),
            Err(JiraError::Refused(_) | JiraError::NotAllowed(_) | JiraError::NotFound) => Ok(true),
            Err(error) => Err(error),
        }
    }

    async fn pages<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<Vec<T>, JiraError> {
        let mut all = Vec::new();
        loop {
            let start = all.len().to_string();
            let mut query = query.to_vec();
            query.push(("startAt", &start));
            let page: Page<T> = self.get(path, &query).await?;
            if page.values.is_empty() {
                return Ok(all);
            }
            all.extend(page.values);
            if page.is_last {
                return Ok(all);
            }
        }
    }
}

impl Features {
    fn has(&self, name: &str) -> bool {
        self.features
            .iter()
            .any(|feature| feature.feature == name && feature.state == "ENABLED")
    }
}

impl From<RawSprint> for Sprint {
    fn from(raw: RawSprint) -> Self {
        Self {
            id: SprintId::new(raw.id.to_string()),
            name: Text::clean(&raw.name),
            goal: Text::clean(raw.goal.as_deref().unwrap_or_default()),
            start: raw.start_date,
            end: raw.end_date,
        }
    }
}

impl From<&RawStatus> for Status {
    fn from(raw: &RawStatus) -> Self {
        Self {
            id: StatusId::new(&raw.id),
            name: Text::clean(&raw.name),
            group: match raw.status_category.key.as_str() {
                "done" => Group::Done,
                "indeterminate" => Group::InProgress,
                _ => Group::ToDo,
            },
        }
    }
}

fn columns(raw: &RawColumns, statuses: &HashMap<StatusId, Status>) -> Vec<Column> {
    let known = |raw: &Reference| statuses.get(&StatusId::new(&raw.id)).cloned();
    raw.columns
        .iter()
        .map(|column| Column {
            name: Text::clean(&column.name),
            statuses: column.statuses.iter().filter_map(known).collect(),
        })
        .collect()
}

fn estimate(raw: Option<Estimation>) -> Estimate {
    match raw.and_then(|estimation| estimation.field) {
        None => Estimate::None,
        Some(field) if field.field_id == HOURS => Estimate::Hours,
        Some(field) => Estimate::Points(FieldId::new(field.field_id)),
    }
}

/// Jira's own boards end with `ORDER BY Rank ASC`. Without any order, a
/// board uses the rank as well.
fn sorted_by_rank(jql: &str) -> bool {
    let jql = jql.to_lowercase().replace(',', " , ");
    let words: Vec<_> = jql.split_whitespace().collect();
    let order = words.windows(2).rposition(|pair| pair == ["order", "by"]);
    order.is_none_or(|at| {
        let mut words = words.iter().skip(at + 2);
        let first = words.next().map(|word| word.trim_matches(['"', '\'']));
        first == Some("rank") && words.next() != Some(&"desc")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_board_that_is_sorted_by_rank() {
        assert!(sorted_by_rank("project = LA ORDER BY Rank ASC"));
        assert!(sorted_by_rank("project = LA order  by rank, created"));
        assert!(sorted_by_rank("project = LA"));
        assert!(sorted_by_rank(r#"project = LA ORDER BY "Rank" ASC"#));
        assert!(sorted_by_rank("project = LA ORDER BY Rank,created DESC"));
        // Upside down, before and after would change places.
        assert!(!sorted_by_rank("project = LA ORDER BY Rank DESC"));
        assert!(!sorted_by_rank("project = LA ORDER BY priority, Rank"));
        assert!(!sorted_by_rank("ORDER BY"));
    }
}
