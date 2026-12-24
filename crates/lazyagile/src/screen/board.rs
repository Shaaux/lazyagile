//! The board: a line about the sprint, and the columns with their cards.

use jiff::ZonedDateTime;
use jiff::civil::Date;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Widget};
use rules::{Column, Estimate, Sprint};

use super::card::{self, Row};
use super::text::{cut, day, days, number, width};
use super::{WIDE, bold, key, put, put_right, quiet};
use crate::board::{Card, OpenBoard};
use crate::state::State;
use crate::theme::{Role, UNDER_CURSOR, icon};

/// Room for the line about the sprint, and the names of hidden columns.
const ABOVE: u16 = 4;
/// A column below this width only shows how many items it has.
const NARROW: u16 = 24;

pub fn draw(state: &State, board: &OpenBoard, area: Rect, buffer: &mut Buffer) {
    let today = state.now.time.date();
    head(board, &state.now.time, area, buffer);
    if board.board.sprints.is_some() && board.board.running_sprint().is_none() {
        no_sprint(area, buffer);
        return;
    }
    let all = &board.board.columns;
    let shown = visible(area.width, all.len(), board.cursor().column);
    hidden_columns(all, &shown, area, buffer);
    let below = Rect {
        y: area.y + ABOVE,
        height: area.height - ABOVE,
        ..area
    };
    let cards = board.cards();
    let mut x = below.x;
    for (index, width) in shown {
        let (Some(column), Some(cards)) = (all.get(index), cards.get(index)) else {
            continue;
        };
        let picture = ColumnPicture {
            board,
            column,
            cards,
            index,
            today,
        };
        picture.draw(Rect { x, width, ..below }, buffer);
        x += width + 1;
    }
}

fn head(board: &OpenBoard, now: &ZonedDateTime, area: Rect, buffer: &mut Buffer) {
    let line = match (&board.board.sprints, board.board.running_sprint()) {
        (None, _) => bold(board.board.name.as_str()).into(),
        (Some(_), None) => bold("No sprint is running").into(),
        (Some(_), Some(sprint)) => {
            let ends = ends(sprint, now);
            let room = usize::from(area.width).saturating_sub(width(&ends) + 6);
            put_right(buffer, area, 2, 1, quiet(ends).into());
            sprint_line(sprint, room)
        }
    };
    put(buffer, area, 2, 1, line);
    let blocked = blocked(board);
    if blocked > 0 {
        let text = format!("{} {blocked} blocked", icon::BLOCKED);
        let text = Span::styled(text, Role::Blocked.style());
        put_right(buffer, area, 2, 2, text.into());
    }
}

fn sprint_line(sprint: &Sprint, room: usize) -> Line<'static> {
    let name = cut(sprint.name.as_str(), room);
    let left = room.saturating_sub(width(&name) + 2);
    let goal = cut(sprint.goal.as_str(), left);
    Line::from(vec![bold(name), "  ".into(), goal.into()])
}

fn ends(sprint: &Sprint, now: &ZonedDateTime) -> String {
    let Some(end) = &sprint.end else {
        return String::new();
    };
    // Jira keeps a moment. The day depends on where I am.
    let end = end.to_zoned_datetime(now.time_zone().clone()).date();
    let today = now.date();
    match days(today, end) {
        ..0 => format!("should have ended {}", day(end, today)),
        0..=1 => format!("ends {}", day(end, today)),
        left => format!("{left} days left, ends {}", day(end, today)),
    }
}

fn blocked(board: &OpenBoard) -> usize {
    let cards = board.cards();
    let items = cards.iter().flatten().filter_map(|card| {
        let item = board.shown(&card.item)?;
        Some(item.blocked && !board.is_done(&item))
    });
    items.filter(|blocked| *blocked).count()
}

fn no_sprint(area: Rect, buffer: &mut Buffer) {
    let text = "Start one in Jira, and it appears here within 15 seconds.";
    put(buffer, area, 2, 3, quiet(text));
}

