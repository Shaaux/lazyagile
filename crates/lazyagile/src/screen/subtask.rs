use ratatui::text::{Line, Span};
use rules::Item;

use super::card::{self, CardContext, Row};
use super::text::{cut, days_between, shorten_item_number, width, wrap};
use super::{bold, quiet};
use crate::theme::{Role, icon};

const LEAST_CELLS_FOR_STATUS: usize = 24;
const LEAST_CELLS_FOR_LONG_STATUS: usize = 11;
const ICON_CELLS: usize = 2;

pub fn in_one_line(context: &CardContext, subtask: &Item) -> Row {
    let right = beside_title(context, subtask);
    let title = cut(subtask.title.as_str(), room_for_title(context, &right));
    let title = if context.board.is_done(subtask) {
        quiet(title)
    } else {
        title.into()
    };
    Row {
        left: Line::from(vec![mark(context, subtask), title]),
        right,
    }
}

pub fn in_full(context: &CardContext, subtask: &Item) -> Vec<Row> {
    let below = context.cells - ICON_CELLS;
    let right = beside_title(context, subtask);
    let room = room_for_title(context, &right);
    let mut title = wrap_with_shorter_start(subtask.title.as_str(), room, below).into_iter();
    let first = bold(title.next().unwrap_or_default());
    let mut rows = vec![Row {
        left: Line::from(vec![mark(context, subtask), first]),
        right,
    }];
    let status = (!status_fits(context)).then(|| short_status(context, subtask));
    let facts = status.into_iter().chain(facts(context, subtask));
    let indented = |span: Span| {
        let fitting = Span::styled(cut(&span.content, below), span.style);
        Row::left(Line::from(vec![" ".repeat(ICON_CELLS).into(), fitting]))
    };
    rows.extend(title.map(bold).chain(facts).map(indented));
    rows
}

fn status_fits(context: &CardContext) -> bool {
    context.cells >= LEAST_CELLS_FOR_STATUS
}

fn beside_title(context: &CardContext, subtask: &Item) -> Line<'static> {
    if !status_fits(context) {
        return Line::default();
    }
    let status = short_status(context, subtask);
    due_soon(context, subtask)
        .into_iter()
        .chain([status])
        .collect()
}

fn room_for_title(context: &CardContext, right: &Line) -> usize {
    context.cells.saturating_sub(ICON_CELLS + 1 + right.width())
}

fn facts(context: &CardContext, subtask: &Item) -> Vec<Span<'static>> {
    let done = context.board.is_done(subtask);
    let cells = context.cells - ICON_CELLS;
    let number = shorten_item_number(subtask.number.as_str(), cells);
    let who = card::who_has_it(context.board, subtask);
    let together = format!("{number}  {who}");
    let mut facts = if width(&together) <= cells {
        vec![quiet(together)]
    } else {
        vec![quiet(number), quiet(who.to_owned())]
    };
    facts.extend(card::due(subtask, context.today, done));
    facts.extend((subtask.blocked && !done).then(card::blocked));
    facts
}

fn short_status(context: &CardContext, subtask: &Item) -> Span<'static> {
    let name = card::status_name(context.board, subtask);
    let room = (context.cells * 2 / 5).max(LEAST_CELLS_FOR_LONG_STATUS);
    let role = card::status_role(context.board, subtask);
    let role = if role == Role::Text {
        Role::Quiet
    } else {
        role
    };
    Span::styled(cut(name, room), role.style())
}

fn due_soon(context: &CardContext, subtask: &Item) -> Option<Span<'static>> {
    let due = subtask.due.filter(|_| !context.board.is_done(subtask))?;
    let role = card::urgency(due, context.today);
    (days_between(context.today, due) <= 1)
        .then(|| Span::styled(format!("{} ", icon::DUE), role.style()))
}

fn mark(context: &CardContext, subtask: &Item) -> Span<'static> {
    let role_of_status = card::status_role(context.board, subtask);
    let has_color = !matches!(role_of_status, Role::Text | Role::Quiet);
    let (icon, role) = if context.board.is_done(subtask) {
        (icon::DONE, Role::Done)
    } else if subtask.blocked {
        (icon::BLOCKED, Role::Blocked)
    } else if has_color && !status_fits(context) {
        (icon::SUBTASK, role_of_status)
    } else {
        (icon::SUBTASK, Role::Focus)
    };
    Span::styled(format!("{icon} "), role.style())
}

