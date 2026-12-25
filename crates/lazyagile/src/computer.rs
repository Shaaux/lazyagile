use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::PathBuf;
use std::sync::Arc;
use std::{env, fmt};

use jiff::civil::Date;
use keyring_core::{CredentialStore, Entry};
use rules::BoardId;
use serde::{Deserialize, Serialize};

use crate::account::{Account, Token};
use crate::jira::Address;

const KEYCHAIN_SERVICE: &str = "lazyagile";
const SETTINGS_FILE: &str = "settings.json";
const TOKEN_FILE: &str = "token.json";

pub struct Computer {
    folder: Option<PathBuf>,
    keychain: Option<Arc<CredentialStore>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remembered {
    pub account: Account,
    pub board: Option<BoardId>,
}

#[derive(Deserialize, Serialize)]
struct Settings {
    site: String,
    email: String,
    token_expires: Date,
    board: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct TokenFile {
    site: String,
    email: String,
    token: String,
}

impl TokenFile {
    fn belongs_to(&self, account: &Account) -> bool {
        self.site == account.address.as_str() && self.email == account.email
    }
}

impl Computer {
    pub fn new() -> Self {
        Self::with_folder_and_keychain(settings_folder(), keychain())
    }

    pub fn with_folder_and_keychain(
        folder: Option<PathBuf>,
        keychain: Option<Arc<CredentialStore>>,
    ) -> Self {
        Self { folder, keychain }
    }

    pub fn load_remembered(&self) -> Option<Remembered> {
        let text = fs::read(self.file(SETTINGS_FILE)?).ok()?;
        let settings: Settings = serde_json::from_slice(&text).ok()?;
        Some(Remembered {
            account: Account {
                address: Address::read(&settings.site).ok()?,
                email: settings.email,
                expires: settings.token_expires,
            },
            board: settings.board.map(BoardId::new),
        })
    }

    pub fn remember(&self, remembered: &Remembered) -> io::Result<()> {
        let account = &remembered.account;
        let settings = Settings {
            site: account.address.as_str().to_owned(),
            email: account.email.clone(),
            token_expires: account.expires,
            board: remembered.board.as_ref().map(|id| id.as_str().to_owned()),
        };
        let text = serde_json::to_vec_pretty(&settings)?;
        self.replace_file(SETTINGS_FILE, &text)
    }

    pub fn load_token(&self, account: &Account) -> Option<Token> {
        self.load_token_from_file(account).or_else(|| {
            let password = self.keychain_entry(account)?.get_password().ok()?;
            Some(Token::new(&password))
        })
    }

    pub fn has_token_in_file(&self, account: &Account) -> bool {
        self.load_token_from_file(account).is_some()
    }

    fn load_token_from_file(&self, account: &Account) -> Option<Token> {
        let text = fs::read(self.file(TOKEN_FILE)?).ok()?;
        let kept: TokenFile = serde_json::from_slice(&text).ok()?;
        kept.belongs_to(account).then(|| Token::new(&kept.token))
    }

    pub fn keep_token_in_keychain(&self, account: &Account, token: &Token) -> bool {
        let kept = self
            .keychain_entry(account)
            .is_some_and(|entry| entry.set_password(token.secret()).is_ok());
        kept && self.forget_token_in_file().is_ok()
    }

    pub fn keep_token_in_file(&self, account: &Account, token: &Token) -> io::Result<()> {
        let kept = TokenFile {
            site: account.address.as_str().to_owned(),
            email: account.email.clone(),
            token: token.secret().to_owned(),
        };
        self.replace_file(TOKEN_FILE, &serde_json::to_vec(&kept)?)
    }

    pub fn forget_token_in_file(&self) -> io::Result<()> {
        match self.file(TOKEN_FILE) {
            Some(file) if file.exists() => fs::remove_file(file),
            _ => Ok(()),
        }
    }

    fn keychain_entry(&self, account: &Account) -> Option<Entry> {
        let name = format!("{} {}", account.email, account.address.as_str());
        Entry::new_in_store(self.keychain.as_ref()?, KEYCHAIN_SERVICE, &name).ok()
    }

    /// Writes beside the old file first, so that a crash can't leave half.
    fn replace_file(&self, name: &str, text: &[u8]) -> io::Result<()> {
        let folder = self.folder.as_ref();
        let folder = folder.ok_or_else(|| io::Error::other("There is no home folder."))?;
        let file = folder.join(name);
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)?;
        let new = file.with_extension("new");
        if new.exists() {
            fs::remove_file(&new)?;
        }
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&new)?
            .write_all(text)?;
        fs::rename(&new, file)
    }

    fn file(&self, name: &str) -> Option<PathBuf> {
        Some(self.folder.as_ref()?.join(name))
    }
}

impl Default for Computer {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for Computer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Computer")
            .field("folder", &self.folder)
            .field("keychain", &self.keychain.is_some())
            .finish()
    }
}

fn settings_folder() -> Option<PathBuf> {
    let from = |name| {
        let folder = PathBuf::from(env::var_os(name)?);
        folder.is_absolute().then_some(folder)
    };
    let settings = from("XDG_CONFIG_HOME").or_else(|| Some(from("HOME")?.join(".config")))?;
    Some(settings.join("lazyagile"))
}

#[cfg(target_os = "linux")]
fn keychain() -> Option<Arc<CredentialStore>> {
    let store = zbus_secret_service_keyring_store::Store::new().ok()?;
    Some(store)
}

