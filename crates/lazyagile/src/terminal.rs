use std::io::Write;
use std::time::Duration;
use std::{io, panic, process, thread};

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, DisableBracketedPaste, EnableBracketedPaste, Event};
use ratatui::crossterm::execute;
use ratatui::layout::Size;
use tokio::runtime::Runtime;
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::{self, MissedTickBehavior};

use crate::app::App;
use crate::computer::Computer;
use crate::screen;
use crate::state::{Message, Now, State};
use crate::text_field::PastedText;

const TICK: Duration = Duration::from_secs(1);

pub fn run(start_with_board_list: bool) -> io::Result<()> {
    let runtime = Runtime::new()?;
    end_after_a_crash();
    let mut terminal = ratatui::try_init()?;
    let result = execute!(io::stdout(), EnableBracketedPaste)
        .and_then(|()| runtime.block_on(run_app(&mut terminal, start_with_board_list)));
    execute!(io::stdout(), DisableBracketedPaste).ok();
    ratatui::try_restore()?;
    if let Ok(Err(reason)) = &result {
        writeln!(io::stderr(), "Not everything was saved. {reason}")?;
    }
    runtime.shutdown_background();
    result.map(|_| ())
}

async fn run_app(
    terminal: &mut DefaultTerminal,
    start_with_board_list: bool,
) -> io::Result<Result<(), String>> {
    let mut state = State::new(Now::read(), terminal.size()?);
    state.start_with_board_list = start_with_board_list;
    let mut app = App::new(state, Computer::new);
    read_keys(app.sender());
    tokio::spawn(tick(app.sender()));
    loop {
        terminal.draw(|frame| screen::draw(&app.state, frame))?;
        if !app.next().await {
            break;
        }
    }
    Ok(app.finish_saving())
}

fn read_keys(sender: UnboundedSender<Message>) {
    thread::spawn(move || {
        while let Ok(event) = event::read() {
            let message = match event {
                Event::Key(key) => Message::Key(key),
                Event::Paste(text) => Message::Paste(PastedText(text)),
                Event::Resize(width, height) => Message::Resize(Size::new(width, height)),
                Event::FocusGained | Event::FocusLost | Event::Mouse(_) => continue,
            };
            if sender.send(message).is_err() {
                return;
            }
        }
        sender.send(Message::NoTerminal).ok();
    });
}

async fn tick(sender: UnboundedSender<Message>) {
    let mut ticks = time::interval(TICK);
    // After the computer slept, one is enough.
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    while sender.send(Message::Tick).is_ok() {
        ticks.tick().await;
    }
}

/// A crash anywhere ends the app. Ratatui adds its own step before this one,
/// which gives the terminal back.
fn end_after_a_crash() {
    let show = panic::take_hook();
    panic::set_hook(Box::new(move |crash| {
        execute!(io::stdout(), DisableBracketedPaste).ok();
        show(crash);
        process::exit(101);
    }));
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::process::Command;

    use tokio::sync::mpsc::unbounded_channel;
    use tokio::time::timeout;

    use super::*;

    #[tokio::test]
    async fn time_passes_every_second() {
        let (sender, mut messages) = unbounded_channel();
        tokio::spawn(tick(sender));
        let three = async {
            for _ in 0..3 {
                assert!(matches!(messages.recv().await, Some(Message::Tick)));
            }
        };

        assert!(timeout(Duration::from_secs(5), three).await.is_ok());
    }

    #[test]
    #[ignore = "crashes on purpose, for the next test"]
    fn crashes() {
        end_after_a_crash();
        panic!("on purpose");
    }

    #[test]
    fn a_crash_stops_the_app_and_cleans_up() {
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", "terminal::tests::crashes", "--ignored"])
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(101));
        let shown = String::from_utf8_lossy(&output.stdout);
        assert!(shown.contains("\u{1b}[?2004l"), "{shown}");
        // The test program had no chance to say how it went.
        assert!(!shown.contains("test result"), "{shown}");
    }
}
