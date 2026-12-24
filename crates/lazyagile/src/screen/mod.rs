//! Draws the state. Nothing here changes it.

mod board;
mod bottom;
mod card;
mod keys;
#[cfg(test)]
mod tests;
mod text;
mod top;

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::state::{State, Window};
use crate::theme::{self, Role};

pub use keys::below as keys_below;

/// The smallest window everything fits in.
const SMALLEST: (u16, u16) = (60, 20);
/// From this width on, there is room for longer texts.
const WIDE: u16 = 110;

pub fn draw(state: &State, frame: &mut Frame) {
    let area = frame.area();
    let buffer = frame.buffer_mut();
    if area.width < SMALLEST.0 || area.height < SMALLEST.1 {
        too_small(area, buffer);
        return;
    }
    let [top, middle, bottom] = parts(area);
    top::draw(state, top, buffer);
    match &state.board {
        Some(board) => board::draw(state, board, middle, buffer),
        None => put(buffer, middle, 2, 1, "Loading the board"),
    }
    for window in &state.windows {
        match window {
            Window::Keys { top } => keys::draw(*top, middle, buffer),
        }
    }
    bottom::draw(state, bottom, buffer);
}

/// The top line, the middle and the last three lines.
fn parts(area: Rect) -> [Rect; 3] {
    let (first, last) = (1, 3);
    let middle = area.height.saturating_sub(first + last);
    [
        Rect {
            height: first,
            ..area
        },
        Rect {
            y: area.y + first,
            height: middle,
            ..area
        },
        Rect {
            y: area.y + first + middle,
            height: last,
            ..area
        },
    ]
}

fn too_small(area: Rect, buffer: &mut Buffer) {
    let (width, height) = SMALLEST;
    let text = [
        "This window is too small.".to_owned(),
        format!("Lazyagile needs {width} by {height}."),
        format!("Now {} by {}.", area.width, area.height),
    ];
    for (row, line) in (0..).zip(text) {
        put(buffer, area, 0, row, line);
    }
}

/// Writes a line at a place in an area, and leaves out what doesn't fit.
fn put(buffer: &mut Buffer, area: Rect, x: u16, y: u16, line: impl Into<Line<'static>>) {
    if y < area.height {
        let room = area.width.saturating_sub(x);
        buffer.set_line(area.x + x, area.y + y, &line.into(), room);
    }
}

/// Writes a line that ends this far from the right side.
fn put_right(buffer: &mut Buffer, area: Rect, from_right: u16, y: u16, line: Line<'static>) {
    let width = u16::try_from(line.width()).unwrap_or(u16::MAX);
    let x = area.width.saturating_sub(width.saturating_add(from_right));
    put(buffer, area, x, y, line);
}

/// Marks a line that was already written as the one with the cursor.
fn highlight(buffer: &mut Buffer, area: Rect, y: u16) {
    for x in area.left()..area.right() {
        theme::highlight(&mut buffer[(x, area.y + y)]);
    }
}

fn quiet(text: impl Into<String>) -> Span<'static> {
    Span::styled(text.into(), Role::Quiet.style())
}

fn bold(text: impl Into<String>) -> Span<'static> {
    Span::styled(text.into(), Role::Text.bold())
}

/// How a key looks in a text.
fn key(text: impl Into<String>) -> Span<'static> {
    Span::styled(text.into(), Role::Focus.bold())
}

#[cfg(test)]
mod places {
    use super::*;

    /// An area with room around it, so that writing outside it shows.
    const AREA: Rect = Rect::new(2, 1, 4, 2);

    fn written(write: impl FnOnce(&mut Buffer)) -> Buffer {
        let mut buffer = Buffer::filled(Rect::new(0, 0, 8, 4), ratatui::buffer::Cell::new("."));
        write(&mut buffer);
        buffer
    }

    #[test]
    fn the_parts_fill_the_window() {
        assert_eq!(
            parts(Rect::new(0, 0, 60, 20)),
            [
                Rect::new(0, 0, 60, 1),
                Rect::new(0, 1, 60, 16),
                Rect::new(0, 17, 60, 3),
            ]
        );
    }

    #[test]
    fn writes_only_inside_its_area() {
        let buffer = written(|buffer| {
            put(buffer, AREA, 1, 0, "abcdef");
            put(buffer, AREA, 3, 1, "gh");
            put(buffer, AREA, 4, 0, "x");
            put(buffer, AREA, 0, 2, "x");
        });

        let rows = ["........", "...abc..", ".....g..", "........"];
        assert_eq!(buffer, Buffer::with_lines(rows));
    }

    #[test]
    fn writes_up_to_the_right_side() {
        let buffer = written(|buffer| {
            put_right(buffer, AREA, 0, 0, "ab".into());
            put_right(buffer, AREA, 1, 1, "cd".into());
        });

        let rows = ["........", "....ab..", "...cd...", "........"];
        assert_eq!(buffer, Buffer::with_lines(rows));
    }
}
