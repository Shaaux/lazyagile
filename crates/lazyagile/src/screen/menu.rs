use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::text::{cut, width};
use super::{highlight, in_the_middle, key, list_frame, put, put_right, quiet};
use crate::list::first_visible;
use crate::state::{CanMove, Menu, State};

const NAME_COLUMN: u16 = 5;

pub fn draw(state: &State, menu: &Menu, area: Rect, buffer: &mut Buffer) {
    let count = menu.destinations.len();
    let height = u16::try_from(count + 2).unwrap_or(u16::MAX);
    let area = in_the_middle(area, height);
    let room = usize::from(area.height.saturating_sub(2));
    let first = first_visible(menu.selected, room);
    let below = count.saturating_sub(first + room);
    let title = format!("Move {}", menu.item.number.as_str());
    let inside = list_frame(&title, true, below, area, buffer);
    let visible = menu.destinations.iter().enumerate().skip(first);
    for (row, (index, destination)) in (0..inside.height).zip(visible) {
        let letter = destination.key.map_or(" ".into(), String::from);
        put(buffer, inside, 2, row, key(letter));
        let note = match state.can_move_to(menu, &destination.target) {
            CanMove::Yes => String::new(),
            CanMove::Here => "it is here".into(),
            CanMove::No => "not allowed by Jira".into(),
            CanMove::FirstTo(status) => format!("first to {}", state.status_name(&status)),
        };
        let room = usize::from(inside.width - NAME_COLUMN - 2);
        let note = cut(&note, room / 2);
        let name = cut(destination.name.as_str(), room - width(&note) - 2);
        if note.is_empty() {
            put(buffer, inside, NAME_COLUMN, row, name);
        } else {
            put(buffer, inside, NAME_COLUMN, row, quiet(name));
        }
        put_right(buffer, inside, 2, row, quiet(note).into());
        if index == menu.selected {
            highlight(buffer, inside, row);
        }
    }
}
