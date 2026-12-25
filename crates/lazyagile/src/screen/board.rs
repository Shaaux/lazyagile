use jiff::ZonedDateTime;
use jiff::civil::Date;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Widget};
use rules::{Column, Estimate, Sprint};

use super::card::{self, CardContext, Row};
use super::text::{cut, day_name, days_between, trimmed_number, width};
use super::{WIDE_WINDOW, bold, highlight, key, put, put_right, quiet};
use crate::board::{Card, Loading, OpenBoard};
use crate::state::State;
use crate::theme::{Role, icon};

const HEADER_HEIGHT: u16 = 4;
const MIN_WIDTH_FOR_POINTS: u16 = 24;

pub fn draw(state: &State, board: &OpenBoard, area: Rect, buffer: &mut Buffer) {
    let today = state.now.time.date();
    head(board, &state.now.time, area, buffer);
    if board.board.sprints.is_some() && board.board.running_sprint().is_none() {
        no_sprint(area, buffer);
        return;
    }
    let all = &board.board.columns;
    let shown = visible_columns(area.width, all.len(), board.cursor().column);
    hidden_columns(all, &shown, area, buffer);
    let below = Rect {
        y: area.y + HEADER_HEIGHT,
        height: area.height - HEADER_HEIGHT,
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
    let text = match board.loading() {
        Loading::Done => String::new(),
        Loading::Order => "Loading the board".into(),
        Loading::Items(1) => "Loading the board, 1 item to go".into(),
        Loading::Items(many) => format!("Loading the board, {many} items to go"),
    };
    put(buffer, area, 2, 2, quiet(text));
    let blocked = board.count_blocked();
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
    match days_between(today, end) {
        ..0 => format!("should have ended {}", day_name(end, today)),
        0..=1 => format!("ends {}", day_name(end, today)),
        left => format!("{left} days left, ends {}", day_name(end, today)),
    }
}

fn no_sprint(area: Rect, buffer: &mut Buffer) {
    let text = "Start one in Jira, and it appears here within 15 seconds.";
    put(buffer, area, 2, 3, quiet(text));
}

fn visible_columns(width: u16, columns: usize, cursor: usize) -> Vec<(usize, u16)> {
    let least = if width >= WIDE_WINDOW { 29 } else { 19 };
    let fits = usize::from((width + 1) / (least + 1)).clamp(1, columns.max(1));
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
            if self.board.loading() == Loading::Done {
                put(buffer, inside, 2, 0, quiet("empty"));
            }
            return;
        }
        let context = CardContext {
            board: self.board,
            today: self.today,
            cells: usize::from(inside.width) - 3,
        };
        let cursor = self.board.cursor().item.as_ref().filter(|_| here);
        let under_cursor = |card: &Card| card.items().any(|item| Some(item) == cursor);
        let selected = self.cards.iter().position(under_cursor).unwrap_or(0);
        let draw = |card| card::draw(&context, card, cursor);
        let height = |place: usize| {
            let card = self.cards.get(place);
            card.map_or(0, |card| draw(card).rows.len())
        };
        let room = usize::from(inside.height);
        let (from, to) = cards_in_view(self.cards.len(), selected, room, height);
        let mut y = 0;
        for card in self.cards.iter().take(to).skip(from) {
            let height = usize::from(inside.height.saturating_sub(y));
            let picture = draw(card).scroll_to_cursor(height, &context);
            for (place, row) in picture.rows.into_iter().enumerate() {
                let selected = picture.under_cursor.contains(&place);
                put_row(row, y, selected, inside, buffer);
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
        let total = self.total(area.width < MIN_WIDTH_FOR_POINTS);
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
        let total = self.board.column_total(self.index);
        let items = total.items;
        match (total.estimate, &self.board.board.estimate) {
            _ if short => items.to_string(),
            (None, _) | (_, Estimate::None) => items.to_string(),
            (Some(points), Estimate::Points(_)) => {
                format!("{items}, {} pts", trimmed_number(points))
            }
            (Some(hours), Estimate::Hours) => format!("{items}, {}h", trimmed_number(hours)),
        }
    }
}

/// Which cards to show, from one up to another. The selected one always
/// fits, or is the only one. Only the cards close to it are
/// measured, because there can be thousands.
fn cards_in_view(
    count: usize,
    selected: usize,
    room: usize,
    height: impl Fn(usize) -> usize,
) -> (usize, usize) {
    // The empty line below the last card may fall off.
    let mut left = (room + 1).saturating_sub(height(selected) + 1);
    let mut fits = |place: &usize| {
        let rest = left.checked_sub(height(*place) + 1);
        left = rest.unwrap_or(left);
        rest.is_some()
    };
    let above = (0..selected).rev().take_while(&mut fits).count();
    let below = (selected + 1..count).take_while(&mut fits).count();
    (selected - above, selected + 1 + below)
}

fn put_row(row: Row, y: u16, selected: bool, area: Rect, buffer: &mut Buffer) {
    put(buffer, area, 2, y, row.left);
    put_right(buffer, area, 1, y, row.right);
    if selected {
        put(buffer, area, 0, y, Span::styled("▌", Role::Focus.style()));
        highlight(buffer, area, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_as_many_columns_as_fit() {
        let count = |width, columns| visible_columns(width, columns, 0).len();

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
            let shown = visible_columns(60, 6, cursor);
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
                let shown = visible_columns(width, 4, cursor);
                let gaps = u16::try_from(shown.len()).unwrap() - 1;
                let used: u16 = shown.iter().map(|(_, width)| width).sum();
                assert_eq!(used + gaps, width);
                let least = if width >= WIDE_WINDOW { 29 } else { 19 };
                assert!(shown.iter().all(|(_, width)| *width >= least));
            }
        }
    }

    #[test]
    fn scrolls_only_as_far_as_needed() {
        let cards_in_view = |selected, room| cards_in_view(4, selected, room, |_| 3);

        assert_eq!(cards_in_view(0, 11), (0, 3));
        assert_eq!(cards_in_view(2, 11), (0, 3));
        assert_eq!(cards_in_view(2, 10), (1, 3));
        assert_eq!(cards_in_view(3, 11), (1, 4));
        assert_eq!(cards_in_view(1, 2), (1, 2));
        assert_eq!(cards_in_view(0, 100), (0, 4));
    }

    #[test]
    fn a_tall_card_above_leaves_the_room_to_the_card_below() {
        let heights = [5, 3, 2];

        assert_eq!(
            super::cards_in_view(3, 1, 8, |place| heights[place]),
            (1, 3)
        );
    }
}