#[cfg(target_os = "macos")]
fn keychain() -> Option<Arc<CredentialStore>> {
    let store = apple_native_keyring_store::keychain::Store::new().ok()?;
    Some(store)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::test_folder::TestFolder;

    fn account() -> Account {
        Account {
            address: Address::read("acme.atlassian.net").unwrap(),
            email: "me@acme.test".into(),
            expires: "2027-01-31".parse().unwrap(),
        }
    }

    fn mode(path: PathBuf) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn remembers_who_i_am_and_the_board() {
        let folder = TestFolder::new();
        let computer = folder.computer(false);
        assert_eq!(computer.load_remembered(), None);
        let mut remembered = Remembered {
            account: account(),
            board: None,
        };

        computer.remember(&remembered).unwrap();
        assert_eq!(computer.load_remembered().as_ref(), Some(&remembered));
        remembered.board = Some(BoardId::new("7"));
        computer.remember(&remembered).unwrap();

        assert_eq!(computer.load_remembered(), Some(remembered));
        let file = fs::read_to_string(folder.0.join("settings.json")).unwrap();
        assert!(!file.contains("secret"));
    }

    #[test]
    fn settings_that_were_damaged_count_as_none() {
        let folder = TestFolder::new();
        fs::create_dir_all(&folder.0).unwrap();
        for text in [
            "{",
            r#"{"site": "http://acme.test", "email": "a@b", "token_expires": "2027-01-31"}"#,
        ] {
            fs::write(folder.0.join("settings.json"), text).unwrap();
            assert_eq!(folder.computer(false).load_remembered(), None);
        }
    }

    #[test]
    fn keeps_the_token_in_the_keychain() {
        let folder = TestFolder::new();
        let computer = folder.computer(true);
        computer
            .keep_token_in_file(&account(), &Token::new("old"))
            .unwrap();

        assert!(computer.keep_token_in_keychain(&account(), &Token::new("secret")));

        assert_eq!(computer.load_token(&account()), Some(Token::new("secret")));
        assert!(!folder.0.join("token.json").exists());
    }

    #[test]
    fn the_file_is_only_for_me() {
        let folder = TestFolder::new();
        let computer = folder.computer(false);
        assert!(!computer.keep_token_in_keychain(&account(), &Token::new("secret")));
        assert_eq!(computer.load_token(&account()), None);

        computer
            .keep_token_in_file(&account(), &Token::new("secret"))
            .unwrap();
        computer
            .keep_token_in_file(&account(), &Token::new("newer"))
            .unwrap();

        assert_eq!(computer.load_token(&account()), Some(Token::new("newer")));
        assert_eq!(mode(folder.0.join("token.json")), 0o600);
        assert_eq!(mode(folder.0.clone()), 0o700);
    }

    #[test]
    fn a_half_written_file_is_replaced() {
        let folder = TestFolder::new();
        fs::create_dir_all(&folder.0).unwrap();
        fs::write(folder.0.join("token.new"), "half").unwrap();

        let computer = folder.computer(false);
        computer
            .keep_token_in_file(&account(), &Token::new("whole"))
            .unwrap();

        assert_eq!(computer.load_token(&account()), Some(Token::new("whole")));
        assert!(!folder.0.join("token.new").exists());
    }

    #[test]
    fn says_when_a_file_cannot_be_written() {
        let folder = TestFolder::new();
        fs::write(&folder.0, "a file where the folder should be").unwrap();

        let result = folder
            .computer(false)
            .keep_token_in_file(&account(), &Token::new("a"));

        assert!(result.is_err());
        fs::remove_file(&folder.0).unwrap();
    }

    #[test]
    fn a_token_in_a_file_is_only_for_its_own_account() {
        let folder = TestFolder::new();
        let computer = folder.computer(false);
        computer
            .keep_token_in_file(&account(), &Token::new("secret"))
            .unwrap();
        let other_site = Account {
            address: Address::read("other.atlassian.net").unwrap(),
            ..account()
        };
        let other_email = Account {
            email: "you@acme.test".into(),
            ..account()
        };

        assert_eq!(computer.load_token(&other_site), None);
        assert_eq!(computer.load_token(&other_email), None);
        assert_eq!(computer.load_token(&account()), Some(Token::new("secret")));
        computer.forget_token_in_file().unwrap();
        assert_eq!(computer.load_token(&account()), None);
    }

    #[test]
    fn a_newer_token_in_a_file_wins_from_the_keychain() {
        let folder = TestFolder::new();
        let computer = folder.computer(true);
        assert!(computer.keep_token_in_keychain(&account(), &Token::new("old")));

        computer
            .keep_token_in_file(&account(), &Token::new("new"))
            .unwrap();

        assert_eq!(computer.load_token(&account()), Some(Token::new("new")));
    }

    #[test]
    fn saves_nothing_without_a_home_folder() {
        let computer = Computer::with_folder_and_keychain(None, None);

        let result = computer.keep_token_in_file(&account(), &Token::new("secret"));

        assert_eq!(result.unwrap_err().to_string(), "There is no home folder.");
        assert_eq!(computer.load_token(&account()), None);
        assert_eq!(computer.load_remembered(), None);
        assert!(computer.forget_token_in_file().is_ok());
    }

    #[test]
    fn printing_it_shows_no_secrets() {
        let folder = TestFolder::new();
        let shown = format!("{:?}", folder.computer(true));

        assert!(shown.ends_with("keychain: true }"), "{shown}");
    }
}
