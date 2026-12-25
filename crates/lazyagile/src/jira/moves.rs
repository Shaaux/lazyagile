use std::collections::BTreeMap;

use reqwest::{Method, RequestBuilder, Response, StatusCode};
use rules::{Board, FieldId, ItemId, Kind, Person, ProjectId, StatusId, Text, Workflow};
use serde::Deserialize;
use serde_json::{Map, Value as Json, json};

use super::error::{self, Refusal};
use super::{ChangeError, Jira, JiraError, RawPerson};
use crate::change::{Change, Choice, Field, FieldAnswer, FieldKind, Side, Target, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moves {
    pub status: StatusId,
    pub moves: Vec<Move>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub id: MoveId,
    pub to: StatusId,
    fields: Vec<MoveField>,
}

#[cfg(test)]
impl Move {
    pub fn for_test(to: StatusId) -> Self {
        Self {
            id: MoveId(String::new()),
            to,
            fields: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MoveId(String);

#[derive(Clone, Debug, PartialEq, Eq)]
struct MoveField {
    field: Field,
    required: bool,
}

#[derive(Deserialize)]
struct RawTransitions {
    transitions: Vec<RawTransition>,
}

#[derive(Deserialize)]
struct RawTransition {
    id: String,
    to: Reference,
    #[serde(default)]
    fields: BTreeMap<String, RawField>,
}

#[derive(Deserialize)]
struct Reference {
    id: String,
}

#[derive(Deserialize)]
struct EditFields {
    fields: BTreeMap<String, RawField>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawField {
    #[serde(default)]
    required: bool,
    #[serde(default)]
    has_default_value: bool,
    #[serde(default)]
    name: String,
    schema: Schema,
    #[serde(default)]
    allowed_values: Vec<AllowedValue>,
}

#[derive(Deserialize)]
struct Schema {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    custom: String,
    #[serde(default)]
    system: String,
}

#[derive(Deserialize)]
struct AllowedValue {
    #[serde(default)]
    id: String,
    /// Jira's own fields have a name, and others a value.
    name: Option<String>,
    value: Option<String>,
}

#[derive(Deserialize)]
struct RawValues {
    fields: Map<String, Json>,
}

#[derive(Deserialize)]
struct WhereItIs {
    fields: StatusField,
}

#[derive(Deserialize)]
struct StatusField {
    status: Reference,
}

#[derive(Deserialize)]
struct WhoHasIt {
    fields: PersonField,
}

#[derive(Deserialize)]
struct PersonField {
    assignee: Option<RawPerson>,
}

#[derive(Default, Deserialize)]
struct Results {
    #[serde(default)]
    entries: Vec<ItemResult>,
}

#[derive(Deserialize)]
struct ItemResult {
    status: u16,
    #[serde(default)]
    errors: Vec<String>,
}

#[derive(Deserialize)]
struct Workflows {
    #[serde(default)]
    statuses: Vec<WorkflowStatus>,
    #[serde(default)]
    workflows: Vec<RawWorkflow>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkflowStatus {
    id: String,
    status_reference: String,
}

#[derive(Deserialize)]
struct RawWorkflow {
    #[serde(default)]
    transitions: Vec<WorkflowTransition>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkflowTransition {
    #[serde(rename = "type")]
    kind: String,
    to_status_reference: Option<String>,
    #[serde(default)]
    links: Vec<Link>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Link {
    from_status_reference: Option<String>,
}

impl Jira {
    pub async fn moves(&self, item: &ItemId) -> Result<Moves, JiraError> {
        let path = format!("/rest/api/3/issue/{}", item.as_str());
        let list = format!("{path}/transitions");
        let (item, transitions) = tokio::join!(
            self.get::<WhereItIs>(&path, &[("fields", "status")]),
            self.get::<RawTransitions>(&list, &[("expand", "transitions.fields")]),
        );
        let moves = transitions?.transitions.into_iter().map(Move::from);
        Ok(Moves {
            status: StatusId::new(item?.fields.status.id),
            moves: moves.collect(),
        })
    }

    pub async fn workflow(&self, project: &ProjectId, kind: &Kind) -> Result<Workflow, JiraError> {
        let question = json!({
            "projectAndIssueTypes": [
                { "projectId": project.as_str(), "issueTypeId": kind.id.as_str() }
            ]
        });
        let raw: Workflows = self.post_query("/rest/api/3/workflows", &question).await?;
        Ok(raw.into())
    }

    pub async fn save(
        &self,
        change: &Change,
        board: &Board,
        me: &Person,
    ) -> Result<Option<StatusId>, ChangeError> {
        match change {
            Change::Move {
                item,
                to: Target::Column(column),
                answers,
            } => {
                let column = board.columns.get(*column);
                let statuses = column.map_or_default(|column| {
                    column.statuses.iter().map(|status| &status.id).collect()
                });
                self.move_to_first_allowed(item, statuses, answers)
                    .await
                    .map(Some)
            }
            Change::Move {
                item,
                to: Target::Status(status),
                answers,
            } => self
                .move_to_first_allowed(item, vec![status], answers)
                .await
                .map(Some),
            Change::Move {
                item,
                to: Target::Sprint(sprint),
                ..
            } => {
                let path = format!("/rest/agile/1.0/sprint/{}/issue", sprint.as_str());
                self.send_to_sprint_or_backlog(&path, item).await
            }
            Change::Move {
                item,
                to: Target::Backlog,
                ..
            } => {
                let path = if board.sprints.is_some() {
                    "/rest/agile/1.0/backlog/issue".to_owned()
                } else {
                    format!("/rest/agile/1.0/backlog/{}/issue", board.id.as_str())
                };
                self.send_to_sprint_or_backlog(&path, item).await
            }
            Change::Rank {
                item,
                next_to,
                side,
            } => self.save_rank(item, next_to, *side).await,
            Change::AssignToMe { item } => self.save_assign(item, me).await,
        }
    }

    async fn move_to_first_allowed(
        &self,
        item: &ItemId,
        statuses: Vec<&StatusId>,
        answers: &[FieldAnswer],
    ) -> Result<StatusId, ChangeError> {
        let now = self.moves(item).await?;
        if statuses.contains(&&now.status) {
            return Ok(now.status);
        }
        let step = statuses
            .iter()
            .find_map(|status| now.moves.iter().find(|step| step.to == **status));
        let Some(step) = step else {
            let reason = Text::clean("Jira doesn't allow this move");
            return Err(JiraError::Refused(reason).into());
        };
        self.ask_for_empty_required_fields(item, step, answers)
            .await?;
        let (on_move, first): (Vec<_>, Vec<_>) = answers
            .iter()
            .partition(|answer| step.has(&answer.field.id));
        if !first.is_empty() {
            self.save_answers_on_item(item, step, &first).await?;
        }
        let path = format!("/rest/api/3/issue/{}/transitions", item.as_str());
        let body = json!({ "transition": { "id": step.id.0 }, "fields": values(&on_move) });
        self.send_change(
            self.request(Method::POST, &path).json(&body),
            item,
            Some(step),
        )
        .await?;
        Ok(step.to.clone())
    }

    async fn ask_for_empty_required_fields(
        &self,
        item: &ItemId,
        step: &Move,
        answers: &[FieldAnswer],
    ) -> Result<(), ChangeError> {
        let open: Vec<_> = step
            .fields
            .iter()
            .filter(|field| field.required)
            .map(|field| &field.field)
            .filter(|field| !answers.iter().any(|answer| answer.field.id == field.id))
            .collect();
        if open.is_empty() {
            return Ok(());
        }
        let ids: Vec<_> = open.iter().map(|field| field.id.as_str()).collect();
        let path = format!("/rest/api/3/issue/{}", item.as_str());
        let query = [("fields", ids.join(","))];
        let query = query
            .each_ref()
            .map(|(name, value)| (*name, value.as_str()));
        let known: RawValues = self.get(&path, &query).await?;
        let empty: Vec<_> = open
            .into_iter()
            .filter(|field| is_empty(known.fields.get(field.id.as_str())))
            .cloned()
            .collect();
        if empty.is_empty() {
            Ok(())
        } else {
            Err(askable(Text::default(), empty))
        }
    }

    async fn save_answers_on_item(
        &self,
        item: &ItemId,
        step: &Move,
        answers: &[&FieldAnswer],
    ) -> Result<(), ChangeError> {
        let path = format!("/rest/api/3/issue/{}", item.as_str());
        let body = json!({ "fields": values(answers) });
        self.send_change(
            self.request(Method::PUT, &path).json(&body),
            item,
            Some(step),
        )
        .await
    }

    async fn send_change(
        &self,
        request: RequestBuilder,
        item: &ItemId,
        step: Option<&Move>,
    ) -> Result<(), ChangeError> {
        let request = request.query(&[("preferFieldAssociatedErrors", "true")]);
        let response = error::send_accepting_any_status(request).await?;
        if response.status() == StatusCode::MULTI_STATUS {
            return refused_inside(response).await;
        }
        if response.status().is_success() {
            return Ok(());
        }
        let (error, refusal) = error::read_refusal(response).await;
        match (error, step) {
            (JiraError::SignedOut, _) => Err(self.signed_out_or_not_allowed().await.into()),
            (JiraError::Refused(reason), Some(step)) => Err(self
                .ask_for_named_fields(&reason, &refusal, item, step)
                .await),
            (error, _) => Err(error.into()),
        }
    }

    async fn ask_for_named_fields(
        &self,
        reason: &Text,
        refusal: &Refusal,
        item: &ItemId,
        step: &Move,
    ) -> ChangeError {
        let on_move = |id: &str| step.fields().find(|field| field.id.as_str() == id);
        let on_item = if refusal.errors.keys().all(|id| on_move(id).is_some()) {
            BTreeMap::new()
        } else {
            let path = format!("/rest/api/3/issue/{}/editmeta", item.as_str());
            match self.get::<EditFields>(&path, &[]).await {
                Ok(raw) => raw.fields,
                Err(JiraError::Refused(_) | JiraError::NotAllowed(_) | JiraError::NotFound) => {
                    return nothing_to_ask(reason);
                }
                Err(error) => return error.into(),
            }
        };
        let fields = refusal.errors.keys().map(|id| {
            let on_move = on_move(id).cloned();
            on_move.or_else(|| Some(field(id, on_item.get(id)?, false)))
        });
        match fields.collect::<Option<Vec<_>>>() {
            Some(fields) if !fields.is_empty() => askable(reason.clone(), fields),
            _ => nothing_to_ask(reason),
        }
    }

    async fn send_to_sprint_or_backlog(
        &self,
        path: &str,
        item: &ItemId,
    ) -> Result<Option<StatusId>, ChangeError> {
        let body = json!({ "issues": [item.as_str()] });
        self.send_change(self.request(Method::POST, path).json(&body), item, None)
            .await?;
        Ok(None)
    }

    async fn save_rank(
        &self,
        item: &ItemId,
        next_to: &ItemId,
        side: Side,
    ) -> Result<Option<StatusId>, ChangeError> {
        let place = match side {
            Side::Before => "rankBeforeIssue",
            Side::After => "rankAfterIssue",
        };
        let body = json!({ "issues": [item.as_str()], place: next_to.as_str() });
        let request = self
            .request(Method::PUT, "/rest/agile/1.0/issue/rank")
            .json(&body);
        self.send_change(request, item, None).await?;
        Ok(None)
    }

    async fn save_assign(
        &self,
        item: &ItemId,
        me: &Person,
    ) -> Result<Option<StatusId>, ChangeError> {
        let path = format!("/rest/api/3/issue/{}", item.as_str());
        let found: WhoHasIt = self.get(&path, &[("fields", "assignee")]).await?;
        match found.fields.assignee.map(Person::from) {
            Some(person) if person.id == me.id => Ok(None),
            Some(person) => {
                let reason = Text::clean(&format!("{} already has it", person.name));
                Err(JiraError::Refused(reason).into())
            }
            None => {
                let body = json!({ "accountId": me.id.as_str() });
                let path = format!("{path}/assignee");
                self.send_change(self.request(Method::PUT, &path).json(&body), item, None)
                    .await?;
                Ok(None)
            }
        }
    }
}

impl Move {
    pub fn fields(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().map(|field| &field.field)
    }

    fn has(&self, field: &FieldId) -> bool {
        self.fields().any(|known| known.id == *field)
    }
}

impl From<RawTransition> for Move {
    fn from(raw: RawTransition) -> Self {
        let fields = raw.fields.iter().map(|(id, raw)| MoveField {
            field: field(id, raw, true),
            required: raw.required && !raw.has_default_value,
        });
        Self {
            id: MoveId(raw.id),
            to: StatusId::new(raw.to.id),
            fields: fields.collect(),
        }
    }
}

impl From<Workflows> for Workflow {
    fn from(raw: Workflows) -> Self {
        let status = |reference: &String| {
            let known = raw
                .statuses
                .iter()
                .find(|status| status.status_reference == *reference)?;
            Some(StatusId::new(&known.id))
        };
        let mut moves = Vec::new();
        let transitions = raw.workflows.iter().flat_map(|flow| &flow.transitions);
        for transition in transitions {
            let Some(to) = transition.to_status_reference.as_ref().and_then(status) else {
                continue;
            };
            match transition.kind.as_str() {
                "GLOBAL" => moves.push((None, to)),
                "DIRECTED" => {
                    let from = transition.links.iter();
                    let from = from.filter_map(|link| status(link.from_status_reference.as_ref()?));
                    moves.extend(from.map(|from| (Some(from), to.clone())));
                }
                _ => {}
            }
        }
        Self { moves }
    }
}

/// Jira can say yes to a request, and put its refusal inside.
async fn refused_inside(response: Response) -> Result<(), ChangeError> {
    let results: Results = error::read(response).await?;
    match results.entries.iter().find(|entry| entry.status >= 400) {
        None => Ok(()),
        Some(entry) => {
            let reason = error::join_messages(entry.errors.iter());
            Err(JiraError::Refused(reason).into())
        }
    }
}

fn nothing_to_ask(reason: &Text) -> ChangeError {
    let hint = "If something has to be filled in first, do that in Jira";
    refused_with_hint(reason, hint)
}

fn refused_with_hint(reason: &Text, hint: &str) -> ChangeError {
    let reason = reason.as_str();
    let text = match reason.chars().last() {
        None => hint.to_owned(),
        Some('.' | '!' | '?') => format!("{reason} {hint}"),
        Some(_) => format!("{reason}. {hint}"),
    };
    JiraError::Refused(Text::clean(&text)).into()
}

fn askable(reason: Text, fields: Vec<Field>) -> ChangeError {
    let hard = fields
        .iter()
        .find(|field| field.kind == FieldKind::Unsupported);
    match hard {
        None => ChangeError::NeedsFields(reason, fields),
        Some(field) => {
            let hint = format!("Fill in {} in Jira first", field.name);
            refused_with_hint(&reason, &hint)
        }
    }
}

fn field(id: &str, raw: &RawField, on_move: bool) -> Field {
    Field {
        id: FieldId::new(id),
        name: Text::clean(&raw.name),
        kind: field_kind(raw),
        sent_with_move: on_move,
    }
}

fn field_kind(raw: &RawField) -> FieldKind {
    let choices = || {
        raw.allowed_values
            .iter()
            .map(|value| Choice {
                id: value.id.clone(),
                name: Text::clean(
                    value
                        .name
                        .as_ref()
                        .or(value.value.as_ref())
                        .map_or("", |n| n),
                ),
            })
            .collect()
    };
    let long = raw.schema.custom.ends_with(":textarea")
        || matches!(raw.schema.system.as_str(), "description" | "environment");
    match (raw.schema.kind.as_str(), raw.allowed_values.is_empty()) {
        ("string", _) if long => FieldKind::Paragraph,
        ("string", _) => FieldKind::Line,
        ("number", _) => FieldKind::Number,
        ("date", _) => FieldKind::Date,
        ("user", _) if raw.schema.system == "assignee" => FieldKind::Assignee,
        ("user", _) => FieldKind::Person,
        ("array", false) => FieldKind::SeveralOf(choices()),
        ("option" | "resolution" | "priority" | "version" | "component", false) => {
            FieldKind::OneOf(choices())
        }
        _ => FieldKind::Unsupported,
    }
}

fn is_empty(value: Option<&Json>) -> bool {
    match value {
        None | Some(Json::Null) => true,
        Some(Json::Array(list)) => list.is_empty(),
        Some(Json::String(text)) => text.trim().is_empty(),
        Some(Json::Bool(_) | Json::Number(_) | Json::Object(_)) => false,
    }
}

fn values(answers: &[&FieldAnswer]) -> Map<String, Json> {
    answers
        .iter()
        .map(|answer| (answer.field.id.as_str().to_owned(), value(answer)))
        .collect()
}

fn value(answer: &FieldAnswer) -> Json {
    let ids = |ids: &[String], name: &str| {
        let ids = ids.iter().map(|id| json!({ name: id }));
        ids.collect::<Vec<_>>()
    };
    match (&answer.value, &answer.field.kind) {
        (Value::Text(text), FieldKind::Paragraph) => json!({
            "type": "doc",
            "version": 1,
            "content": [{
                "type": "paragraph",
                "content": [{ "type": "text", "text": text }]
            }]
        }),
        (Value::Text(text), _) => json!(text),
        (Value::Number(number), _) => json!(number),
        (Value::Chosen(chosen), FieldKind::SeveralOf(_)) => json!(ids(chosen, "id")),
        (Value::Chosen(chosen), FieldKind::Person | FieldKind::Assignee) => {
            json!(ids(chosen, "accountId").first())
        }
        (Value::Chosen(chosen), _) => json!(ids(chosen, "id").first()),
    }
}
