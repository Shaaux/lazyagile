use jiff::civil::Date;
use ratatui::text::{Line, Span};
use rules::{Estimate, Item, ItemId};

use super::text::{cut, day_name, days_between, shorten_item_number, trimmed_number, width, wrap};
use super::{bold, quiet};
use crate::board::OpenBoard;
use crate::theme::{Role, icon, kind_icon, priority_icon};

const NARROW_CARD: usize = 20;

pub struct Row {
    pub left: Line<'static>,
    pub right: Line<'static>,
}

impl Row {
    fn left(left: impl Into<Line<'static>>) -> Self {
        Self {
            left: left.into(),
            right: Line::default(),
        }
    }
}

pub fn rows(board: &OpenBoard, id: &ItemId, today: Date, cells: usize, selected: bool) -> Vec<Row> {
    let Some(item) = board.shown(id) else {
        return Vec::new();
    };
    let done = board.is_done(&item);
    let right = match &item.parent {
        Some(parent) if item.is_subtask() => {
            quiet(shorten_item_number(parent.number.as_str(), cells)).into()
        }
        _ => estimate(board, &item),
    };
    let mut first = first_line(&item, done, cells);
    if done && !selected {
        let mut rows = beside_or_below(first, right, cells);
        rows.push(Row::left(quiet(cut(item.title.as_str(), cells))));
        return rows;
    }
    let blocked = blocked();
    let beside = item.blocked && first.width() + blocked.width() + right.width() + 3 <= cells;
    if beside {
        first.push_span("  ");
        first.push_span(blocked.clone());
    }
    let mut rows = beside_or_below(first, right, cells);
    rows.extend(title(&item, cells, selected).into_iter().map(Row::left));
    if item.blocked && !beside {
        rows.push(Row::left(blocked));
    }
    let details = [
        priority(&item).map(Line::from),
        due(&item, today, done).map(Line::from),
        subtasks(board, &item, cells),
    ];
    rows.extend(details.into_iter().flatten().map(Row::left));
    rows.push(last_line(board, &item, cells));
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

fn title(item: &Item, cells: usize, selected: bool) -> Vec<Span<'static>> {
    let mut lines = wrap(item.title.as_str(), cells);
    if cells < NARROW_CARD && !selected {
        let rest = lines.split_off(lines.len().min(1)).join(" ");
        if !rest.is_empty() {
            lines.push(cut(&rest, cells));
        }
    }
    let style = |line| {
        if selected {
            bold(line)
        } else {
            Span::raw(line)
        }
    };
    lines.into_iter().map(style).collect()
}

pub(super) fn priority(item: &Item) -> Option<Span<'static>> {
    let name = item.priority.as_ref()?.name.as_str();
    let (icon, role) = priority_icon(name)?;
    Some(Span::styled(format!("{icon} {name}"), role.style()))
}

fn due(item: &Item, today: Date, done: bool) -> Option<Span<'static>> {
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

fn subtasks(board: &OpenBoard, item: &Item, cells: usize) -> Option<Line<'static>> {
    let (done, all) = board.count_done_subtasks(item);
    let what = if cells < NARROW_CARD {
        "done"
    } else {
        "subtasks"
    };
    (all > 0).then(|| {
        Line::from(vec![
            Span::styled(format!("{} ", icon::SUBTASKS), Role::Done.style()),
            quiet(format!("{done} of {all} {what}")),
        ])
    })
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
    use rules::Text;

    use super::*;
    use crate::board::sample::{item, open, subtask};

    fn shown(item: Item, cells: usize, selected: bool) -> Vec<String> {
        let id = item.id.clone();
        let board = open(vec![item, subtask("8", "1", "done")]);
        let rows = rows(&board, &id, Date::constant(2026, 12, 24), cells, selected);
        let line = |row: Row| format!("{}|{}", row.left, row.right);
        rows.into_iter().map(line).collect()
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
    fn a_subtask_names_its_item_also_right_below_it() {
        let board = open(vec![item("1", "doing"), subtask("8", "1", "doing")]);
        let below_its_item = &board.cards()[1][1];
        let today = Date::constant(2026, 12, 24);

        let rows = rows(&board, below_its_item, today, 40, false);

        assert_eq!(rows[0].right.to_string(), "LA-1");
    }

    #[test]
    fn an_item_of_an_epic_shows_its_estimate() {
        let of_an_epic = Item {
            parent: subtask("8", "90", "open").parent,
            estimate: Some(3.0),
            ..titled("Title")
        };

        assert!(shown(of_an_epic, 40, false)[0].ends_with("|3"));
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
        assert_eq!(title(19, false), "one two three four| five six|");
    }

    #[test]
    fn a_wide_card_never_cuts_its_title() {
        let long = "one two three four five six seven eight nine ten eleven twelve";
        let rows = |cells| shown(titled(long), cells, false).len();

        assert_eq!(rows(20), 6);
        assert_eq!(rows(19), 4);
    }

    #[test]
    fn names_the_subtasks_if_there_is_room() {
        let item = Item {
            subtasks: vec![ItemId::new("8")],
            ..titled("Title")
        };
        let has = |cells, text: &str| {
            let rows = shown(item.clone(), cells, false);
            rows.iter().any(|row| row.contains(text))
        };

        assert!(has(20, "1 of 1 subtasks"));
        assert!(has(19, "1 of 1 done"));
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
}
