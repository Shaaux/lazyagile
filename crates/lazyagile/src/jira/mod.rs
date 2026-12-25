//! The connection to Jira Cloud. Only this folder knows what Jira's answers
//! look like. Everything else gets our own types.

mod boards;
mod details;
mod document;
mod error;
mod items;
mod moves;
mod site;
#[cfg(test)]
mod tests;

use std::time::Duration;

use reqwest::{Client, Method, RequestBuilder, redirect};
use rules::{Person, PersonId, Text};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::account::Token;

pub use boards::BoardName;
pub use details::{Comment, Details, FieldValue, Link};
pub use error::{ChangeError, JiraError};
pub use moves::{Move, MoveId, Moves};
pub use site::{Address, Site, SiteError};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Debug)]
pub struct Jira {
    client: Client,
    site: Site,
    email: String,
    token: Token,
}

impl Jira {
    pub async fn sign_in(
        site: Site,
        email: String,
        token: Token,
    ) -> Result<(Self, Person), JiraError> {
        let jira = Self {
            client: client(REQUEST_TIMEOUT)?,
            site,
            email,
            token,
        };
        let me = jira.who_am_i().await?;
        Ok((jira, me))
    }

    #[cfg(test)]
    pub fn signed_in_for_test(site: Site) -> Self {
        Self {
            client: client(REQUEST_TIMEOUT).unwrap(),
            site,
            email: "me@acme.test".into(),
            token: Token::new("secret"),
        }
    }

    async fn who_am_i(&self) -> Result<Person, JiraError> {
        let request = self.request(Method::GET, "/rest/api/3/myself");
        let response = error::send(request).await?;
        Ok(error::read::<RawPerson>(response).await?.into())
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, JiraError> {
        let request = self.request(Method::GET, path).query(query);
        error::read(self.send(request).await?).await
    }

    async fn post_query<T: DeserializeOwned>(
        &self,
        path: &str,
        question: &serde_json::Value,
    ) -> Result<T, JiraError> {
        let request = self.request(Method::POST, path).json(question);
        error::read(self.send(request).await?).await
    }

    async fn send(&self, request: RequestBuilder) -> Result<reqwest::Response, JiraError> {
        match error::send(request).await {
            Err(JiraError::SignedOut) => Err(self.signed_out_or_not_allowed().await),
            other => other,
        }
    }

    /// Jira sends the same error for a bad token as for some rights I don't
    /// have. If it still knows who I am, it was a right.
    async fn signed_out_or_not_allowed(&self) -> JiraError {
        match self.who_am_i().await {
            Ok(_) => JiraError::NotAllowed(Text::clean("You don't have the right to do this")),
            Err(error) => error,
        }
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.client
            .request(method, self.site.join(path))
            .basic_auth(&self.email, Some(self.token.secret()))
    }
}

fn client(limit: Duration) -> Result<Client, JiraError> {
    Client::builder()
        .timeout(limit)
        .redirect(redirect::Policy::none())
        // Only our own tests talk to a pretend Jira without encryption.
        .https_only(!cfg!(test))
        .user_agent(concat!("lazyagile/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| JiraError::Unexpected)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPerson {
    account_id: String,
    #[serde(default)]
    display_name: String,
}

impl From<RawPerson> for Person {
    fn from(raw: RawPerson) -> Self {
        Self {
            id: PersonId::new(raw.account_id),
            name: Text::clean(&raw.display_name),
        }
    }
}
