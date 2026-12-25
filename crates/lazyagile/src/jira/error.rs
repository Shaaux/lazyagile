use std::collections::BTreeMap;
use std::time::Duration;

use reqwest::header::RETRY_AFTER;
use reqwest::{RequestBuilder, Response, StatusCode};
use rules::Text;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::change::Field;

const DEFAULT_PAUSE: Duration = Duration::from_secs(10);
const MAX_PAUSE: Duration = Duration::from_hours(1);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JiraError {
    NoConnection,
    SignedOut,
    NotAllowed(Text),
    Refused(Text),
    NotFound,
    SlowDown(Duration),
    Unexpected,
}

impl JiraError {
    pub fn explain(&self) -> String {
        match self {
            Self::NoConnection => "No connection to Jira.".into(),
            Self::SignedOut => "Jira doesn't know who you are.".into(),
            Self::NotAllowed(reason) | Self::Refused(reason) => reason.as_str().into(),
            Self::NotFound => "Jira can't find this.".into(),
            Self::SlowDown(time) => format!("Jira asked us to wait {} s.", time.as_secs()),
            Self::Unexpected => "Lazyagile can't read Jira's answer.".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeError {
    NeedsFields(Text, Vec<Field>),
    Jira(JiraError),
}

impl From<JiraError> for ChangeError {
    fn from(error: JiraError) -> Self {
        Self::Jira(error)
    }
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct Refusal {
    #[serde(default, rename = "errorMessages")]
    messages: Vec<String>,
    #[serde(default)]
    pub errors: BTreeMap<String, String>,
    /// Some of Jira's newer addresses only send this.
    detail: Option<String>,
}

impl Refusal {
    pub fn text(&self) -> Text {
        let messages = self.messages.iter().chain(self.errors.values());
        join_messages(messages.chain(&self.detail))
    }
}

pub(super) fn join_messages<'a>(messages: impl Iterator<Item = &'a String>) -> Text {
    let messages: Vec<_> = messages.map(|message| message.trim()).collect();
    let text = Text::clean(messages.join(" ").trim());
    if text.as_str().is_empty() {
        Text::clean("Jira gave no reason")
    } else {
        text
    }
}

pub(super) async fn send(request: RequestBuilder) -> Result<Response, JiraError> {
    let response = send_accepting_any_status(request).await?;
    if response.status().is_success() {
        Ok(response)
    } else {
        Err(read_refusal(response).await.0)
    }
}

pub(super) async fn send_accepting_any_status(
    request: RequestBuilder,
) -> Result<Response, JiraError> {
    request.send().await.map_err(|_| JiraError::NoConnection)
}

pub(super) async fn read_refusal(response: Response) -> (JiraError, Refusal) {
    let status = response.status();
    let wait = retry_after(&response);
    let refusal: Refusal = response.json().await.unwrap_or_default();
    let error = match status {
        StatusCode::UNAUTHORIZED => JiraError::SignedOut,
        StatusCode::FORBIDDEN => JiraError::NotAllowed(refusal.text()),
        StatusCode::NOT_FOUND => JiraError::NotFound,
        StatusCode::TOO_MANY_REQUESTS => JiraError::SlowDown(wait.unwrap_or(DEFAULT_PAUSE)),
        StatusCode::SERVICE_UNAVAILABLE if wait.is_some() => {
            JiraError::SlowDown(wait.unwrap_or(DEFAULT_PAUSE))
        }
        status if status.is_client_error() => JiraError::Refused(refusal.text()),
        _ => JiraError::Unexpected,
    };
    (error, refusal)
}

fn retry_after(response: &Response) -> Option<Duration> {
    let seconds = response.headers().get(RETRY_AFTER)?.to_str().ok()?;
    let wait = Duration::from_secs(seconds.trim().parse().ok()?);
    Some(wait.min(MAX_PAUSE))
}

pub(super) async fn read<T: DeserializeOwned>(response: Response) -> Result<T, JiraError> {
    let body = response
        .bytes()
        .await
        .map_err(|_| JiraError::NoConnection)?;
    serde_json::from_slice(&body).map_err(|_| JiraError::Unexpected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_holds_every_message_without_control_characters() {
        let refusal: Refusal = serde_json::from_str(
            r#"{"errorMessages": ["No \u001b[31mway. "], "errors": {"duedate": "Fill it in"}}"#,
        )
        .unwrap();

        assert_eq!(refusal.text().as_str(), "No [31mway. Fill it in");
        let refusal: Refusal =
            serde_json::from_str(r#"{"title": "Bad Request", "detail": "No such id"}"#).unwrap();
        assert_eq!(refusal.text().as_str(), "No such id");
        assert_eq!(Refusal::default().text().as_str(), "Jira gave no reason");
        let refusal: Refusal =
            serde_json::from_str(r#"{"errorMessages": [" ", "\u001b"]}"#).unwrap();
        assert_eq!(refusal.text().as_str(), "Jira gave no reason");
    }
}
