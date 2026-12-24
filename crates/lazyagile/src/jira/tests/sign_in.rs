use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rules::ProjectId;

use super::*;
use crate::account::Token;
use crate::jira::{JiraError, SiteError};

async fn sign_in(site: Site, token: &str) -> Result<(Jira, rules::Person), JiraError> {
    Jira::sign_in(site, "me@acme.test".into(), Token::new(token)).await
}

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
                .header("Authorization", "Basic bWVAYWNtZS50ZXN0OnNlY3JldA==");
            then.status(200)
                .json_body(json!({ "accountId": "me", "displayName": "Sha\u{1b}aux" }));
        })
        .await;

    let (jira, me) = sign_in(site(&server), "secret").await.unwrap();

    myself.assert_async().await;
    assert_eq!((me.id.as_str(), me.name.as_str()), ("me", "Shaaux"));
    assert_eq!(jira.site(), &site(&server));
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

    let result = sign_in(site(&server), "old").await;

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
    assert_eq!(
        error_for(429, Some("18446744073709551615")).await,
        JiraError::SlowDown(seconds(3600))
    );
    assert_eq!(error_for(503, None).await, JiraError::Unexpected);
    assert_eq!(error_for(302, None).await, JiraError::Unexpected);
}

#[tokio::test]
async fn no_answer_is_no_connection() {
    let address = Address::unencrypted_for_test("http://127.0.0.1:1");

    let result = sign_in(address.clone().confirmed_by_user(), "secret").await;

    assert_eq!(result.unwrap_err(), JiraError::NoConnection);
    assert_eq!(
        address.check_is_jira_cloud().await,
        Err(SiteError::NoAnswer)
    );
}

#[tokio::test]
async fn an_answer_we_cannot_read() {
    let server = MockServer::start_async().await;
    on_get(&server, "/rest/api/3/myself", json!("hello")).await;

    let result = sign_in(site(&server), "secret").await;

    assert_eq!(result.unwrap_err(), JiraError::Unexpected);
}

#[tokio::test]
async fn checks_a_site_without_signing_in() {
    let server = MockServer::start_async().await;
    let address = Address::unencrypted_for_test(&server.base_url());
    let cloud = server
        .mock_async(|when, then| {
            when.path("/rest/api/3/serverInfo")
                .header_missing("Authorization");
            then.status(200)
                .json_body(json!({ "deploymentType": "Cloud" }));
        })
        .await;

    assert_eq!(address.check_is_jira_cloud().await, Ok(()));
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
            then.status(302)
                .header("Location", elsewhere.url(path))
                .json_body(json!({ "deploymentType": "Cloud" }));
        })
        .await;

    for server in [&own, &shop, &redirect] {
        let address = Address::unencrypted_for_test(&server.base_url());
        assert_eq!(
            address.check_is_jira_cloud().await,
            Err(SiteError::NotJiraCloud)
        );
    }
    assert_eq!(other.calls_async().await, 0);
}

#[tokio::test]
async fn a_site_that_has_trouble_may_still_be_jira_cloud() {
    for status in [429, 500, 503] {
        let server = MockServer::start_async().await;
        server
            .mock_async(|when, then| {
                when.any_request();
                then.status(status);
            })
            .await;

        let address = Address::unencrypted_for_test(&server.base_url());

        assert_eq!(
            address.check_is_jira_cloud().await,
            Err(SiteError::NoAnswer),
            "{status}"
        );
    }
}

#[tokio::test]
async fn gives_up_on_an_answer_that_takes_too_long() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.any_request();
            then.status(200)
                .json_body(json!({ "permissions": {} }))
                .delay(Duration::from_secs(2));
        })
        .await;
    let impatient = Jira {
        client: client(Duration::from_millis(50)).unwrap(),
        ..jira(&server)
    };

    let error = impatient.rights(&ProjectId::new("1")).await.unwrap_err();

    assert_eq!(error, JiraError::NoConnection);
}

#[tokio::test]
async fn a_connection_that_drops_halfway_says_nothing_about_the_site() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address =
        Address::unencrypted_for_test(&format!("http://{}", listener.local_addr().unwrap()));
    let (report_sent, sent) = mpsc::channel();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0; 1024];
        assert!(stream.read(&mut request).unwrap() > 0);
        let half = "HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n{\"deploymentType\":";
        stream.write_all(half.as_bytes()).unwrap();
        report_sent.send(()).unwrap();
    });

    assert_eq!(
        address.check_is_jira_cloud().await,
        Err(SiteError::NoAnswer)
    );
    sent.recv_timeout(Duration::from_secs(1)).unwrap();
}
