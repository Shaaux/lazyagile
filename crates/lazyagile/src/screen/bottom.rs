use std::time::Duration;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Widget};

use super::text::wrap;
use super::{bold, entries_of, highlight, key, put, put_right, quiet};
use crate::keys::{Entry, Place};
use crate::state::{AfterSaving, Connection, State};
use crate::theme::Role;

pub fn draw(state: &State, area: Rect, buffer: &mut Buffer) {
    put(buffer, area, 2, 0, hints(state, area.width));
    let message = state.message.clone().or_else(|| what_we_wait_for(state));
    draw_message(&message.unwrap_or_default(), area, buffer);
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

fn draw_message(message: &str, area: Rect, buffer: &mut Buffer) {
    let lines = wrap(message, usize::from(area.width) - 4);
    let bottom = area.y + 1;
    for (y, line) in (0..=bottom).rev().zip(lines.into_iter().rev()) {
        let row = Rect {
            y,
            height: 1,
            ..area
        };
        Clear.render(row, buffer);
        put(buffer, row, 2, 0, Span::styled(line, Role::Review.style()));
    }
}

fn hints(state: &State, width: u16) -> Line<'static> {
    let place = state.place();
    let main = |place| entries_of(state, place).filter_map(|entry| Some(hint(entry, entry.short?)));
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
    use ratatui::buffer::Cell;
    use ratatui::style::Color;
    use rules::{ProjectId, Rights};

    use super::*;
    use crate::board::sample::{item, open};
    use crate::state::sample::state;

    #[test]
    fn shows_every_hint_that_fits() {
        let state = state(60, 20);
        let all = hints(&state, u16::MAX).to_string();
        let width = u16::try_from(Line::raw(&all).width()).unwrap() + 4;
        let hints = |width| hints(&state, width).to_string();

        assert_eq!(hints(width), all);
        let fewer = hints(width - 1);
        assert_eq!(fewer.split("   ").count(), all.split("   ").count() - 1);
        assert!(fewer.contains('?') && all.contains('?'));
        assert_eq!(hints(5), hints(4));
        assert!(hints(4).contains('?'));
    }

    #[test]
    fn a_long_message_grows_upwards_and_colors_one_line() {
        let mut state = state(60, 20);
        state.message = Some(format!("{} {}", "x".repeat(50), "y".repeat(20)));
        state.after_saving = Some(AfterSaving::Quit);
        let mut buffer = Buffer::filled(Rect::new(0, 0, 60, 8), Cell::new("."));

        draw(&state, Rect::new(0, 3, 60, 3), &mut buffer);

        let row = |y| (0..60).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert_eq!(row(2), ".".repeat(60));
        assert_eq!(row(3).trim_end(), format!("  {}", "x".repeat(50)));
        assert_eq!(row(4).trim_end(), format!("  {}", "y".repeat(20)));
        let colored =
            (0..8).filter(|y| [0, 59].iter().any(|x| buffer[(*x, *y)].bg != Color::Reset));
        assert_eq!(colored.collect::<Vec<_>>(), [5]);
    }

    #[test]
    fn hides_the_keys_i_have_no_right_to() {
        let mut state = state(100, 20);
        let hints = |state: &State| hints(state, u16::MAX).to_string();
        let rights = |move_items, order| Rights {
            move_items,
            order,
            assign: true,
        };
        let mut shown = Vec::new();
        for rights in [
            rights(true, true),
            rights(false, true),
            rights(false, false),
        ] {
            let mut open = open(vec![item("1", "open")]);
            open.rights.insert(ProjectId::new("LA"), rights);
            state.board = Some(open);
            let hints = hints(&state);
            shown.push(["H/L", "J/K", "m menu", "j/k"].map(|key| hints.contains(key)));
        }

        let expected = [
            [true, true, true, true],
            [false, true, true, true],
            [false, false, false, true],
        ];
        assert_eq!(shown, expected);
    }
}