/// Which columns fit, with their widths. The one with the cursor always
/// does, and gets the cells that are left over.
fn visible(width: u16, columns: usize, cursor: usize) -> Vec<(usize, u16)> {
    let least = if width >= WIDE { 29 } else { 19 };
    let fits = usize::from((width + 1) / (least + 1)).clamp(1, columns.max(1));
    // One more column stays visible on the right, if there is one.
    let first = (cursor + 2).min(columns).saturating_sub(fits);
    let first = first.min(cursor);
    let count = u16::try_from(fits).unwrap_or(1);
    let each = (width - (count - 1)) / count;
    let left_over = (width - (count - 1)) % count;
    (first..columns.min(first + fits))
        .map(|index| (index, each + if index == cursor { left_over } else { 0 }))
        .collect()
}

fn hidden_columns(all: &[Column], shown: &[(usize, u16)], area: Rect, buffer: &mut Buffer) {
    let names = |columns: &[Column]| {
        let names: Vec<_> = columns.iter().map(|column| column.name.as_str()).collect();
        quiet(cut(&names.join(", "), usize::from(area.width / 2) - 5))
    };
    let first = shown.first().map_or(0, |(index, _)| *index);
    let last = shown.last().map_or(0, |(index, _)| index + 1);
    if let Some(before @ [_, ..]) = all.get(..first) {
        put(
            buffer,
            area,
            2,
            3,
            Line::from(vec![key("« "), names(before)]),
        );
    }
    if let Some(after @ [_, ..]) = all.get(last..) {
        let line = Line::from(vec![names(after), key(" »")]);
        put_right(buffer, area, 2, 3, line);
    }
}

struct ColumnPicture<'a> {
    board: &'a OpenBoard,
    column: &'a Column,
    cards: &'a [Card],
    index: usize,
    today: Date,
}

impl ColumnPicture<'_> {
    fn draw(&self, area: Rect, buffer: &mut Buffer) {
        let here = self.board.cursor().column == self.index;
        self.frame(here, area, buffer);
        let inside = Rect {
            x: area.x + 1,
            y: area.y + 1,
            width: area.width - 2,
            height: area.height - 2,
        };
        if self.cards.is_empty() {
            put(buffer, inside, 2, 0, quiet("empty"));
            return;
        }
        let selected = here.then(|| self.board.cursor().position);
        let cells = usize::from(inside.width) - 3;
        let cards: Vec<_> = (0..)
            .zip(self.cards)
            .map(|(place, card)| {
                let selected = selected == Some(place);
                card::rows(self.board, card, self.today, cells, selected)
            })
            .collect();
        let heights: Vec<_> = cards.iter().map(Vec::len).collect();
        let (from, to) = fitting(&heights, selected.unwrap_or(0), inside.height.into());
        let mut y = 0;
        for (place, rows) in cards.into_iter().enumerate().take(to).skip(from) {
            for row in rows {
                put_row(row, y, selected == Some(place), inside, buffer);
                y += 1;
            }
            y += 1;
        }
        let more = |count, word| quiet(format!(" {count} {word} "));
        if from > 0 {
            put(buffer, area, 2, area.height - 1, more(from, "above"));
        }
        if to < self.cards.len() {
            let text = more(self.cards.len() - to, "more").into();
            put_right(buffer, area, 2, area.height - 1, text);
        }
    }

    fn frame(&self, here: bool, area: Rect, buffer: &mut Buffer) {
        let border = if here { Role::Focus } else { Role::Quiet };
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(border.style())
            .render(area, buffer);
        let total = self.total(area.width < NARROW);
        let room = usize::from(area.width).saturating_sub(width(&total) + 8);
        let name = cut(self.column.name.as_str(), room);
        let group = self.column.statuses.first().map(|status| status.group);
        let style = match (here, group) {
            (true, _) | (false, None) => border.bold(),
            (false, Some(group)) => Role::of_group(group).bold(),
        };
        put(buffer, area, 2, 0, Span::styled(format!(" {name} "), style));
        put_right(buffer, area, 2, 0, quiet(format!(" {total} ")).into());
    }

    fn total(&self, short: bool) -> String {
        let total = self.board.total(self.index);
        let items = total.items;
        match (total.estimate, &self.board.board.estimate) {
            _ if short => items.to_string(),
            (None, _) | (_, Estimate::None) => items.to_string(),
            (Some(points), Estimate::Points(_)) => format!("{items}, {} pts", number(points)),
            (Some(hours), Estimate::Hours) => format!("{items}, {}h", number(hours)),
        }
    }
}

