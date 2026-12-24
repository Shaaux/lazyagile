use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Span;

use super::text::{cut, wrap};
use super::{bold, frame, highlight, in_the_middle, put, quiet, typing};
use crate::list::first_visible;
use crate::state::{Form, Input, Pick};
use crate::theme::Role;

const HEIGHT: u16 = 16;
const MOST_LINES_FROM_JIRA: usize = 4;

pub fn draw(form: &Form, area: Rect, buffer: &mut Buffer) {
    let Some(question) = form.question() else {
        return;
    };
    let title = format!("Before {} can move", form.number.as_str());
    let inside = frame(&title, in_the_middle(area, HEIGHT), buffer);
    let room = usize::from(inside.width) - 4;
    let mut y = 0;
    for line in wrap(form.message.as_str(), room)
        .into_iter()
        .take(MOST_LINES_FROM_JIRA)
    {
        put(buffer, inside, 2, y, quiet(line));
        y += 1;
    }
    y += 1;
    let place = format!("  {} of {}", form.current + 1, form.questions.len());
    let name = cut(question.field.name.as_str(), room - place.len());
    put(buffer, inside, 2, y, vec![bold(name), quiet(place)]);
    let answer = Rect {
        x: inside.x + 2,
        y: inside.y + y + 1,
        width: inside.width - 4,
        height: inside.height - y - 3,
    };
    match &question.input {
        Input::Text(field) => put(buffer, answer, 0, 0, typing(field, room)),
        Input::Pick(pick) => draw_choices(pick, answer, buffer),
    }
    if let Some(problem) = form.problem {
        let problem = Span::styled(problem, Role::Blocked.style());
        put(buffer, inside, 2, inside.height - 1, problem);
    }
}

fn draw_choices(pick: &Pick, area: Rect, buffer: &mut Buffer) {
    let first = first_visible(pick.selected, usize::from(area.height));
    let visible = pick.choices.iter().enumerate().skip(first);
    for (row, (index, choice)) in (0..area.height).zip(visible) {
        let mark = match &pick.marked {
            None => "",
            Some(marked) if marked.contains(&index) => "[x] ",
            Some(_) => "[ ] ",
        };
        let name = cut(choice.name.as_str(), usize::from(area.width) - mark.len());
        put(buffer, area, 0, row, format!("{mark}{name}"));
        if index == pick.selected {
            highlight(buffer, area, row);
        }
    }
}
