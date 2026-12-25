use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Span;

use super::text::wrap;
use super::{bold, frame, in_the_middle, put, quiet, typing};
use crate::state::{SignIn, Step};
use crate::text_field::TextField;
use crate::theme::Role;

const HEIGHT: u16 = 16;
const ANSWER_COLUMN: u16 = 15;

pub fn draw(sign_in: &SignIn, area: Rect, buffer: &mut Buffer) {
    let inside = frame("Sign in to Jira", in_the_middle(area, HEIGHT), buffer);
    let fields = [
        ("Address", &sign_in.address, Step::Address),
        ("Email", &sign_in.email, Step::Email),
        ("Token", &sign_in.token, Step::Token),
        ("Token until", &sign_in.expires, Step::Expires),
    ];
    for (y, (name, field, step)) in (1..).zip(fields) {
        let here = step == sign_in.step;
        let name = if here { bold(name) } else { quiet(name) };
        put(buffer, inside, 2, y, name);
        let field = if step == Step::Token {
            hidden(field)
        } else {
            field.clone()
        };
        let room = usize::from(inside.width.saturating_sub(ANSWER_COLUMN + 2));
        let answer = if here && !sign_in.waiting {
            typing(&field, room)
        } else {
            quiet(super::text::cut(&field.text(), room)).into()
        };
        put(buffer, inside, ANSWER_COLUMN, y, answer);
    }
    let help = if sign_in.waiting {
        format!("Asking {}", sign_in.host())
    } else {
        help(sign_in)
    };
    let room = usize::from(inside.width) - 4;
    let problem = sign_in.problem.as_deref().unwrap_or_default();
    let problem = wrap(problem, room).into_iter();
    let problem = problem.map(|line| Span::styled(line, Role::Blocked.style()));
    let help = wrap(&help, room).into_iter().map(Span::raw);
    for (y, line) in (6..).zip(help.chain([Span::raw("")]).chain(problem)) {
        put(buffer, inside, 2, y, line);
    }
}

fn help(sign_in: &SignIn) -> String {
    match sign_in.step {
        Step::Address => "The address of your Jira site, such as acme.atlassian.net.".into(),
        Step::Trust => format!(
            "{} isn't an address of Atlassian. Any site can say that it is Jira, and this one \
             will get your token. Do you trust it?",
            sign_in.host()
        ),
        Step::Email => "The email of your Atlassian account.".into(),
        Step::Token => "Make an API token without scopes, and paste it here. It stays hidden. \
                        id.atlassian.com/manage-profile/security/api-tokens"
            .into(),
        Step::Expires => "The day your token expires, such as 2027-03-01. Atlassian shows it \
                          beside the token, but doesn't tell it to Lazyagile."
            .into(),
    }
}

pub fn draw_question_about_file(area: Rect, buffer: &mut Buffer) {
    let inside = frame("Keep your token?", in_the_middle(area, 8), buffer);
    let text = "Lazyagile can't reach a keychain on this computer. May it keep your token in a \
                file that only you can read? Otherwise it asks for the token next time.";
    for (y, line) in (1..).zip(wrap(text, usize::from(inside.width) - 4)) {
        put(buffer, inside, 2, y, line);
    }
}

fn hidden(field: &TextField) -> TextField {
    let dots = |text: &str| "•".repeat(text.chars().count());
    let (before, after) = field.parts();
    TextField::from_parts(dots(before), dots(after))
}
