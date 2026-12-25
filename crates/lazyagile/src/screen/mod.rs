//! Draws the state. Nothing here changes it.

mod board;
mod boards;
mod bottom;
mod card;
mod form;
mod item_card;
mod menu;
mod reading;
mod sign_in;
mod subtask;
#[cfg(test)]
mod tests;
mod text;
mod top;

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Rect, Size};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Widget};

use crate::keys::{Entry, KEYS, Place};
use crate::state::{Connection, State, Window};
use crate::text_field::TextField;
use crate::theme::{self, Role};

pub use boards::boards_that_fit;
pub use item_card::{CardLayout, layout_of_card};
pub use reading::hidden_lines;

const SMALLEST_WINDOW: (u16, u16) = (60, 20);
const WIDE_WINDOW: u16 = 110;
const QUESTION_WIDTH: u16 = 72;

pub fn draw(state: &State, frame: &mut Frame) {
    let area = frame.area();
    let buffer = frame.buffer_mut();
    if area.width < SMALLEST_WINDOW.0 || area.height < SMALLEST_WINDOW.1 {
        too_small(area, buffer);
        return;
    }
    let [top, middle, bottom] = top_middle_bottom(area);
    top::draw(state, top, buffer);
    if let Some(board) = &state.board {
        board::draw(state, board, middle, buffer);
    } else {
        put(buffer, middle, 2, 1, text_without_board(state));
        if state.jira.is_none() && state.windows.is_empty() {
            put(buffer, middle, 2, 2, quiet("S signs in again"));
        }
    }
    for window in &state.windows {
        match window {
            Window::Keys { top } => {
                reading::draw(
                    "All keys",
                    reading::lines_of_keys(state),
                    *top,
                    middle,
                    buffer,
                );
            }
            Window::Account { top } => {
                let lines = reading::lines_of_account(state);
                reading::draw("Account and people", lines, *top, middle, buffer);
            }
            Window::Boards(list) => {
                boards::draw(list, state.board.is_some(), middle, buffer);
            }
            Window::SignIn(sign_in) => sign_in::draw(sign_in, middle, buffer),
            Window::Card(card) => item_card::draw(state, card, middle, buffer),
            Window::Move(menu) => menu::draw(state, menu, middle, buffer),
            Window::Form(form) => form::draw(form, middle, buffer),
            Window::KeepInFile(_) => sign_in::draw_question_about_file(middle, buffer),
        }
    }
    bottom::draw(state, bottom, buffer);
}

fn text_without_board(state: &State) -> &'static str {
    match state.connection {
        Connection::Lost { .. } => "Jira doesn't answer. Lazyagile keeps trying.",
        Connection::SignedOut => "",
        Connection::Connecting | Connection::Live { .. } | Connection::Slowed { .. } => {
            if state.next_board.is_some() {
                "Loading the board"
            } else {
                "Starting"
            }
        }
    }
}

fn frame(title: &str, area: Rect, buffer: &mut Buffer) -> Rect {
    Clear.render(area, buffer);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Role::Focus.style())
        .title(Line::from(bold(format!(" {title} "))));
    let inside = block.inner(area);
    block.render(area, buffer);
    inside
}

fn list_frame(
    title: &str,
    can_close: bool,
    lines_below: usize,
    area: Rect,
    buffer: &mut Buffer,
) -> Rect {
    let area = Rect {
        x: area.x + 1,
        width: area.width - 2,
        ..area
    };
    let inside = frame(title, area, buffer);
    if can_close {
        let back = Line::from(vec![quiet(" "), key("q"), quiet(" back ")]);
        put_right(buffer, area, 2, 0, back);
    }
    if lines_below > 0 {
        let more = quiet(format!(" {lines_below} more ")).into();
        put_right(buffer, area, 2, area.height - 1, more);
    }
    inside
}

fn in_the_middle(area: Rect, height: u16) -> Rect {
    let width = QUESTION_WIDTH.min(area.width - 2);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

fn typing(field: &TextField, room: usize) -> Line<'static> {
    let (before, after) = field.parts();
    let mut before = before.to_owned();
    while text::width(&before) + 2 > room && !before.is_empty() {
        before.remove(0);
    }
    let mut after = after.chars();
    let under = after.next().map_or(" ".into(), String::from);
    let cursor = Style::new().add_modifier(Modifier::REVERSED);
    Line::from(vec![
        before.into(),
        Span::styled(under, cursor),
        after.collect::<String>().into(),
    ])
}

fn middle_of_screen(screen: Size) -> Rect {
    let [_, middle, _] = top_middle_bottom(Rect::new(0, 0, screen.width, screen.height));
    middle
}

fn top_middle_bottom(area: Rect) -> [Rect; 3] {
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
    let (width, height) = SMALLEST_WINDOW;
    let text = [
        "This window is too small.".to_owned(),
        format!("Lazyagile needs {width} by {height}."),
        format!("Now {} by {}.", area.width, area.height),
    ];
    for (row, line) in (0..).zip(text) {
        put(buffer, area, 0, row, line);
    }
}

fn entries_of(state: &State, place: Place) -> impl Iterator<Item = &'static Entry> {
    let of_place = KEYS.iter().filter(move |entry| entry.place == place);
    of_place.filter(|entry| state.may_use(entry))
}

fn put(buffer: &mut Buffer, area: Rect, x: u16, y: u16, line: impl Into<Line<'static>>) {
    if y < area.height {
        let room = area.width.saturating_sub(x);
        buffer.set_line(area.x + x, area.y + y, &line.into(), room);
    }
}

fn put_right(buffer: &mut Buffer, area: Rect, from_right: u16, y: u16, line: Line<'static>) {
    let width = u16::try_from(line.width()).unwrap_or(u16::MAX);
    let x = area.width.saturating_sub(width.saturating_add(from_right));
    put(buffer, area, x, y, line);
}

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

fn key(text: impl Into<String>) -> Span<'static> {
    Span::styled(text.into(), Role::Focus.bold())
}

#[cfg(test)]
mod places {
    use super::*;

    const AREA: Rect = Rect::new(2, 1, 4, 2);

    fn written(write: impl FnOnce(&mut Buffer)) -> Buffer {
        let mut buffer = Buffer::filled(Rect::new(0, 0, 8, 4), ratatui::buffer::Cell::new("."));
        write(&mut buffer);
        buffer
    }

    #[test]
    fn the_parts_fill_the_window() {
        assert_eq!(
            top_middle_bottom(Rect::new(0, 0, 60, 20)),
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
