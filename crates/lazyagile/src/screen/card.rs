use std::ops::Range;

use jiff::civil::Date;
use ratatui::text::{Line, Span};
use rules::{Estimate, Item, ItemId};

use super::text::{cut, day_name, days_between, shorten_item_number, trimmed_number, width, wrap};
use super::{bold, quiet, subtask};
use crate::board::{Card, OpenBoard};
use crate::theme::{Role, icon, kind_icon, priority_icon};

const NARROW_CARD: usize = 19;
const SUBTASKS_WITHOUT_CURSOR: usize = 4;

pub struct CardContext<'a> {
    pub board: &'a OpenBoard,
    pub today: Date,
    pub cells: usize,
}

impl CardContext<'_> {
    fn is_narrow(&self) -> bool {
        self.cells < NARROW_CARD
    }
}

pub struct Row {
    pub left: Line<'static>,
    pub right: Line<'static>,
}

impl Row {
    pub fn left(left: impl Into<Line<'static>>) -> Self {
        Self {
            left: left.into(),
            right: Line::default(),
        }
    }
}

#[derive(Default)]
pub struct Picture {
    pub rows: Vec<Row>,
    pub under_cursor: Range<usize>,
    starts_of_subtasks: Vec<usize>,
    left_out: usize,
}

pub fn draw(context: &CardContext, card: &Card, cursor: Option<&ItemId>) -> Picture {
    let Some(item) = context.board.shown(&card.item) else {
        return Picture::default();
    };
    let on_item = cursor == Some(&card.item);
    let on_subtask = card.subtasks.iter().any(|id| cursor == Some(id));
    let subtasks = card
        .subtasks
        .iter()
        .filter_map(|id| context.board.shown(id));
    let subtasks: Vec<_> = subtasks.collect();
    let listed = listed_subtasks(context, &subtasks, on_item || on_subtask);
    let count = listed.is_empty().then(|| count_of_subtasks(context, &item));
    let in_full = on_item || (on_subtask && !context.is_narrow());
    let mut picture = Picture {
        rows: rows_of_item(context, &item, count.flatten(), in_full),
        ..Picture::default()
    };
    if on_item {
        picture.under_cursor = 0..picture.rows.len();
    }
    for subtask in &listed {
        let start = picture.rows.len();
        picture.starts_of_subtasks.push(start);
        if cursor == Some(&subtask.id) {
            picture.rows.extend(subtask::in_full(context, subtask));
            picture.under_cursor = start..picture.rows.len();
        } else {
            picture.rows.push(subtask::in_one_line(context, subtask));
        }
    }
    if !listed.is_empty() && listed.len() < subtasks.len() {
        picture.left_out = subtasks.len() - listed.len();
        picture.rows.push(more_subtasks(context, picture.left_out));
    }
    picture
}

impl Picture {
    pub fn scroll_to_cursor(mut self, height: usize, context: &CardContext) -> Self {
        if self.rows.len() <= height {
            return self;
        }
        let last = height.saturating_sub(1);
        let Range { start, end } = self.under_cursor;
        let above = start.min(end.saturating_sub(last));
        self.rows.drain(..above);
        self.under_cursor = start - above..end - above;
        let starts = self.starts_of_subtasks.iter();
        let below = starts.filter(|start| **start >= above + last).count() + self.left_out;
        if self.rows.len() > height && below > 0 {
            self.rows.truncate(last);
            self.rows.push(more_subtasks(context, below));
            self.under_cursor.end = self.under_cursor.end.min(last);
        }
        self.rows.truncate(height);
        self
    }
}

fn listed_subtasks<'a>(
    context: &CardContext,
    subtasks: &'a [Item],
    cursor_inside: bool,
) -> Vec<&'a Item> {
    if cursor_inside {
        subtasks.iter().collect()
    } else if context.is_narrow() {
        Vec::new()
    } else {
        prefer_open_ones(context.board, subtasks, SUBTASKS_WITHOUT_CURSOR)
    }
}

