//! The address of a Jira site. Which type it has says what may be sent there:
//! an `Address` can be asked what it is, and only a `Site` gets a token.

use reqwest::{StatusCode, Url};
use serde::Deserialize;

use super::{JiraError, error};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteError {
    NotAnAddress,
    NoAnswer,
    /// Something else answers there, or it sends us to another site.
    NotJiraCloud,
}

/// An encrypted address. It can still belong to anyone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address(Url);

impl Address {
    /// Reads what someone typed, such as `acme.atlassian.net` or a link to a
    /// page there.
    pub fn read(typed: &str) -> Result<Self, SiteError> {
        let typed = typed.trim();
        let full = if typed.contains("://") {
            typed.to_owned()
        } else {
            format!("https://{typed}")
        };
        let url = Url::parse(&full).map_err(|_| SiteError::NotAnAddress)?;
        let host = url.host_str().unwrap_or_default();
        let has_name = host.split('.').filter(|part| !part.is_empty()).count() > 1;
        let has_sign_in = !url.username().is_empty() || url.password().is_some();
        if url.scheme() != "https" || !has_name || has_sign_in {
            return Err(SiteError::NotAnAddress);
        }
        let start = url.join("/").map_err(|_| SiteError::NotAnAddress)?;
        Ok(Self(start))
    }

    /// The site, if it belongs to Atlassian.
    pub fn atlassian(&self) -> Option<Site> {
        self.host()
            .ends_with(".atlassian.net")
            .then(|| Site(self.clone()))
    }

    /// The site, whoever it belongs to. Any site can claim to be Jira, so this
    /// is only for one that the user said yes to.
    pub fn trusted_by_user(self) -> Site {
        Site(self)
    }

    pub fn host(&self) -> &str {
        self.0.host_str().unwrap_or_default()
    }

    /// Asks what is there. This sends no email and no token.
    pub async fn check(&self) -> Result<(), SiteError> {
        let client = super::client(super::LIMIT).map_err(|_| SiteError::NoAnswer)?;
        let request = client.get(self.join("/rest/api/3/serverInfo"));
        let response = error::send_raw(request)
            .await
            .map_err(|_| SiteError::NoAnswer)?;
        let status = response.status();
        if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
            return Err(SiteError::NoAnswer);
        }
        if !status.is_success() {
            return Err(SiteError::NotJiraCloud);
        }
        match error::read::<ServerInfo>(response).await {
            Ok(info) if info.deployment_type == "Cloud" => Ok(()),
            Err(JiraError::NoConnection) => Err(SiteError::NoAnswer),
            _ => Err(SiteError::NotJiraCloud),
        }
    }

    fn join(&self, path: &str) -> Url {
        let mut url = self.0.clone();
        url.set_path(path);
        url
    }

    /// A small web server in a test, without encryption.
    #[cfg(test)]
    pub fn of_test(url: &str) -> Self {
        Self(Url::parse(url).unwrap())
    }
}

/// A site that may get my email and token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site(Address);

impl Site {
    pub fn address(&self) -> &Address {
        &self.0
    }

    pub(super) fn join(&self, path: &str) -> Url {
        self.0.join(path)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerInfo {
    deployment_type: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_address_is_enough() {
        for typed in [
            "acme.atlassian.net",
            " https://acme.atlassian.net/ ",
            "https://acme.atlassian.net/jira/boards/7?a=b#c",
        ] {
            let address = Address::read(typed).unwrap();
            assert_eq!(address.0.as_str(), "https://acme.atlassian.net/");
            assert_eq!(address.host(), "acme.atlassian.net");
        }
    }

    #[test]
    fn refuses_what_is_not_an_address() {
        for typed in [
            "",
            "acme",
            "acme.",
            "acme atlassian net",
            "http://acme.atlassian.net",
            "ftp://acme.atlassian.net",
            "me@acme.atlassian.net",
            "https://:secret@acme.atlassian.net",
        ] {
            assert_eq!(
                Address::read(typed),
                Err(SiteError::NotAnAddress),
                "{typed}"
            );
        }
    }

    #[test]
    fn only_a_site_of_atlassian_needs_no_yes() {
        let is_atlassian = |typed| Address::read(typed).unwrap().atlassian().is_some();

        assert!(is_atlassian("acme.atlassian.net"));
        assert!(!is_atlassian("jira.acme.com"));
        assert!(!is_atlassian("atlassian.net.acme.com"));
        assert!(!is_atlassian("acme-atlassian.net"));
        let other = Address::read("jira.acme.com").unwrap();
        assert_eq!(other.clone().trusted_by_user().address(), &other);
    }
}
