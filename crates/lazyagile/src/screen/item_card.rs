use jiff::Timestamp;
use jiff::civil::DateTime;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use rules::Item;

use super::text::{break_by_width, cut, day_name, width, wrap};
use super::{bold, card, highlight, list_frame, middle_of_screen, put, quiet};
use crate::board::OpenBoard;
use crate::document::{DocumentLine, Look, Piece};
use crate::jira::{Comment, Details, FieldValue, Link};
use crate::state::{Connection, ItemCard, Question, State};
use crate::theme::{Role, kind_icon};

const LABEL_WIDTH: usize = 13;
const FRAME_AND_MARGINS: u16 = 8;

#[derive(Debug)]
pub struct CardLayout {
    pub first_subtask: usize,
    pub selected_row: Option<usize>,
    pub room: usize,
    pub last_top: usize,
}

#[derive(Debug)]
struct Rows {
    lines: Vec<Line<'static>>,
    first_subtask: usize,
    selected: Option<usize>,
}

pub fn layout_of_card(state: &State, card: &ItemCard) -> CardLayout {
    let room = usize::from(middle_of_screen(state.size).height.saturating_sub(2));
    let rows = rows(state, card);
    CardLayout {
        first_subtask: rows.first_subtask,
        selected_row: rows.selected,
        room,
        last_top: rows.lines.len().saturating_sub(room),
    }
}

pub fn draw(state: &State, card: &ItemCard, area: Rect, buffer: &mut Buffer) {
    let rows = rows(state, card);
    let room = usize::from(area.height.saturating_sub(2));
    let below = rows.lines.len().saturating_sub(card.top + room);
    let inside = list_frame(card.item.number.as_str(), true, below, area, buffer);
    let visible = rows.lines.into_iter().enumerate().skip(card.top);
    for (y, (row, line)) in (0..inside.height).zip(visible) {
        put(buffer, inside, 2, y, line);
        if Some(row) == rows.selected {
            highlight(buffer, inside, y);
        }
    }
}

fn rows(state: &State, card: &ItemCard) -> Rows {
    let cells = usize::from(state.size.width.saturating_sub(FRAME_AND_MARGINS));
    let item = state.item_on(card);
    let mut lines: Vec<Line> = wrap(item.title.as_str(), cells)
        .into_iter()
        .map(|line| bold(line).into())
        .collect();
    if let Some(open) = &state.board {
        lines.push(kind_and_status(open, &item));
        lines.push(Line::default());
        lines.extend(facts(state, open, &item, card.details.as_ref(), cells));
    }
    let first_subtask = lines.len() + 2;
    if !item.subtasks.is_empty() {
        lines.extend([Line::default(), bold("Subtasks").into()]);
        let subtasks = item.subtasks.iter();
        lines.extend(subtasks.map(|id| {
            let subtask = state.board.as_ref().zip(state.subtask_on(card, id));
            subtask.map_or_else(
                || quiet("…").into(),
                |(open, subtask)| subtask_line(open, &subtask, cells),
            )
        }));
    }
    match &card.details {
        Some(details) => lines.extend(lines_of_details(state, details, cells)),
        None => lines.extend([
            Line::default(),
            quiet(why_details_are_missing(state, card)).into(),
        ]),
    }
    let selected = card.position_of_selected(&item.subtasks);
    Rows {
        lines,
        first_subtask,
        selected: selected.map(|index| first_subtask + index),
    }
}

fn why_details_are_missing(state: &State, card: &ItemCard) -> &'static str {
    let question = Question::ItemDetails(card.item.id.clone());
    if state.asking.has_failed(&question) {
        return "The rest couldn't be loaded. Lazyagile tries again within a minute.";
    }
    match state.connection {
        Connection::Lost { .. } | Connection::SignedOut => {
            "The rest couldn't be loaded, because there is no connection."
        }
        Connection::Connecting | Connection::Live { .. } | Connection::Slowed { .. } => {
            "Loading the rest"
        }
    }
}

