//! Who I am in Jira.

use std::fmt;

use jiff::civil::Date;

use crate::jira::Site;

/// An API token. It can't be printed or logged by accident.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// People paste a token, often with a space or line end around it.
    pub fn new(typed: &str) -> Self {
        Self(typed.trim().to_owned())
    }

    /// Only for signing in and for the keychain.
    pub fn secret(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Token(hidden)")
    }
}

/// Where and as whom I sign in. The token is kept apart from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub site: Site,
    pub email: String,
    /// Jira doesn't say when a token expires, so I typed this.
    pub expires: Date,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_is_never_printed() {
        let token = Token::new(" secret\n");

        assert_eq!(token.secret(), "secret");
        assert_eq!(format!("{token:?}"), "Token(hidden)");
        assert_eq!(
            format!("{:#?}", Some(token)),
            "Some(\n    Token(hidden),\n)"
        );
    }
}
