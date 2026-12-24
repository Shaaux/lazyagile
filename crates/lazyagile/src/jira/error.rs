//! What can go wrong with a request, and how Jira says so.

use std::collections::BTreeMap;
use std::time::Duration;

use reqwest::header::RETRY_AFTER;
use reqwest::{RequestBuilder, Response, StatusCode};
use rules::Text;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::change::Field;

/// How long to wait if Jira doesn't say it.
const PAUSE: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JiraError {
    NoConnection,
    SignedOut,
    /// With Jira's reason.
    NotAllowed(Text),
    /// With Jira's reason.
    Refused(Text),
    NotFound,
    /// Jira asks us to wait this long.
    SlowDown(Duration),
    /// An answer that we can't read.
    Unexpected,
}

/// Why a change wasn't saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeError {
    /// Jira wants to know these first. With its message, if it refused.
    NeedsFields(Text, Vec<Field>),
    Jira(JiraError),
}

impl From<JiraError> for ChangeError {
    fn from(error: JiraError) -> Self {
        Self::Jira(error)
    }
}

/// What Jira says when it refuses something.
#[derive(Debug, Default, Deserialize)]
pub(super) struct Refusal {
    #[serde(default, rename = "errorMessages")]
    messages: Vec<String>,
    /// By the id of a field.
    #[serde(default)]
    pub errors: BTreeMap<String, String>,
    /// Some of Jira's newer addresses only send this.
    detail: Option<String>,
}

impl Refusal {
    pub fn text(&self) -> Text {
        let all: Vec<_> = self
            .messages
            .iter()
            .chain(self.errors.values())
            .chain(&self.detail)
            .map(|message| message.trim())
            .collect();
        if all.is_empty() {
            Text::clean("Jira gave no reason")
        } else {
            Text::clean(&all.join(" "))
        }
    }
}

pub(super) async fn send(request: RequestBuilder) -> Result<Response, JiraError> {
    let response = send_raw(request).await?;
    if response.status().is_success() {
        Ok(response)
    } else {
        Err(refusal(response).await.0)
    }
}

/// Sends a request, and also gives an answer that says no.
pub(super) async fn send_raw(request: RequestBuilder) -> Result<Response, JiraError> {
    request.send().await.map_err(|_| JiraError::NoConnection)
}

/// Why Jira said no, with the fields it named.
pub(super) async fn refusal(response: Response) -> (JiraError, Refusal) {
    let status = response.status();
    let wait = wait(&response);
    let refusal: Refusal = response.json().await.unwrap_or_default();
    let error = match status {
        StatusCode::UNAUTHORIZED => JiraError::SignedOut,
        StatusCode::FORBIDDEN => JiraError::NotAllowed(refusal.text()),
        StatusCode::NOT_FOUND => JiraError::NotFound,
        StatusCode::TOO_MANY_REQUESTS => JiraError::SlowDown(wait.unwrap_or(PAUSE)),
        StatusCode::SERVICE_UNAVAILABLE if wait.is_some() => {
            JiraError::SlowDown(wait.unwrap_or(PAUSE))
        }
        status if status.is_client_error() => JiraError::Refused(refusal.text()),
        _ => JiraError::Unexpected,
    };
    (error, refusal)
}

fn wait(response: &Response) -> Option<Duration> {
    let seconds = response.headers().get(RETRY_AFTER)?.to_str().ok()?;
    seconds.trim().parse().ok().map(Duration::from_secs)
}

/// Reads an answer. If it stops halfway, the connection was lost.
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
    }
}