fn status_span(open: &OpenBoard, item: &Item) -> Span<'static> {
    let status = open.board.status(&item.status);
    status.map_or_else(
        || quiet("…"),
        |status| {
            let role = Role::of_group(status.group);
            Span::styled(status.name.as_str().to_owned(), role.style())
        },
    )
}

fn kind_and_status(open: &OpenBoard, item: &Item) -> Line<'static> {
    let (icon, role) = kind_icon(&item.kind);
    let mut line = Line::from(vec![
        Span::styled(format!("{icon} "), role.style()),
        quiet(format!("{}  ", item.kind.name)),
        status_span(open, item),
    ]);
    if item.blocked {
        line.push_span("  ");
        line.push_span(card::blocked());
    }
    line
}

fn subtask_line(open: &OpenBoard, subtask: &Item, cells: usize) -> Line<'static> {
    let status = status_span(open, subtask);
    let number = format!("{}  ", subtask.number);
    let room = cells.saturating_sub(width(&number) + status.width() + 2);
    let title = cut(subtask.title.as_str(), room);
    Line::from(vec![quiet(number), title.into(), "  ".into(), status])
}

fn fact(label: &str, value: impl Into<Span<'static>>, cells: usize) -> Vec<Line<'static>> {
    let value = value.into();
    let mut lines = Vec::new();
    let mut label = label.to_owned();
    if width(&label) >= LABEL_WIDTH {
        lines.extend(
            wrap(&label, cells)
                .into_iter()
                .map(|line| quiet(line).into()),
        );
        label.clear();
    }
    for text in wrap(&value.content, cells.saturating_sub(LABEL_WIDTH)) {
        let gap = " ".repeat(LABEL_WIDTH - width(&label));
        let label = std::mem::take(&mut label);
        let value = Span::styled(text, value.style);
        lines.push(Line::from(vec![quiet(label), gap.into(), value]));
    }
    lines
}

fn facts(
    state: &State,
    open: &OpenBoard,
    item: &Item,
    details: Option<&Details>,
    cells: usize,
) -> Vec<Line<'static>> {
    let today = state.now.time.date();
    let person = card::who_has_it(open, item).to_owned();
    let mut facts: Vec<(&str, Span)> = vec![("Person", person.into())];
    if let Some(priority) = &item.priority {
        let name = priority.name.as_str();
        let shown = card::priority(item).unwrap_or_else(|| name.to_owned().into());
        facts.push(("Priority", shown));
    }
    if let Some(due) = item.due {
        let role = if open.is_done(item) {
            Role::Quiet
        } else {
            card::urgency(due, today)
        };
        let day = Span::styled(day_name(due, today), role.style());
        facts.push(("Due", day));
    }
    let estimate = card::estimate(open, item);
    if estimate.width() > 0 {
        facts.push(("Estimate", estimate.to_string().into()));
    }
    let spent = details.and_then(|details| details.spent);
    facts.extend(spent.map(|spent| ("Time spent", hours_and_minutes(spent).into())));
    if let Some(parent) = &item.parent {
        let label = if item.is_subtask() { "Part of" } else { "Epic" };
        let title = format!("{}  {}", parent.number, parent.title);
        facts.push((label, title.into()));
    }
    if !item.labels.is_empty() {
        let labels: Vec<_> = item.labels.iter().map(rules::Text::as_str).collect();
        facts.push(("Labels", labels.join(", ").into()));
    }
    let facts = facts.into_iter();
    facts
        .flat_map(|(label, value)| fact(label, value, cells))
        .collect()
}

pub(super) fn hours_and_minutes(time: std::time::Duration) -> String {
    let minutes = time.as_secs() / 60;
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes}m"),
        (hours, 0) => format!("{hours}h"),
        (hours, minutes) => format!("{hours}h {minutes}m"),
    }
}