fn wrap_with_shorter_start(text: &str, first: usize, others: usize) -> Vec<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let start = wrap(&text, first).into_iter().next().unwrap_or_default();
    let rest = wrap(text.strip_prefix(&start).unwrap_or_default(), others);
    [start].into_iter().chain(rest).collect()
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use rules::{StatusId, Text};

    use super::*;
    use crate::board::OpenBoard;
    use crate::board::sample::{item, open, person, subtask};

    fn context(board: &OpenBoard, cells: usize) -> CardContext<'_> {
        CardContext {
            board,
            today: Date::constant(2026, 12, 24),
            cells,
        }
    }

    fn text(row: &Row) -> String {
        format!("{}|{}", row.left, row.right)
    }

    fn one_line(subtask: &Item, cells: usize) -> String {
        let board = open(vec![item("1", "doing"), subtask.clone()]);
        text(&in_one_line(&context(&board, cells), subtask))
    }

    fn lines_in_full(subtask: &Item, cells: usize) -> Vec<String> {
        let board = open(vec![item("1", "doing"), subtask.clone()]);
        let rows = in_full(&context(&board, cells), subtask);
        rows.iter().map(text).collect()
    }

    fn titled(title: &str) -> Item {
        Item {
            title: Text::clean(title),
            ..subtask("2", "1", "doing")
        }
    }

    const ICON: &str = icon::SUBTASK;

    #[test]
    fn is_one_line_with_title_and_status() {
        let subtask = titled("Validate the token first");

        assert_eq!(
            one_line(&subtask, 34),
            format!("{ICON} Validate the token…|In progress")
        );
        assert_eq!(
            one_line(&subtask, 24),
            format!("{ICON} Validate…|In progress")
        );
        assert_eq!(
            one_line(&subtask, 23),
            format!("{ICON} Validate the token…|")
        );
    }

    #[test]
    fn a_long_status_is_cut_so_that_the_title_keeps_its_room() {
        let mut board = open(vec![item("1", "doing")]);
        let name = "Waiting for another company";
        board.board.columns[1].statuses[0].name = Text::clean(name);
        let status = |cells| {
            in_one_line(&context(&board, cells), &titled("Title"))
                .right
                .to_string()
        };

        assert_eq!(status(24), "Waiting fo…");
        assert_eq!(status(40), "Waiting for ano…");
    }

    #[test]
    fn a_status_without_a_column_is_named_as_well() {
        let elsewhere = Item {
            status: StatusId::new("canceled"),
            ..titled("Title")
        };

        let done = icon::DONE;
        assert_eq!(one_line(&elsewhere, 34), format!("{done} Title|Canceled"));
    }

    #[test]
    fn under_the_cursor_it_shows_everything() {
        let full = Item {
            blocked: true,
            due: "2026-12-25".parse().ok(),
            person: Some(person("mira", "Mira")),
            ..titled("Show who  sent the invite to the team")
        };
        let (due, blocked) = (icon::DUE, icon::BLOCKED);

        assert_eq!(
            lines_in_full(&full, 34),
            [
                format!("{blocked} Show who sent the|{due} In progress"),
                "  invite to the team|".into(),
                "  LA-2  Mira|".into(),
                format!("  {due} due tomorrow|"),
                format!("  {blocked} blocked|"),
            ]
        );
        assert_eq!(
            lines_in_full(&full, 23),
            [
                format!("{blocked} Show who sent the|"),
                "  invite to the team|".into(),
                "  In progress|".into(),
                "  LA-2  Mira|".into(),
                format!("  {due} due tomorrow|"),
                format!("  {blocked} blocked|"),
            ]
        );
    }

    #[test]
    fn a_line_that_is_too_long_ends_with_dots() {
        let due_tomorrow = Item {
            due: "2026-12-25".parse().ok(),
            person: Some(person("long", "A very long name")),
            ..titled("Title")
        };

        for row in lines_in_full(&due_tomorrow, 14).iter().skip(3) {
            assert!(row.ends_with("…|"), "{row}");
            assert_eq!(width(row), 15, "{row}");
        }
    }

    #[test]
    fn a_long_number_keeps_its_digits_and_the_person_goes_below() {
        let long = Item {
            number: Text::clean("PLATFORM-123456"),
            ..titled("Title")
        };

        assert_eq!(
            lines_in_full(&long, 14)[2..],
            ["  PLAT…-123456|", "  nobody yet|"]
        );
    }

    #[test]
    fn a_close_due_date_has_a_mark_until_it_is_done() {
        let marked = |due: &str, status: &str| {
            let subtask = Item {
                due: due.parse().ok(),
                ..subtask("2", "1", status)
            };
            one_line(&subtask, 34).contains(icon::DUE)
        };

        assert!(marked("2026-12-20", "doing"));
        assert!(marked("2026-12-25", "doing"));
        assert!(!marked("2026-12-26", "doing"));
        assert!(!marked("2026-12-20", "done"));
    }

    #[test]
    fn the_icon_tells_done_and_blocked() {
        let icon = |status, blocked| {
            let subtask = Item {
                blocked,
                ..subtask("2", "1", status)
            };
            one_line(&subtask, 34).chars().next().unwrap().to_string()
        };

        assert_eq!(icon("doing", false), ICON);
        assert_eq!(icon("doing", true), icon::BLOCKED);
        assert_eq!(icon("done", false), icon::DONE);
        assert_eq!(icon("done", true), icon::DONE);
        let done = Item {
            blocked: true,
            ..subtask("2", "1", "done")
        };
        assert_eq!(lines_in_full(&done, 34).len(), 2);
    }
}
