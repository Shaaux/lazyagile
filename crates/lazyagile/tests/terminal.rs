#![allow(clippy::unwrap_used, reason = "a test may stop with a panic")]

use std::path::PathBuf;
use std::{env, fs, process};

use termlens::{Key, Terminal};

struct Settings(PathBuf);

impl Settings {
    fn new(name: &str) -> Self {
        let name = format!("lazyagile-terminal-{}-{name}", process::id());
        let folder = env::temp_dir().join(name);
        fs::create_dir_all(folder.join("lazyagile")).unwrap();
        Self(folder)
    }

    fn remember_account_at(&self, site: &str) {
        let known = format!(
            r#"{{ "site": "https://{site}", "email": "me@acme.test",
                  "token_expires": "2099-01-01", "board": "7" }}"#
        );
        let folder = self.0.join("lazyagile");
        fs::write(folder.join("settings.json"), known).unwrap();
        let token = format!(
            r#"{{ "site": "https://{site}/", "email": "me@acme.test", "token": "secret" }}"#
        );
        fs::write(folder.join("token.json"), token).unwrap();
    }

    fn start(&self, arguments: &[&str]) -> Terminal {
        Terminal::builder()
            .size(80, 24)
            .env("XDG_CONFIG_HOME", &self.0)
            // No test may reach the keychain of whoever runs it, or the internet.
            .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nowhere")
            .env("HTTPS_PROXY", "http://127.0.0.1:1")
            .args(arguments)
            .spawn(env!("CARGO_BIN_EXE_lazyagile"))
            .unwrap()
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn starts_with_signing_in_and_leaves_the_terminal_as_it_was() {
    let settings = Settings::new("sign-in");
    let mut terminal = settings.start(&[]);
    terminal
        .wait_until(|screen| screen.contains("Sign in to Jira"))
        .unwrap();
    assert!(terminal.screen().alternate_screen());

    terminal.paste("acme\n").unwrap();
    terminal
        .wait_until(|screen| screen.contains("Address      acme"))
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until(|screen| screen.contains("This isn't an address"))
        .unwrap();
    terminal.resize(50, 10).unwrap();
    terminal
        .wait_until(|screen| screen.contains("Now 50 by 10."))
        .unwrap();
    terminal.resize(100, 30).unwrap();
    terminal
        .wait_until(|screen| screen.contains("Address      acme"))
        .unwrap();
    terminal.send(Key::Ctrl('c')).unwrap();

    assert!(terminal.wait_exit().unwrap().success());
    let screen = terminal.screen();
    assert!(!screen.alternate_screen() && !screen.bracketed_paste());
    assert!(screen.cursor_visible());
}

#[test]
fn keeps_trying_without_a_connection() {
    let settings = Settings::new("offline");
    settings.remember_account_at("acme.atlassian.net");

    for arguments in [&[][..], &["teamselect"]] {
        let mut terminal = settings.start(arguments);
        terminal
            .wait_until(|screen| screen.contains("no connection, trying again"))
            .unwrap();
        assert!(!terminal.screen().contains("secret"));
        terminal.send(Key::Ctrl('c')).unwrap();
        assert!(terminal.wait_exit().unwrap().success());
    }
}

#[test]
fn asks_again_before_a_remembered_token_goes_to_another_site() {
    let settings = Settings::new("another-site");
    settings.remember_account_at("jira.acme.test");

    let mut terminal = settings.start(&[]);

    terminal
        .wait_until(|screen| screen.contains("isn't an address of Atlassian"))
        .unwrap();
    assert!(!terminal.screen().contains("secret"));
    terminal.send(Key::Ctrl('c')).unwrap();
    assert!(terminal.wait_exit().unwrap().success());
}
