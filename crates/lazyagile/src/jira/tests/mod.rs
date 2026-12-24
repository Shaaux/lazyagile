//! Tests against a small web server that answers like Jira.

mod boards;
mod items;
mod moves;
mod sign_in;

use httpmock::Method::{GET, POST, PUT};
use httpmock::{Mock, MockServer};
use serde_json::{Value, json};

use super::{Address, Jira, LIMIT, Site, client};
use crate::account::Token;

fn site(server: &MockServer) -> Site {
    Address::of_test(&server.base_url()).trusted_by_user()
}

/// Signed in, without asking.
fn jira(server: &MockServer) -> Jira {
    Jira {
        client: client(LIMIT).unwrap(),
        site: site(server),
        email: "me@acme.test".into(),
        token: Token::new("secret"),
    }
}

async fn on_get<'a>(server: &'a MockServer, path: &str, answer: Value) -> Mock<'a> {
    server
        .mock_async(|when, then| {
            when.method(GET).path(path);
            then.status(200).json_body(answer);
        })
        .await
}

/// Expects exactly this body.
async fn on_post<'a>(server: &'a MockServer, path: &str, body: Value, answer: Value) -> Mock<'a> {
    server
        .mock_async(|when, then| {
            when.method(POST).path(path).json_body(body);
            then.status(200).json_body(answer);
        })
        .await
}

async fn on_put<'a>(server: &'a MockServer, path: &str, body: Value) -> Mock<'a> {
    server
        .mock_async(|when, then| {
            when.method(PUT).path(path).json_body(body);
            then.status(204);
        })
        .await
}

async fn i_am_me(server: &MockServer) -> Mock<'_> {
    let me = json!({ "accountId": "me", "displayName": "Shaaux" });
    on_get(server, "/rest/api/3/myself", me).await
}