fn prefer_open_ones<'a>(board: &OpenBoard, subtasks: &'a [Item], count: usize) -> Vec<&'a Item> {
    let mut places: Vec<_> = subtasks.iter().enumerate().collect();
    places.sort_by_key(|(_, subtask)| board.is_done(subtask));
    places.truncate(count);
    places.sort_by_key(|(place, _)| *place);
    places.into_iter().map(|(_, subtask)| subtask).collect()
}

fn more_subtasks(context: &CardContext, count: usize) -> Row {
    let text = match count {
        _ if context.is_narrow() => format!("  {count} more"),
        1 => "  1 more subtask".into(),
        _ => format!("  {count} more subtasks"),
    };
    Row::left(quiet(text))
}

fn rows_of_item(
    context: &CardContext,
    item: &Item,
    count_of_subtasks: Option<Line<'static>>,
    in_full: bool,
) -> Vec<Row> {
    let CardContext {
        board,
        today,
        cells,
    } = *context;
    let done = board.is_done(item);
    let right = match &item.parent {
        Some(parent) if item.is_subtask() => {
            quiet(shorten_item_number(parent.number.as_str(), cells)).into()
        }
        _ => estimate(board, item),
    };
    let mut first = first_line(item, done, cells);
    if done && !in_full {
        let mut rows = beside_or_below(first, right, cells);
        rows.push(Row::left(quiet(cut(item.title.as_str(), cells))));
        rows.extend(count_of_subtasks.map(Row::left));
        return rows;
    }
    let blocked = blocked();
    let beside = item.blocked && first.width() + blocked.width() + right.width() + 3 <= cells;
    if beside {
        first.push_span("  ");
        first.push_span(blocked.clone());
    }
    let mut rows = beside_or_below(first, right, cells);
    rows.extend(title(item, context, in_full).into_iter().map(Row::left));
    if item.blocked && !beside {
        rows.push(Row::left(blocked));
    }
    let details = [
        priority(item).map(Line::from),
        due(item, today, done).map(Line::from),
        count_of_subtasks,
    ];
    rows.extend(details.into_iter().flatten().map(Row::left));
    rows.push(last_line(board, item, cells));
    rows
}

pub(super) fn blocked() -> Span<'static> {
    Span::styled(format!("{} blocked", icon::BLOCKED), Role::Blocked.style())
}

fn beside_or_below(left: Line<'static>, right: Line<'static>, cells: usize) -> Vec<Row> {
    if right.width() == 0 || left.width() + right.width() < cells {
        vec![Row { left, right }]
    } else {
        vec![Row::left(left), Row::left(right)]
    }
}

fn first_line(item: &Item, done: bool, cells: usize) -> Line<'static> {
    let (kind, role) = kind_icon(&item.kind);
    let finished = done && !item.is_subtask();
    let icon = if finished { icon::DONE } else { kind };
    let role = if done { Role::Done } else { role };
    let number = shorten_item_number(item.number.as_str(), cells - 2);
    Line::from(vec![
        Span::styled(format!("{icon} "), role.style()),
        quiet(number),
    ])
}

pub(super) fn estimate(board: &OpenBoard, item: &Item) -> Line<'static> {
    let Some(value) = item.estimate else {
        return Line::default();
    };
    match board.board.estimate {
        Estimate::None => Line::default(),
        Estimate::Points(_) => bold(trimmed_number(value)).into(),
        Estimate::Hours => bold(format!("{}h", trimmed_number(value))).into(),
    }
}

fn title(item: &Item, context: &CardContext, in_full: bool) -> Vec<Span<'static>> {
    let cells = context.cells;
    let mut lines = wrap(item.title.as_str(), cells);
    if context.is_narrow() && !in_full {
        let rest = lines.split_off(lines.len().min(1)).join(" ");
        if !rest.is_empty() {
            lines.push(cut(&rest, cells));
        }
    }
    let style = |line| {
        if in_full { bold(line) } else { Span::raw(line) }
    };
    lines.into_iter().map(style).collect()
}

pub(super) fn priority(item: &Item) -> Option<Span<'static>> {
    let name = item.priority.as_ref()?.name.as_str();
    let (icon, role) = priority_icon(name)?;
    Some(Span::styled(format!("{icon} {name}"), role.style()))
}

