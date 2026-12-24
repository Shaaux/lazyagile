//! The Lazyagile app. It only shows its version until v0.1 is built.

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    if env::args_os().nth(1).is_some_and(|arg| arg == "--version") {
        writeln!(io::stdout(), "lazyagile {}", env!("CARGO_PKG_VERSION"))?;
        return Ok(ExitCode::SUCCESS);
    }
    writeln!(io::stderr(), "Lazyagile isn't ready to use yet.")?;
    Ok(ExitCode::FAILURE)
}
