#![allow(clippy::expect_used, reason = "a test may stop with a panic")]

use std::process::{Command, Stdio};

fn lazyagile(args: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_lazyagile"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("the program starts");
    (
        output.status.success(),
        String::from_utf8(output.stdout).expect("the output is text"),
        String::from_utf8(output.stderr).expect("the errors are text"),
    )
}

#[test]
fn version_is_the_version_of_the_release() {
    let (success, output, _) = lazyagile(&["--version"]);

    assert!(success);
    assert_eq!(
        output,
        concat!("lazyagile ", env!("CARGO_PKG_VERSION"), "\n")
    );
}

#[test]
fn help_explains_every_command() {
    let (success, output, _) = lazyagile(&["--help"]);

    assert!(success);
    let expected = "\
Usage: lazyagile [teamselect]

  lazyagile             open the board you used last
  lazyagile teamselect  pick another board first
  lazyagile --version   show the version
  lazyagile --help      show this text
";
    assert_eq!(output, expected);
}

#[test]
fn anything_else_shows_the_help_as_an_error() {
    for args in [&["--other"][..], &["teamselect", "now"]] {
        let (success, output, errors) = lazyagile(args);

        assert!(!success);
        assert_eq!(output, "");
        assert!(errors.starts_with("Usage: lazyagile"));
    }
}

#[test]
fn says_that_it_needs_a_terminal() {
    for args in [&[][..], &["teamselect"]] {
        let (success, output, errors) = lazyagile(args);

        assert!(!success);
        assert_eq!(output, "");
        assert_eq!(errors, "Lazyagile only works in a terminal.\n");
    }
}
