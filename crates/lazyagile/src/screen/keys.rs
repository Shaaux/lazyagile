//! The list of all keys.

use ratatui::buffer::Buffer;
use ratatui::layout::{Rect, Size};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Clear, Widget};

use super::{bold, key, parts, put, put_right, quiet};
use crate::keys::{KEYS, Place};
use crate::theme::Role;

/// How many lines don't fit.
pub fn below(screen: Size) -> usize {
    let [_, middle, _] = parts(Rect::new(0, 0, screen.width, screen.height));
    let room = usize::from(middle.height.saturating_sub(2));
    lines().len().saturating_sub(room)
}

pub fn draw(top: usize, area: Rect, buffer: &mut Buffer) {
    Clear.render(area, buffer);
    let area = Rect {
        x: area.x + 1,
        width: area.width - 2,
        ..area
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Role::Focus.style())
        .title(Line::from(bold(" All keys ")));
    let inside = block.inner(area);
    block.render(area, buffer);
    let back = Line::from(vec![quiet(" "), key("q"), quiet(" back ")]);
    put_right(buffer, area, 2, 0, back);
    let lines = lines();
    let room = usize::from(inside.height);
    let more = lines.len().saturating_sub(top + room);
    if more > 0 {
        let text = quiet(format!(" {more} more ")).into();
        put_right(buffer, area, 2, area.height - 1, text);
    }
    for (row, line) in (0..inside.height).zip(lines.into_iter().skip(top)) {
        put(buffer, inside, 2, row, line);
    }
}

fn lines() -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for place in [Place::Board, Place::Everywhere, Place::Keys] {
        if !lines.is_empty() {
            lines.push(Line::default());
        }
        lines.push(bold(place.name()).into());
        for entry in KEYS.iter().filter(|entry| entry.place == place) {
            let keys: Vec<_> = entry.keys.iter().map(|(key, _)| *key).collect();
            lines.push(Line::from(vec![
                key(format!("{:13}", keys.join(" "))),
                entry.help.into(),
            ]));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_every_key() {
        let shown: Vec<_> = lines().iter().map(ToString::to_string).collect();

        for entry in KEYS {
            assert!(
                shown.iter().any(|line| line.ends_with(entry.help)),
                "{entry:?}"
            );
        }
    }

    #[test]
    fn counts_what_does_not_fit() {
        let all = lines().len();
        let room = u16::try_from(all).unwrap() + 4 + 2;

        assert_eq!(below(Size::new(60, room)), 0);
        assert_eq!(below(Size::new(60, room - 1)), 1);
        assert_eq!(below(Size::new(60, 1)), all);
    }

    #[test]
    fn says_how_much_more_there_is() {
        let below_the_list = |top| {
            let area = Rect::new(0, 0, 60, 10);
            let mut buffer = Buffer::empty(area);
            draw(top, area, &mut buffer);
            let text = (1..58).map(|x| buffer[(x, 9)].symbol()).collect::<String>();
            text.trim_matches(['╰', '─', '╯', ' ']).to_owned()
        };
        let last = lines().len() - 8;

        assert_eq!(below_the_list(0), format!("{last} more"));
        assert_eq!(below_the_list(2), format!("{} more", last - 2));
        assert_eq!(below_the_list(last), "");
    }
}