pub(super) fn due(item: &Item, today: Date, done: bool) -> Option<Span<'static>> {
    let due = item.due.filter(|_| !done)?;
    let text = format!("{} due {}", icon::DUE, day_name(due, today));
    Some(Span::styled(text, urgency(due, today).style()))
}

pub(super) fn urgency(due: Date, today: Date) -> Role {
    match days_between(today, due) {
        ..0 => Role::Blocked,
        0..=3 => Role::Review,
        _ => Role::Quiet,
    }
}

fn count_of_subtasks(context: &CardContext, item: &Item) -> Option<Line<'static>> {
    let (done, all) = context.board.count_done_subtasks(item);
    if all == 0 || (done == all && context.board.is_done(item)) {
        return None;
    }
    let what = if context.is_narrow() {
        "done"
    } else {
        "subtasks"
    };
    Some(Line::from(vec![
        Span::styled(format!("{} ", icon::SUBTASKS), Role::Done.style()),
        quiet(format!("{done} of {all} {what}")),
    ]))
}

pub(super) fn status_name<'a>(board: &'a OpenBoard, item: &Item) -> &'a str {
    let status = board.board.status(&item.status);
    status.map_or("…", |status| status.name.as_str())
}

pub(super) fn status_role(board: &OpenBoard, item: &Item) -> Role {
    let status = board.board.status(&item.status);
    status.map_or(Role::Quiet, |status| Role::of_group(status.group))
}

pub(super) fn who_has_it<'a>(board: &OpenBoard, item: &'a Item) -> &'a str {
    match &item.person {
        None => "nobody yet",
        Some(person) if person.id == board.me.id => "you",
        Some(person) => person.name.as_str(),
    }
}

fn last_line(board: &OpenBoard, item: &Item, cells: usize) -> Row {
    let comments = match item.comments {
        0 => String::new(),
        count => format!("{} {count}", icon::COMMENTS),
    };
    let who = who_has_it(board, item);
    let room = cells.saturating_sub(width(&comments) + 1);
    Row {
        left: quiet(cut(who, room)).into(),
        right: quiet(comments).into(),
    }
}

#[cfg(test)]
mod tests {
    use rules::{ItemId, Text};

    use super::*;
    use crate::board::sample::{item, open, subtask};

    fn draw_in(board: &OpenBoard, cells: usize, cursor: Option<&str>) -> Picture {
        let cards = board.cards();
        let mut cards = cards.iter().flatten();
        let card = cards.find(|card| card.item.as_str() == "1").unwrap();
        draw(
            &context(board, cells),
            card,
            cursor.map(ItemId::new).as_ref(),
        )
    }