fn lines_of_details(state: &State, details: &Details, cells: usize) -> Vec<Line<'static>> {
    let mut sections = Vec::new();
    if !details.description.is_empty() {
        let description = wrap_document(&details.description, cells);
        sections.push((bold("Description").into(), description));
    }
    if !details.links.is_empty() {
        let links = details.links.iter();
        let links = links.flat_map(|link| wrap_document_line(&line_about(link), cells));
        sections.push((bold("Links").into(), links.collect()));
    }
    if !details.other.is_empty() {
        let other = details.other.iter();
        let other =
            other.flat_map(|(name, value)| fact(name.as_str(), shown_value(value, state), cells));
        sections.push((bold("Other fields").into(), other.collect()));
    }
    if let Some(comment) = &details.newest_comment {
        let heading = comment_heading(state, comment, details.item.comments);
        sections.push((heading, wrap_document(&comment.text, cells)));
    }
    let with_space_above = |(heading, lines)| [Line::default(), heading].into_iter().chain(lines);
    sections.into_iter().flat_map(with_space_above).collect()
}

fn line_about(link: &Link) -> DocumentLine {
    let title = format!("{} {}", link.number, link.title);
    DocumentLine {
        marker: format!("{} ", link.how),
        pieces: vec![Piece::new(&title, Look::Plain)],
        ..DocumentLine::default()
    }
}

fn shown_value(value: &FieldValue, state: &State) -> String {
    let today = state.now.time.date();
    match value {
        FieldValue::Text(text) => text.to_string(),
        FieldValue::Day(day) => day_name(*day, today),
        FieldValue::Moment(moment) => {
            let moment = local_time(*moment, state);
            format!(
                "{}, {}",
                day_name(moment.date(), today),
                moment.strftime("%H:%M")
            )
        }
    }
}

fn local_time(moment: Timestamp, state: &State) -> DateTime {
    state.now.time.time_zone().to_datetime(moment)
}

fn comment_heading(state: &State, comment: &Comment, count: u32) -> Line<'static> {
    let day = day_name(local_time(comment.at, state).date(), state.now.time.date());
    let person = comment.person.as_ref();
    let person = person.map_or("someone", |person| person.name.as_str());
    let which = if count > 1 {
        format!("Newest of {count} comments")
    } else {
        "Comment".into()
    };
    Line::from(vec![bold(which), quiet(format!("  {person}, {day}"))])
}

fn wrap_document(document: &[DocumentLine], cells: usize) -> Vec<Line<'static>> {
    document
        .iter()
        .flat_map(|line| wrap_document_line(line, cells))
        .collect()
}

fn wrap_document_line(line: &DocumentLine, cells: usize) -> Vec<Line<'static>> {
    let bars = "│ ".repeat(line.bars);
    let indent = " ".repeat(line.indent.min(cells / 2));
    let before = format!("{bars}{indent}{}", line.marker);
    let below = format!("{bars}{indent}{}", " ".repeat(width(&line.marker)));
    let texts = line.pieces.iter().map(|piece| piece.text.as_str());
    let text: String = texts.collect();
    let room = cells.saturating_sub(width(&before)).max(1);
    let wrapped = if line.keeps_spaces {
        break_by_width(&text, room)
    } else {
        wrap(&text, room)
    };
    if wrapped.is_empty() {
        return vec![before.into()];
    }
    let letters = line.pieces.iter().flat_map(|piece| {
        let letters = piece.text.as_str().chars();
        letters.map(move |letter| (letter, style_of(piece.look)))
    });
    let mut letters = letters.filter(|(letter, _)| !letter.is_whitespace());
    let mut lines = Vec::new();
    for (index, text) in wrapped.iter().enumerate() {
        let start = if index == 0 { &before } else { &below };
        let mut spans = vec![quiet(start.clone())];
        let mut style = Style::new();
        for letter in text.chars() {
            if !letter.is_whitespace()
                && let Some((_, next)) = letters.next()
            {
                style = next;
            }
            match spans.last_mut() {
                Some(last) if last.style == style => last.content.to_mut().push(letter),
                _ => spans.push(Span::styled(letter.to_string(), style)),
            }
        }
        lines.push(spans.into());
    }
    lines
}

fn style_of(look: Look) -> Style {
    match look {
        Look::Plain => Style::new(),
        Look::Bold => Role::Text.bold(),
        Look::Link => Role::InProgress.style(),
        Look::Quiet => Role::Quiet.style(),
    }
}