/// Which cards to show, from one up to another. The selected one always
/// fits, or at least its first lines do.
fn fitting(heights: &[usize], selected: usize, room: usize) -> (usize, usize) {
    let tall = |from: usize, to: usize| {
        let cards = heights.get(from..to).unwrap_or_default();
        cards.iter().map(|height| height + 1).sum::<usize>()
    };
    let end = selected + 1;
    // The empty line below the last card may fall off.
    let from = (0..selected)
        .find(|from| tall(*from, end) <= room + 1)
        .unwrap_or(selected);
    let to = (end..=heights.len())
        .rev()
        .find(|to| tall(from, *to) <= room + 1)
        .unwrap_or(end);
    (from, to)
}

fn put_row(row: Row, y: u16, selected: bool, area: Rect, buffer: &mut Buffer) {
    if y >= area.height {
        return;
    }
    if selected {
        let line = Rect {
            y: area.y + y,
            height: 1,
            ..area
        };
        buffer.set_style(line, Style::new().bg(UNDER_CURSOR));
        put(buffer, area, 0, y, Span::styled("▌", Role::Focus.style()));
    }
    let fits = row.left.width() + row.right.width() + 4 <= usize::from(area.width);
    put(buffer, area, 2, y, row.left);
    if fits {
        put_right(buffer, area, 1, y, row.right);
    }
}

#[cfg(test)]
mod tests {
    use rules::Item;

    use super::*;
    use crate::board::sample::{item, open};

    #[test]
    fn shows_as_many_columns_as_fit() {
        let count = |width, columns| visible(width, columns, 0).len();

        assert_eq!(count(60, 12), 3);
        assert_eq!(count(79, 12), 4);
        assert_eq!(count(109, 12), 5);
        assert_eq!(count(110, 12), 3);
        assert_eq!(count(160, 12), 5);
        assert_eq!(count(160, 3), 3);
        assert_eq!(count(60, 0), 0);
    }

    #[test]
    fn the_cursor_and_one_more_column_stay_in_sight() {
        let columns = |cursor| {
            let shown = visible(60, 6, cursor);
            shown.iter().map(|(index, _)| *index).collect::<Vec<_>>()
        };

        assert_eq!(columns(0), [0, 1, 2]);
        assert_eq!(columns(1), [0, 1, 2]);
        assert_eq!(columns(2), [1, 2, 3]);
        assert_eq!(columns(5), [3, 4, 5]);
    }

    #[test]
    fn columns_fill_the_whole_width() {
        for width in 60..200 {
            for cursor in 0..4 {
                let shown = visible(width, 4, cursor);
                let gaps = u16::try_from(shown.len()).unwrap() - 1;
                let used: u16 = shown.iter().map(|(_, width)| width).sum();
                assert_eq!(used + gaps, width);
                let least = if width >= WIDE { 29 } else { 19 };
                assert!(shown.iter().all(|(_, width)| *width >= least));
            }
        }
    }

    #[test]
    fn scrolls_only_as_far_as_needed() {
        let heights = [3, 3, 3, 3];

        assert_eq!(fitting(&heights, 0, 11), (0, 3));
        assert_eq!(fitting(&heights, 2, 11), (0, 3));
        assert_eq!(fitting(&heights, 2, 10), (1, 3));
        assert_eq!(fitting(&heights, 3, 11), (1, 4));
        assert_eq!(fitting(&heights, 1, 2), (1, 2));
        assert_eq!(fitting(&heights, 0, 100), (0, 4));
    }

    #[test]
    fn counts_blocked_items_that_are_not_done() {
        let blocked_in = |status| Item {
            blocked: true,
            ..item(status, status)
        };
        let board = open(vec![
            blocked_in("open"),
            blocked_in("doing"),
            blocked_in("done"),
            item("9", "open"),
        ]);

        assert_eq!(blocked(&board), 2);
    }
}
