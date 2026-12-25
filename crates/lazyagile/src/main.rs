use std::env;
use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: lazyagile [teamselect]

  lazyagile             open the board you used last
  lazyagile teamselect  pick another board first
  lazyagile --version   show the version
  lazyagile --help      show this text
";

fn main() -> io::Result<ExitCode> {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(|text| text.to_str()).collect();
    let start_with_board_list = match arguments.as_slice() {
        [] => false,
        [Some("teamselect")] => true,
        [Some("--version")] => {
            writeln!(io::stdout(), "lazyagile {}", env!("CARGO_PKG_VERSION"))?;
            return Ok(ExitCode::SUCCESS);
        }
        [Some("--help")] => {
            write!(io::stdout(), "{USAGE}")?;
            return Ok(ExitCode::SUCCESS);
        }
        _ => {
            write!(io::stderr(), "{USAGE}")?;
            return Ok(ExitCode::from(2));
        }
    };
    if !io::stdout().is_terminal() {
        writeln!(io::stderr(), "Lazyagile only works in a terminal.")?;
        return Ok(ExitCode::FAILURE);
    }
    lazyagile::terminal::run(start_with_board_list)?;
    Ok(ExitCode::SUCCESS)
}
