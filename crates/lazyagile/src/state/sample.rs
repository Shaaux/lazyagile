use std::time::Instant;

use ratatui::layout::Size;

use super::{Now, State};

pub fn state(width: u16, height: u16) -> State {
    let now = Now {
        instant: Instant::now(),
        time: "2026-12-24T12:00:00+01:00[Europe/Amsterdam]"
            .parse()
            .unwrap(),
    };
    State::new(now, Size::new(width, height))
}
