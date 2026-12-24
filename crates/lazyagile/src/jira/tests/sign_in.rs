use std::time::Duration;

use rules::ProjectId;

use super::*;
use crate::account::Account;
use crate::jira::{JiraError, SiteError, check_site};

fn account(server: &MockServer) -> Account {
    Account {
        site: Url::parse(&server.base_url()).unwrap(),
        email: "me@acme.test".into(),
        expires: "2027-01-01".parse().unwrap(),
    }
}

/// What comes back when Jira answers a request with this.
async fn error_for(status: u16, wait: Option<&str>) -> JiraError {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.path("/rest/api/3/mypermissions");
            let then = then
                .status(status)
                .json_body(json!({ "errorMessages": ["Because"] }));
            if let Some(wait) = wait {
                then.header("Retry-After", wait);
            }
        })
        .await;
    let rights = jira(&server).rights(&ProjectId::new("1")).await;
    rights.unwrap_err()
}

#[tokio::test]
async fn signs_in_with_the_email_and_the_token() {
    let server = MockServer::start_async().await;
    let myself = server
        .mock_async(|when, then| {
            when.path("/rest/api/3/myself")
                // me@acme.test:secret
                .header("Authorization", "Basic bWVAYWNtZS50ZXN0OnNlY3JldA==");
            then.status(200)
                .json_body(json!({ "accountId": "me", "displayName": "Sha\u{1b}aux" }));
        })
        .await;

    let (jira, me) = Jira::sign_in(&account(&server), Token::new("secret"))
        .await
        .unwrap();

    myself.assert_async().await;
    assert_eq!((me.id.as_str(), me.name.as_str()), ("me", "Shaaux"));
    assert_eq!(jira.site().as_str(), format!("{}/", server.base_url()));
}

#[tokio::test]
async fn says_that_the_token_is_wrong() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.path("/rest/api/3/myself");
            then.status(401)
                .body("Client must be authenticated to access this resource.");
        })
        .await;

    let result = Jira::sign_in(&account(&server), Token::new("old")).await;

    assert_eq!(result.unwrap_err(), JiraError::SignedOut);
}

#[tokio::test]
async fn a_missing_right_does_not_sign_me_out() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.path("/rest/api/3/mypermissions");
            then.status(401);
        })
        .await;
    let project = ProjectId::new("1");

    let known = i_am_me(&server).await;
    let error = jira(&server).rights(&project).await.unwrap_err();
    assert!(matches!(error, JiraError::NotAllowed(_)), "{error:?}");

    known.delete_async().await;
    server
        .mock_async(|when, then| {
            when.path("/rest/api/3/myself");
            then.status(401);
        })
        .await;
    let error = jira(&server).rights(&project).await.unwrap_err();
    assert_eq!(error, JiraError::SignedOut);
}

#[tokio::test]
async fn tells_errors_apart() {
    let because = || rules::Text::clean("Because");
    let seconds = Duration::from_secs;

    assert_eq!(error_for(400, None).await, JiraError::Refused(because()));
    assert_eq!(error_for(403, None).await, JiraError::NotAllowed(because()));
    assert_eq!(error_for(404, None).await, JiraError::NotFound);
    assert_eq!(
        error_for(429, Some("20")).await,
        JiraError::SlowDown(seconds(20))
    );
    assert_eq!(error_for(429, None).await, JiraError::SlowDown(seconds(10)));
    assert_eq!(
        error_for(503, Some("7")).await,
        JiraError::SlowDown(seconds(7))
    );
    assert_eq!(error_for(503, None).await, JiraError::Unexpected);
    assert_eq!(error_for(302, None).await, JiraError::Unexpected);
}

#[tokio::test]
async fn no_answer_is_no_connection() {
    let site = Url::parse("http://127.0.0.1:1").unwrap();
    let account = Account {
        site: site.clone(),
        email: String::new(),
        expires: "2027-01-01".parse().unwrap(),
    };

    let result = Jira::sign_in(&account, Token::new("secret")).await;

    assert_eq!(result.unwrap_err(), JiraError::NoConnection);
    assert_eq!(check_site(&site).await, Err(SiteError::NoAnswer));
}

#[tokio::test]
async fn an_answer_we_cannot_read() {
    let server = MockServer::start_async().await;
    on_get(&server, "/rest/api/3/myself", json!("hello")).await;

    let result = Jira::sign_in(&account(&server), Token::new("secret")).await;

    assert_eq!(result.unwrap_err(), JiraError::Unexpected);
}

#[tokio::test]
async fn checks_a_site_without_signing_in() {
    let server = MockServer::start_async().await;
    let site = Url::parse(&server.base_url()).unwrap();
    let cloud = server
        .mock_async(|when, then| {
            when.path("/rest/api/3/serverInfo")
                .header_missing("Authorization");
            then.status(200)
                .json_body(json!({ "deploymentType": "Cloud" }));
        })
        .await;

    assert_eq!(check_site(&site).await, Ok(()));
    cloud.assert_async().await;
}

#[tokio::test]
async fn refuses_a_site_that_is_not_jira_cloud() {
    let path = "/rest/api/3/serverInfo";
    let own = MockServer::start_async().await;
    on_get(&own, path, json!({ "deploymentType": "Server" })).await;
    let shop = MockServer::start_async().await;
    let elsewhere = MockServer::start_async().await;
    let other = elsewhere
        .mock_async(|when, then| {
            when.any_request();
            then.status(200)
                .json_body(json!({ "deploymentType": "Cloud" }));
        })
        .await;
    let redirect = MockServer::start_async().await;
    redirect
        .mock_async(|when, then| {
            when.path(path);
            then.status(302).header("Location", elsewhere.url(path));
        })
        .await;

    for server in [&own, &shop, &redirect] {
        let site = Url::parse(&server.base_url()).unwrap();
        assert_eq!(check_site(&site).await, Err(SiteError::NotJiraCloud));
    }
    assert_eq!(other.calls_async().await, 0);
}
