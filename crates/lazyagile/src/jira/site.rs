//! Finds out whether an address is a Jira site, before any token is sent.

use reqwest::Url;
use serde::Deserialize;

use super::error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteError {
    NotAnAddress,
    NoAnswer,
    /// Something else answers there, or it sends us to another site.
    NotJiraCloud,
}

/// Makes the address of a site from what someone typed, such as
/// `acme.atlassian.net` or a link to a page there.
pub fn site_address(typed: &str) -> Result<Url, SiteError> {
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
    url.join("/").map_err(|_| SiteError::NotAnAddress)
}

/// Whether the site belongs to Atlassian. Any other site can claim to be
/// Jira, so we ask before we send it a token.
pub fn is_atlassian(site: &Url) -> bool {
    site.host_str()
        .is_some_and(|host| host.ends_with(".atlassian.net"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerInfo {
    deployment_type: String,
}

/// Asks the site what it is. This sends no email and no token.
pub async fn check_site(site: &Url) -> Result<(), SiteError> {
    let client = super::client(site).map_err(|_| SiteError::NoAnswer)?;
    let mut address = site.clone();
    address.set_path("/rest/api/3/serverInfo");
    let response = error::send_raw(client.get(address))
        .await
        .map_err(|_| SiteError::NoAnswer)?;
    if !response.status().is_success() {
        return Err(SiteError::NotJiraCloud);
    }
    match error::read::<ServerInfo>(response).await {
        Ok(info) if info.deployment_type == "Cloud" => Ok(()),
        _ => Err(SiteError::NotJiraCloud),
    }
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
            let site = site_address(typed).map(|url| url.to_string());
            assert_eq!(site.as_deref(), Ok("https://acme.atlassian.net/"));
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
            assert_eq!(site_address(typed), Err(SiteError::NotAnAddress), "{typed}");
        }
    }

    #[test]
    fn knows_which_sites_are_from_atlassian() {
        let ours = |typed| is_atlassian(&site_address(typed).unwrap());

        assert!(ours("acme.atlassian.net"));
        assert!(!ours("jira.acme.com"));
        assert!(!ours("atlassian.net.acme.com"));
        assert!(!ours("acme-atlassian.net"));
    }
}