    fn context(board: &OpenBoard, cells: usize) -> CardContext<'_> {
        CardContext {
            board,
            today: Date::constant(2026, 12, 24),
            cells,
        }
    }

    fn text(rows: &[Row]) -> Vec<String> {
        let line = |row: &Row| format!("{}|{}", row.left, row.right);
        rows.iter().map(line).collect()
    }

    fn shown(item: Item, cells: usize, selected: bool) -> Vec<String> {
        let board = open(vec![item]);
        text(&draw_in(&board, cells, selected.then_some("1")).rows)
    }

    fn with_subtasks(statuses: &[&str]) -> OpenBoard {
        let ids: Vec<_> = (2..)
            .take(statuses.len())
            .map(|id| id.to_string())
            .collect();
        let parent = Item {
            subtasks: ids.iter().map(ItemId::new).collect(),
            ..titled("Title")
        };
        let subtasks = ids.iter().zip(statuses);
        let subtasks = subtasks.map(|(id, status)| subtask(id, "1", status));
        open([parent].into_iter().chain(subtasks).collect())
    }

    fn below_the_item(picture: &Picture) -> Vec<String> {
        let without_icon = |row: &Row| row.left.to_string().chars().skip(2).collect();
        let first = picture.rows.iter().position(|row| {
            let text = row.left.to_string();
            text.contains("nobody yet")
        });
        picture.rows[first.unwrap() + 1..]
            .iter()
            .map(without_icon)
            .collect()
    }

    fn titled(title: &str) -> Item {
        Item {
            title: Text::clean(title),
            ..item("1", "open")
        }
    }

    #[test]
    fn blocked_stands_on_the_first_line_if_it_fits() {
        let blocked = Item {
            blocked: true,
            estimate: Some(3.0),
            ..titled("Title")
        };
        let first = |cells| shown(blocked.clone(), cells, false).remove(0);
        let all = first(40);
        assert!(all.contains("blocked") && all.ends_with("|3"), "{all}");

        // One cell stays empty before the estimate.
        assert_eq!(first(width(&all)), all);
        assert!(!first(width(&all) - 1).contains("blocked"));
    }

    #[test]
    fn an_item_of_an_epic_shows_its_estimate() {
        let of_an_epic = Item {
            parent: subtask("8", "90", "open").parent,
            estimate: Some(3.0),
            ..titled("Title")
        };

        assert!(shown(of_an_epic, 34, false)[0].ends_with("|3"));
    }

    #[test]
    fn a_long_title_is_cut_on_a_narrow_card() {
        let title = |cells, selected| {
            let rows = shown(titled("one two three four five six"), cells, selected);
            rows[1..rows.len() - 1].join(" ")
        };

        assert_eq!(title(10, false), "one two| three fou…|");
        assert_eq!(title(10, true), "one two| three four| five six|");
        assert_eq!(title(20, false), "one two three four| five six|");
        assert_eq!(title(18, false), "one two three four| five six|");
    }

    #[test]
    fn a_wide_card_never_cuts_its_title() {
        let long = "one two three four five six seven eight nine ten eleven twelve";
        let rows = |cells| shown(titled(long), cells, false).len();

        assert_eq!(rows(19), 6);
        assert_eq!(rows(18), 4);
    }

    #[test]
    fn names_the_subtasks_if_there_is_room() {
        let mut board = with_subtasks(&["done"]);
        board.show_subtasks(false);
        let has = |cells, expected: &str| {
            let rows = text(&draw_in(&board, cells, None).rows);
            rows.iter().any(|row| row.contains(expected))
        };

        assert!(has(19, "1 of 1 subtasks"));
        assert!(has(18, "1 of 1 done"));
    }

    #[test]
    fn a_long_name_leaves_room_for_the_comments() {
        let item = Item {
            person: Some(crate::board::sample::person("a", "A very long name")),
            comments: 12,
            ..titled("Title")
        };
        let last = shown(item, 14, false).pop().unwrap();

        assert_eq!(width(&last), 14, "{last}");
        assert!(last.contains("…|"));
    }

    #[test]
    fn a_card_without_the_cursor_lists_four_subtasks_and_prefers_open_ones() {
        let board = with_subtasks(&["done", "open", "done", "doing", "open", "done"]);

        assert_eq!(
            below_the_item(&draw_in(&board, 34, None)),
            ["Item 2", "Item 3", "Item 5", "Item 6", "2 more subtasks"]
        );
        let four = with_subtasks(&["done"; 4]);
        assert_eq!(below_the_item(&draw_in(&four, 34, None)).len(), 4);
        let five = with_subtasks(&["open"; 5]);
        let rows = below_the_item(&draw_in(&five, 34, None));
        assert_eq!(rows.last().unwrap(), "1 more subtask");
    }

    #[test]
    fn a_card_with_the_cursor_in_it_lists_all_subtasks() {
        let board = with_subtasks(&["open"; 6]);

        let on_item = draw_in(&board, 34, Some("1"));
        assert_eq!(below_the_item(&on_item).len(), 6);
        assert_eq!(on_item.under_cursor, 0..3);
        let on_subtask = draw_in(&board, 34, Some("3"));
        assert_eq!(on_subtask.under_cursor, 4..6);
        let expected = ["Item 2", "Item 3", "LA-3  nobody yet", "Item 4"];
        let rows = on_subtask.rows[3..7].iter();
        let rows: Vec<_> = rows.map(|row| row.left.to_string()).collect();
        for (row, expected) in rows.iter().zip(expected) {
            assert!(row.ends_with(expected), "{row}");
        }
    }

    #[test]
    fn a_narrow_card_without_the_cursor_only_counts_its_subtasks() {
        let board = with_subtasks(&["open", "done"]);
        let rows = |cells, cursor| text(&draw_in(&board, cells, cursor).rows).join("\n");

        assert!(rows(18, None).contains("1 of 2 done"));
        assert!(!rows(18, None).contains("Item 2"));
        assert!(rows(18, Some("2")).contains("Item 3"));
        assert!(!rows(18, Some("2")).contains("1 of 2"));
        assert!(rows(19, None).contains("Item 2"));
    }

    #[test]
    fn a_done_card_counts_subtasks_only_if_one_is_open() {
        let counts = |statuses: &[&str]| {
            let mut board = with_subtasks(statuses);
            let parent = board.shown(&ItemId::new("1")).unwrap();
            let done = Item {
                status: rules::StatusId::new("done"),
                ..parent
            };
            board.items_loaded(&[ItemId::new("1")], vec![done]);
            board.show_subtasks(false);
            let text = |cursor| text(&draw_in(&board, 34, cursor).rows).join("\n");
            [None, Some("1")].map(|cursor| text(cursor).contains("subtasks"))
        };

        assert_eq!(counts(&["open", "done"]), [true, true]);
        assert_eq!(counts(&["done", "done"]), [false, false]);
    }

    #[test]
    fn a_tall_card_scrolls_along_with_the_cursor() {
        let board = with_subtasks(&["open"; 6]);
        let cut = |cursor: &str, height| {
            let picture = draw_in(&board, 34, Some(cursor));
            let picture = picture.scroll_to_cursor(height, &context(&board, 34));
            assert!(picture.rows.len() <= height);
            let rows = picture.rows.iter().map(|row| row.left.to_string());
            (rows.collect::<Vec<_>>(), picture.under_cursor)
        };
        let ends = |rows: &[String], first: &str, last: &str| {
            assert!(rows.first().unwrap().ends_with(first), "{rows:?}");
            assert!(rows.last().unwrap().ends_with(last), "{rows:?}");
        };

        let (rows, under_cursor) = cut("1", 5);
        ends(&rows, "LA-1", "5 more subtasks");
        assert_eq!((rows.len(), under_cursor), (5, 0..3));
        let (rows, under_cursor) = cut("4", 5);
        ends(&rows, "Item 2", "3 more subtasks");
        assert_eq!(under_cursor, 2..4);
        let (rows, _) = cut("6", 5);
        ends(&rows, "Item 4", "Item 7");
        let (rows, under_cursor) = cut("7", 5);
        ends(&rows, "Item 5", "LA-7  nobody yet");
        assert_eq!(under_cursor, 2..4);
        let (rows, _) = cut("1", 9);
        ends(&rows, "LA-1", "Item 7");
        let (rows, under_cursor) = cut("1", 2);
        ends(&rows, "LA-1", "6 more subtasks");
        assert_eq!(under_cursor, 0..1);
    }

    #[test]
    fn a_cut_card_without_the_cursor_also_counts_what_it_left_out() {
        let board = with_subtasks(&["open"; 6]);
        let last = |cells, cursor| {
            let picture = draw_in(&board, cells, cursor);
            let mut picture = picture.scroll_to_cursor(5, &context(&board, cells));
            picture.rows.pop().unwrap().left.to_string()
        };

        assert_eq!(last(34, None), "  5 more subtasks");
        assert_eq!(last(18, Some("1")), "  5 more");
    }

    #[test]
    fn a_tall_item_without_subtasks_is_cut() {
        let board = open(vec![titled("one two three four")]);
        let picture = draw_in(&board, 5, Some("1")).scroll_to_cursor(3, &context(&board, 5));

        assert_eq!(text(&picture.rows)[1..], ["one|", "two|"]);
    }
}
