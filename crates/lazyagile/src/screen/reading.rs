use std::collections::BTreeMap;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Line;

use super::{bold, entries_of, item_card, key, list_frame, middle_of_screen, put, quiet};
use crate::keys::Place;
use crate::state::{State, Window};

pub fn hidden_lines(state: &State) -> usize {
    let lines = match state.windows.last() {
        Some(Window::Keys { .. }) => lines_of_keys(state).len(),
        Some(Window::Account { .. }) => lines_of_account(state).len(),
        Some(Window::Card(card)) => item_card::rows(state, card).lines.len(),
        None
        | Some(
            Window::Boards(_)
            | Window::SignIn(_)
            | Window::Move(_)
            | Window::Form(_)
            | Window::KeepInFile(_),
        ) => 0,
    };
    let room = middle_of_screen(state.size).height.saturating_sub(2);
    lines.saturating_sub(usize::from(room))
}

pub fn draw(title: &str, lines: Vec<Line<'static>>, top: usize, area: Rect, buffer: &mut Buffer) {
    let room = usize::from(area.height.saturating_sub(2));
    let below = lines.len().saturating_sub(top + room);
    let inside = list_frame(title, true, below, area, buffer);
    for (row, line) in (0..inside.height).zip(lines.into_iter().skip(top)) {
        put(buffer, inside, 2, row, line);
    }
}

pub fn lines_of_keys(state: &State) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for place in Place::ALL {
        if !lines.is_empty() {
            lines.push(Line::default());
        }
        lines.push(bold(place.name()).into());
        for entry in entries_of(state, place) {
            let keys: Vec<_> = entry.keys.iter().map(|(key, _)| *key).collect();
            lines.push(Line::from(vec![
                key(format!("{:13}", keys.join(" "))),
                entry.help.into(),
            ]));
        }
    }
    lines
}

pub fn lines_of_account(state: &State) -> Vec<Line<'static>> {
    let row =
        |name: &str, value: String| Line::from(vec![quiet(format!("{name:13}")), value.into()]);
    let mut lines = vec![bold("Your account").into()];
    if let Some(me) = &state.me {
        lines.push(row("Name", me.name.as_str().into()));
    }
    if let Some(account) = &state.account {
        let site = account.address.host();
        lines.push(row("Jira", site.into()));
        lines.push(row("Email", account.email.clone()));
        let expires = account.expires.strftime("%-d %b %Y").to_string();
        lines.push(row("Token until", expires));
    }
    if let Some(open) = &state.board {
        let projects: BTreeMap<_, _> = open
            .items()
            .filter_map(|item| {
                let (project, _) = item.number.as_str().rsplit_once('-')?;
                Some((project, open.rights.get(&item.project)?))
            })
            .collect();
        lines.extend([Line::default(), bold("What you may do").into()]);
        for (project, rights) in projects {
            let all = [
                (rights.move_items, "move"),
                (rights.order, "put in order"),
                (rights.assign, "assign"),
            ];
            let mine: Vec<_> = all
                .iter()
                .filter(|(may, _)| *may)
                .map(|(_, what)| *what)
                .collect();
            let mine = if mine.is_empty() {
                "only read".into()
            } else {
                mine.join(", ")
            };
            lines.push(row(project, mine));
        }
        let people: BTreeMap<_, _> = open
            .items()
            .filter_map(|item| item.person.as_ref())
            .map(|person| {
                let name = person.name.as_str().to_lowercase();
                ((name, &person.id), person)
            })
            .collect();
        lines.extend([Line::default(), bold("Who has work on this board").into()]);
        lines.extend(
            people
                .values()
                .map(|person| Line::raw(person.name.as_str().to_owned())),
        );
    }
    lines.extend([
        Line::default(),
        quiet("People and rights are changed in Jira.").into(),
    ]);
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::KEYS;
    use crate::state::sample::state;

    #[test]
    fn shows_every_key() {
        let shown: Vec<_> = lines_of_keys(&state(60, 20))
            .iter()
            .map(ToString::to_string)
            .collect();

        for entry in KEYS {
            assert!(
                shown.iter().any(|line| line.ends_with(entry.help)),
                "{entry:?}"
            );
        }
    }

    #[test]
    fn counts_what_does_not_fit() {
        let hidden_at = |height| {
            let mut state = state(60, height);
            state.windows = vec![Window::Keys { top: 0 }];
            hidden_lines(&state)
        };
        let all = lines_of_keys(&state(60, 20)).len();
        let room = u16::try_from(all).unwrap() + 4 + 2;

        assert_eq!(
            [hidden_at(room), hidden_at(room - 1), hidden_at(1)],
            [0, 1, all]
        );
    }

    #[test]
    fn says_how_much_more_there_is() {
        let text_below_the_list = |top| {
            let area = Rect::new(0, 0, 60, 10);
            let mut buffer = Buffer::empty(area);
            draw("", lines_of_keys(&state(60, 20)), top, area, &mut buffer);
            let text = (1..58).map(|x| buffer[(x, 9)].symbol()).collect::<String>();
            text.trim_matches(['╰', '─', '╯', ' ']).to_owned()
        };
        let last = lines_of_keys(&state(60, 20)).len() - 8;

        assert_eq!(text_below_the_list(0), format!("{last} more"));
        assert_eq!(text_below_the_list(2), format!("{} more", last - 2));
        assert_eq!(text_below_the_list(last), "");
    }
}
