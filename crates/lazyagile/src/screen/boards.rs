use ratatui::buffer::Buffer;
use ratatui::layout::{Rect, Size};
use ratatui::style::Style;
use rules::Board;

use super::text::cut;
use super::{bold, list_frame, middle_of_screen, put, quiet};
use crate::state::BoardList;
use crate::theme::BEHIND_CURSOR;

const HEIGHT: u16 = 3;

pub fn boards_that_fit(screen: Size) -> usize {
    room(middle_of_screen(screen).height.saturating_sub(2))
}

fn room(height: u16) -> usize {
    usize::from((height + 1) / HEIGHT)
}

pub fn draw(list: &BoardList, has_board: bool, area: Rect, buffer: &mut Buffer) {
    let names = list.names.as_deref();
    let visible = list.visible(room(area.height.saturating_sub(2)));
    let below = names.map_or(0, <[_]>::len) - visible.end;
    let inside = list_frame("Pick a board", has_board, below, area, buffer);
    let names = match names {
        None => {
            put(buffer, inside, 2, 0, quiet("Asking Jira for your boards"));
            return;
        }
        Some([]) => {
            put(buffer, inside, 2, 0, "Jira shows you no boards.");
            let text = "Ask someone for access to one, and press S to look again.";
            put(buffer, inside, 2, 1, quiet(text));
            return;
        }
        Some(names) => names,
    };
    let cells = usize::from(inside.width) - 4;
    for (y, index) in (0..).step_by(usize::from(HEIGHT)).zip(visible) {
        let Some(board) = names.get(index) else {
            continue;
        };
        put(buffer, inside, 2, y, bold(cut(board.name.as_str(), cells)));
        let about = list.details.get(&board.id).map_or("…".into(), about);
        put(buffer, inside, 2, y + 1, quiet(cut(&about, cells)));
        if index == list.selected {
            let rows = Rect {
                y: inside.y + y,
                height: 2,
                ..inside
            };
            buffer.set_style(rows, Style::new().bg(BEHIND_CURSOR));
        }
    }
}

fn about(board: &Board) -> String {
    let sprints = if board.sprints.is_some() {
        "with sprints"
    } else {
        "without sprints"
    };
    let columns: Vec<_> = board
        .columns
        .iter()
        .map(|column| column.name.as_str())
        .collect();
    format!("{sprints}: {}", columns.join(", "))
}
