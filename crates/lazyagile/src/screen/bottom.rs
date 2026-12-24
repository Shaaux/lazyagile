//! The last three lines: some keys, a message, and the connection.

use std::time::Duration;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::text::cut;
use super::{bold, key, put, put_right, quiet};
use crate::keys::{Entry, KEYS, Place};
use crate::state::{Connection, State};
use crate::theme::{Role, UNDER_CURSOR};

pub fn draw(state: &State, area: Rect, buffer: &mut Buffer) {
    put(buffer, area, 2, 0, hints(state.place(), area.width));
    if let Some(message) = &state.message {
        let text = cut(message, usize::from(area.width) - 4);
        put(buffer, area, 2, 1, Span::styled(text, Role::Review.style()));
    }
    let last = Rect {
        y: area.y + 2,
        height: 1,
        ..area
    };
    buffer.set_style(last, Style::new().bg(UNDER_CURSOR));
    let mut line = Line::from(vec![
        Span::styled(" NORMAL ", Role::Focus.label()),
        "  ".into(),
    ]);
    if let Some(number) = under_cursor(state) {
        line.push_span(bold(number));
    }
    if let Some(first) = &state.begun {
        line.push_span(quiet(format!("  {first} …")));
    }
    put(buffer, last, 0, 0, line);
    put_right(buffer, last, 1, 0, connection(state));
}

/// As many of the main keys as fit. How to see all of them always does.
fn hints(place: Place, width: u16) -> Line<'static> {
    let main = |place| {
        KEYS.iter()
            .filter(move |entry| entry.place == place)
            .filter_map(|entry| Some(hint(entry, entry.short?)))
    };
    let mut hints: Vec<_> = main(place).collect();
    let all: Vec<_> = main(Place::Everywhere).collect();
    let join = |hints: &[Vec<Span<'static>>]| {
        let hints = hints.iter().chain(&all).map(Vec::as_slice);
        Line::from(hints.collect::<Vec<_>>().join(&Span::raw("   ")))
    };
    while !hints.is_empty() && join(&hints).width() > usize::from(width) - 4 {
        hints.pop();
    }
    join(&hints)
}

fn hint(entry: &Entry, short: &str) -> Vec<Span<'static>> {
    let keys: Vec<_> = entry.keys.iter().map(|(key, _)| *key).collect();
    vec![key(keys.join("/")), quiet(format!(" {short}"))]
}

fn under_cursor(state: &State) -> Option<String> {
    let board = state.board.as_ref()?;
    let item = board.shown(board.cursor().item.as_ref()?)?;
    Some(item.number.as_str().to_owned())
}

fn connection(state: &State) -> Line<'static> {
    let since = |moment| short(state.between(moment));
    let (mark, text) = match state.connection {
        Connection::Connecting => (Role::Review, "connecting to Jira".into()),
        Connection::Live { checked } => (Role::Done, format!("Jira, {} ago", since(checked))),
        Connection::Slowed { until } => (
            Role::Review,
            format!("Jira asked us to wait {}", since(until)),
        ),
        Connection::Lost => (Role::Blocked, "no connection, trying again".into()),
        Connection::SignedOut => (Role::Blocked, "signed out of Jira".into()),
    };
    Line::from(vec![Span::styled("● ", mark.style()), quiet(text)])
}

/// `4s` or `3m`.
fn short(time: Duration) -> String {
    match time.as_secs() {
        seconds @ 0..60 => format!("{seconds}s"),
        seconds => format!("{}m", seconds / 60),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use ratatui::layout::Size;

    use super::*;
    use crate::state::Now;

    fn state() -> State {
        let now = Now {
            instant: Instant::now(),
            time: "2026-12-24T12:00:00+01:00[Europe/Amsterdam]"
                .parse()
                .unwrap(),
        };
        State::new(now, Size::new(60, 20))
    }

    #[test]
    fn shows_every_hint_that_fits() {
        let all = hints(Place::Board, u16::MAX).to_string();
        let width = u16::try_from(Line::raw(&all).width()).unwrap() + 4;
        let hints = |width| hints(Place::Board, width).to_string();

        assert_eq!(hints(width), all);
        let fewer = hints(width - 1);
        assert_eq!(fewer.split("   ").count(), all.split("   ").count() - 1);
        assert!(fewer.contains('?') && all.contains('?'));
        assert_eq!(hints(5), hints(4));
        assert!(hints(4).contains('?'));
    }

    #[test]
    fn cuts_a_long_message_and_colors_one_line() {
        let mut state = state();
        state.message = Some("x".repeat(100));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 60, 8));

        draw(&state, Rect::new(0, 1, 60, 3), &mut buffer);

        let row = |y| (0..60).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert_eq!(row(2), format!("  {}…  ", "x".repeat(55)));
        let colored = (0..8)
            .filter(|y| buffer[(0, *y)].bg == UNDER_CURSOR || buffer[(59, *y)].bg == UNDER_CURSOR);
        assert_eq!(colored.collect::<Vec<_>>(), [3]);
    }
}
