//! Starts the real program, the way a user does.

#![allow(clippy::expect_used, reason = "a test may stop with a panic")]

use std::process::Command;

/// Whether it ended well, its output and its error output.
fn lazyagile(args: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_lazyagile"))
        .args(args)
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
fn anything_else_ends_with_an_error() {
    let (success, output, errors) = lazyagile(&[]);

    assert!(!success);
    assert_eq!(output, "");
    assert_eq!(errors, "Lazyagile isn't ready to use yet.\n");
}
