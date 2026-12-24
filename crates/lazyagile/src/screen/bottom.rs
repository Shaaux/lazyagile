use std::time::Duration;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use super::text::cut;
use super::{bold, highlight, key, put, put_right, quiet};
use crate::keys::{Entry, KEYS, Place};
use crate::state::{AfterSaving, Connection, State};
use crate::theme::Role;

pub fn draw(state: &State, area: Rect, buffer: &mut Buffer) {
    put(buffer, area, 2, 0, hints(state.place(), area.width));
    if let Some(message) = what_we_wait_for(state).as_ref().or(state.message.as_ref()) {
        let text = cut(message, usize::from(area.width) - 4);
        put(buffer, area, 2, 1, Span::styled(text, Role::Review.style()));
    }
    let last = Rect {
        y: area.y + 2,
        ..area
    };
    let mode = if state.place() == Place::Text {
        " INSERT "
    } else {
        " NORMAL "
    };
    let mut line = Line::from(vec![Span::styled(mode, Role::Focus.label()), "  ".into()]);
    if let Some(number) = under_cursor(state) {
        line.push_span(bold(number));
    }
    if let Some(first) = &state.first_of_two_keys {
        line.push_span(quiet(format!("  {first} …")));
    }
    put(buffer, last, 0, 0, line);
    put_right(buffer, last, 1, 0, connection(state));
    highlight(buffer, last, 0);
}

fn hints(place: Place, width: u16) -> Line<'static> {
    let main = |place| {
        KEYS.iter()
            .filter(move |entry| entry.place == place)
            .filter_map(|entry| Some(hint(entry, entry.short?)))
    };
    let mut hints: Vec<_> = main(place).collect();
    let has_all = !matches!(place, Place::Text | Place::Question);
    let all: Vec<_> = main(Place::Everywhere).filter(|_| has_all).collect();
    let join = |hints: &[Vec<Span<'static>>]| {
        let hints = hints.iter().chain(&all).map(Vec::as_slice);
        Line::from(hints.collect::<Vec<_>>().join(&Span::raw("   ")))
    };
    let room = usize::from(width) - 4;
    let fits = |count: &usize| {
        let first: Vec<_> = hints.iter().take(*count).cloned().collect();
        join(&first).width() <= room
    };
    let count = (0..=hints.len()).rev().find(fits).unwrap_or(0);
    hints.truncate(count);
    join(&hints)
}

fn hint(entry: &Entry, short: &str) -> Vec<Span<'static>> {
    let keys: Vec<_> = entry.keys.iter().map(|(key, _)| *key).collect();
    vec![key(keys.join("/")), quiet(format!(" {short}"))]
}

fn what_we_wait_for(state: &State) -> Option<String> {
    let changes = match state.count_unsaved() {
        1 => "1 change".into(),
        count => format!("{count} changes"),
    };
    Some(match state.after_saving.as_ref()? {
        AfterSaving::Quit => format!("Saving {changes}. ctrl-c again leaves without waiting"),
        AfterSaving::Open(_) => format!("Saving {changes} before the other board opens"),
    })
}

fn under_cursor(state: &State) -> Option<String> {
    let board = state.board.as_ref()?;
    let item = board.shown(board.cursor().item.as_ref()?)?;
    Some(item.number.as_str().to_owned())
}

fn connection(state: &State) -> Line<'static> {
    let since = |moment| short_duration(state.time_to_or_since(moment));
    let (mark, text) = match state.connection {
        Connection::Connecting => (Role::Review, "connecting to Jira".into()),
        Connection::Live { checked } => (Role::Done, format!("Jira, {} ago", since(checked))),
        Connection::Slowed { until } => (
            Role::Review,
            format!("Jira asked us to wait {}", since(until)),
        ),
        Connection::Lost { .. } => (Role::Blocked, "no connection, trying again".into()),
        Connection::SignedOut => (Role::Blocked, "signed out of Jira".into()),
    };
    Line::from(vec![Span::styled("● ", mark.style()), quiet(text)])
}

fn short_duration(time: Duration) -> String {
    match time.as_secs() {
        seconds @ 0..60 => format!("{seconds}s"),
        seconds => format!("{}m", seconds / 60),
    }
}

#[cfg(test)]
mod tests {
    use ratatui::style::Color;

    use super::*;
    use crate::state::sample::state;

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
        let mut state = state(60, 20);
        state.message = Some("x".repeat(100));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 60, 8));

        draw(&state, Rect::new(0, 1, 60, 3), &mut buffer);

        let row = |y| (0..60).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert_eq!(row(2), format!("  {}…  ", "x".repeat(55)));
        let colored =
            (0..8).filter(|y| [0, 59].iter().any(|x| buffer[(*x, *y)].bg != Color::Reset));
        assert_eq!(colored.collect::<Vec<_>>(), [3]);
    }
}
