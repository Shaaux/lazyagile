use jiff::tz::TimeZone;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use rules::{Item, Person};

use super::text::{cut, day_name, width, wrap};
use super::{bold, card, highlight, list_frame, middle_of_screen, put, quiet};
use crate::board::OpenBoard;
use crate::document::{DocumentLine, Look};
use crate::jira::{Comment, Details, Link};
use crate::state::{Connection, ItemCard, State, Window};
use crate::theme::{Role, kind_icon};

const LABEL_WIDTH: usize = 13;
const FRAME_AND_MARGINS: u16 = 8;

#[derive(Debug)]
pub struct CardLayout {
    pub subtasks: usize,
    pub selected_row: Option<usize>,
    pub room: usize,
    pub last_top: usize,
}

#[derive(Debug)]
pub struct Rows {
    pub lines: Vec<Line<'static>>,
    first_subtask: usize,
    subtasks: usize,
}

pub fn layout_of_card(state: &State) -> CardLayout {
    let room = usize::from(middle_of_screen(state.size).height.saturating_sub(2));
    let Some(Window::Card(card)) = state.windows.last() else {
        return CardLayout {
            subtasks: 0,
            selected_row: None,
            room,
            last_top: 0,
        };
    };
    let rows = rows(state, card);
    CardLayout {
        subtasks: rows.subtasks,
        selected_row: card
            .selected_subtask
            .map(|index| rows.first_subtask + index),
        room,
        last_top: rows.lines.len().saturating_sub(room),
    }
}

pub fn draw(state: &State, card: &ItemCard, area: Rect, buffer: &mut Buffer) {
    let rows = rows(state, card);
    let room = usize::from(area.height.saturating_sub(2));
    let below = rows.lines.len().saturating_sub(card.top + room);
    let inside = list_frame(card.item.number.as_str(), true, below, area, buffer);
    let selected = card
        .selected_subtask
        .map(|index| rows.first_subtask + index);
    let visible = rows.lines.into_iter().enumerate().skip(card.top);
    for (y, (row, line)) in (0..inside.height).zip(visible) {
        put(buffer, inside, 2, y, line);
        if Some(row) == selected {
            highlight(buffer, inside, y);
        }
    }
}

pub fn rows(state: &State, card: &ItemCard) -> Rows {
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
            let subtask = state.board.as_ref().and_then(|open| {
                let subtask = open.shown(id)?;
                Some(subtask_line(open, &subtask, cells))
            });
            subtask.unwrap_or_else(|| quiet("…").into())
        }));
    }
    match &card.details {
        Some(details) => lines.extend(lines_of_details(state, details, cells)),
        None => lines.extend([
            Line::default(),
            quiet(why_details_are_missing(state)).into(),
        ]),
    }
    Rows {
        lines,
        first_subtask,
        subtasks: item.subtasks.len(),
    }
}

fn why_details_are_missing(state: &State) -> &'static str {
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

fn fact(label: &str, value: impl Into<Span<'static>>, cells: usize) -> Line<'static> {
    let value = value.into();
    let room = cells.saturating_sub(LABEL_WIDTH);
    let value = Span::styled(cut(&value.content, room), value.style);
    let label = cut(label, LABEL_WIDTH - 1);
    let gap = " ".repeat(LABEL_WIDTH - width(&label));
    Line::from(vec![quiet(label), gap.into(), value])
}

fn facts(
    state: &State,
    open: &OpenBoard,
    item: &Item,
    details: Option<&Details>,
    cells: usize,
) -> Vec<Line<'static>> {
    let today = state.now.time.date();
    let person = item
        .person
        .as_ref()
        .map_or_else(|| "nobody yet".into(), |person| name_of(open, person));
    let estimate = card::estimate(open, item);
    let spent = details.and_then(|details| details.spent);
    let parent = item.parent.as_ref().map(|parent| {
        let label = if item.is_subtask() { "Part of" } else { "Epic" };
        let title = format!("{}  {}", parent.number, parent.title);
        fact(label, title, cells)
    });
    let labels: Vec<_> = item.labels.iter().map(rules::Text::as_str).collect();
    let mut lines = vec![fact("Person", person, cells)];
    lines.extend(card::priority(item).map(|priority| fact("Priority", priority, cells)));
    if let Some(due) = item.due {
        let role = if open.is_done(item) {
            Role::Quiet
        } else {
            card::urgency(due, today)
        };
        let day = Span::styled(day_name(due, today), role.style());
        lines.push(fact("Due", day, cells));
    }
    if estimate.width() > 0 {
        lines.push(fact("Estimate", estimate.to_string(), cells));
    }
    lines.extend(spent.map(|spent| fact("Time spent", hours_and_minutes(spent), cells)));
    lines.extend(parent);
    if !labels.is_empty() {
        lines.push(fact("Labels", labels.join(", "), cells));
    }
    lines
}

fn name_of(open: &OpenBoard, person: &Person) -> String {
    if person.id == open.me.id {
        "you".into()
    } else {
        person.name.as_str().into()
    }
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
        let links = details.links.iter().map(|link| link_line(link, cells));
        sections.push((bold("Links").into(), links.collect()));
    }
    if !details.other.is_empty() {
        let other = details.other.iter();
        let other = other.map(|(name, value)| fact(name.as_str(), value.to_string(), cells));
        sections.push((bold("Other fields").into(), other.collect()));
    }
    if let Some(comment) = &details.newest_comment {
        let heading = comment_heading(state, comment, details.item.comments);
        sections.push((heading, wrap_document(&comment.text, cells)));
    }
    let with_space_above = |(heading, lines)| [Line::default(), heading].into_iter().chain(lines);
    sections.into_iter().flat_map(with_space_above).collect()
}

fn link_line(link: &Link, cells: usize) -> Line<'static> {
    let how = format!("{} ", link.how);
    let title = format!("{}  {}", link.number, link.title);
    let room = cells.saturating_sub(width(&how));
    Line::from(vec![quiet(how), cut(&title, room).into()])
}

fn comment_heading(state: &State, comment: &Comment, count: u32) -> Line<'static> {
    let zone: TimeZone = state.now.time.time_zone().clone();
    let day = day_name(zone.to_datetime(comment.at).date(), state.now.time.date());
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
    let indent = " ".repeat(line.indent.min(cells / 2));
    let before = format!("{indent}{}", line.marker);
    let texts = line.pieces.iter().map(|piece| piece.text.as_str());
    let text: String = texts.collect();
    let wrapped = wrap(&text, cells.saturating_sub(width(&before)).max(1));
    if wrapped.is_empty() {
        return vec![before.into()];
    }
    let letters = line.pieces.iter().flat_map(|piece| {
        let letters = piece.text.as_str().chars();
        letters.map(move |letter| (letter, style_of(piece.look)))
    });
    let mut letters = letters.filter(|(letter, _)| !letter.is_whitespace());
    let below = if line.marker.starts_with('│') {
        before.clone()
    } else {
        " ".repeat(width(&before))
    };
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
        Look::Bold => bold("").style,
        Look::Link => Role::InProgress.style(),
        Look::Quiet => Role::Quiet.style(),
    }
}
