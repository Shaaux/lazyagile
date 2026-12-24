//! The first line: which board this is, and the tabs.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use super::text::cut;
use super::{WIDE, bold, put, quiet};
use crate::keys::Tab;
use crate::state::State;
use crate::theme::{Role, UNDER_CURSOR, icon};

/// From this width on, every tab has its name.
const NAMES: u16 = 76;

pub fn draw(state: &State, area: Rect, buffer: &mut Buffer) {
    let mut line = Line::from(Span::styled(
        format!(" {} ", icon::APP),
        Role::Focus.style(),
    ));
    if area.width >= NAMES {
        line.push_span(bold("lazyagile "));
    }
    for (number, tab) in (1..).zip(Tab::ALL) {
        push_tab(&mut line, number, tab, area.width >= NAMES);
    }
    let start = u16::try_from(line.width()).unwrap_or(u16::MAX) + 2;
    put(buffer, area, 0, 0, line);
    if area.width >= WIDE {
        let name = state.board.as_ref().map(|board| board.board.name.as_str());
        let room = usize::from(area.width.saturating_sub(start + 2));
        let name = cut(name.unwrap_or_default(), room);
        super::put_right(buffer, area, 2, 0, quiet(name).into());
    }
}

/// Tabs of later releases are quiet.
fn push_tab(line: &mut Line<'static>, number: u8, tab: Tab, names: bool) {
    let here = tab == Tab::Board;
    let name = if names || here { tab.name() } else { "" };
    let text = format!(" {number} {name} ").replace("  ", " ");
    let style = if here {
        Role::Focus.bold().bg(UNDER_CURSOR)
    } else {
        Role::Quiet.style()
    };
    line.push_span(Span::styled(text, style));
}
