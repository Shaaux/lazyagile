//! The connection to Jira Cloud. Only this folder knows what Jira's answers
//! look like. Everything else gets our own types.

mod boards;
mod error;
mod items;
mod moves;
mod site;
#[cfg(test)]
mod tests;

use std::time::Duration;

use reqwest::{Client, Method, RequestBuilder, Url, redirect};
use rules::{Person, PersonId, Text};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::account::{Account, Token};

pub use boards::BoardName;
pub use error::{ChangeError, JiraError};
pub use moves::{Move, MoveId, Moves};
pub use site::{SiteError, check_site, is_atlassian, site_address};

/// No request may take longer than this.
const LIMIT: Duration = Duration::from_secs(10);

/// Signed in to one site as one person.
#[derive(Clone, Debug)]
pub struct Jira {
    client: Client,
    site: Url,
    email: String,
    token: Token,
}

impl Jira {
    /// Signs in, and says who I am there.
    pub async fn sign_in(account: &Account, token: Token) -> Result<(Self, Person), JiraError> {
        let jira = Self {
            client: client()?,
            site: account.site.clone(),
            email: account.email.clone(),
            token,
        };
        let me = jira.who_am_i().await?;
        Ok((jira, me))
    }

    async fn who_am_i(&self) -> Result<Person, JiraError> {
        let request = self.request(Method::GET, "/rest/api/3/myself");
        let response = error::send(request).await?;
        Ok(error::read::<RawPerson>(response).await?.into())
    }

    /// Asks for something. `path` starts with `/rest/`.
    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, JiraError> {
        let request = self.request(Method::GET, path).query(query);
        error::read(self.send(request).await?).await
    }

    /// Asks for something that needs a longer question.
    async fn ask<T: DeserializeOwned>(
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
        let mut url = self.site.clone();
        url.set_path(path);
        self.client
            .request(method, url)
            .basic_auth(&self.email, Some(self.token.secret()))
    }
}

/// A client that sends nothing without encryption, and nothing to a site
/// that Jira points to.
fn client() -> Result<Client, JiraError> {
    Client::builder()
        .timeout(LIMIT)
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
