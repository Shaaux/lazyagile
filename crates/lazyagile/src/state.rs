//! Everything the app knows. Only `update` changes it.

use std::time::{Duration, Instant};

use jiff::ZonedDateTime;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::Size;

use crate::board::OpenBoard;
use crate::keys::{self, Action, Found, Place, Tab};
use crate::screen;

/// The current moment, once for measuring and once for the calendar.
#[derive(Clone, Debug)]
pub struct Now {
    pub instant: Instant,
    pub time: ZonedDateTime,
}

#[derive(Debug)]
pub struct State {
    pub now: Now,
    pub size: Size,
    pub connection: Connection,
    pub board: Option<OpenBoard>,
    /// On top of each other, the last one on top.
    pub windows: Vec<Window>,
    /// The first key of two, while I may still press the second.
    pub begun: Option<String>,
    /// Shown until the next key.
    pub message: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connection {
    Connecting,
    Live { checked: Instant },
    Slowed { until: Instant },
    Lost,
    SignedOut,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Window {
    /// Every key, from this line on.
    Keys { top: usize },
}

#[derive(Clone, Debug)]
pub enum Message {
    Key(KeyEvent),
    Resize(Size),
    /// Time passed.
    Tick,
}

/// Work outside the state, such as a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Task {
    Quit,
}

impl State {
    pub fn new(now: Now, size: Size) -> Self {
        Self {
            now,
            size,
            connection: Connection::Connecting,
            board: None,
            windows: Vec::new(),
            begun: None,
            message: None,
        }
    }

    /// Where the next key goes.
    pub fn place(&self) -> Place {
        match self.windows.last() {
            None => Place::Board,
            Some(Window::Keys { .. }) => Place::Keys,
        }
    }

    /// How long ago something was, or how long it still takes.
    pub fn between(&self, moment: Instant) -> Duration {
        let ago = self.now.instant.saturating_duration_since(moment);
        ago.max(moment.saturating_duration_since(self.now.instant))
    }
}

/// Takes one message, and gives the tasks to start. It never waits.
#[expect(
    clippy::needless_pass_by_value,
    reason = "messages from Jira will carry items"
)]
pub fn update(state: &mut State, message: Message, now: Now) -> Vec<Task> {
    state.now = now;
    match message {
        Message::Key(event) => match keys::name(&event) {
            Some(key) => press(state, &key),
            None => Vec::new(),
        },
        Message::Resize(size) => {
            state.size = size;
            scroll_keys(state, 0);
            Vec::new()
        }
        Message::Tick => Vec::new(),
    }
}

fn press(state: &mut State, key: &str) -> Vec<Task> {
    state.message = None;
    let place = state.place();
    if let Some(first) = state.begun.take()
        && let Found::Action(action) = keys::find(&format!("{first}{key}"), place)
    {
        return act(state, action);
    }
    match keys::find(key, place) {
        Found::Action(action) => act(state, action),
        Found::Begin => {
            state.begun = Some(key.to_owned());
            Vec::new()
        }
        Found::Nothing => {
            state.message = Some(format!("{key} does nothing here. ? shows all keys"));
            Vec::new()
        }
    }
}

fn act(state: &mut State, action: Action) -> Vec<Task> {
    match action {
        Action::Quit => return vec![Task::Quit],
        Action::Go(tab) => go_to_tab(state, tab),
        Action::NextTab => go_to_tab(state, Tab::Backlog),
        Action::PreviousTab => go_to_tab(state, Tab::Home),
        Action::ShowKeys => {
            if state.place() != Place::Keys {
                state.windows.push(Window::Keys { top: 0 });
            }
        }
        Action::Back => {
            if state.windows.pop().is_none() {
                state.message = Some("Nothing to close. ctrl-c leaves Lazyagile".into());
            }
        }
        Action::Down if state.place() == Place::Keys => scroll_keys(state, 1),
        Action::Up if state.place() == Place::Keys => scroll_keys(state, -1),
        Action::First if state.place() == Place::Keys => scroll_keys(state, isize::MIN),
        Action::Last if state.place() == Place::Keys => scroll_keys(state, isize::MAX),
        Action::Down => on_board(state, |board| board.step(1)),
        Action::Up => on_board(state, |board| board.step(-1)),
        Action::Left => on_board(state, |board| board.step_aside(-1)),
        Action::Right => on_board(state, |board| board.step_aside(1)),
        Action::First => on_board(state, OpenBoard::go_to_first),
        Action::Last => on_board(state, OpenBoard::go_to_last),
        Action::FoldSubtasks => {
            on_board(state, |board| board.show_subtasks(!board.shows_subtasks()));
        }
    }
    Vec::new()
}

/// Only the board is there in this release.
fn go_to_tab(state: &mut State, tab: Tab) {
    match tab.comes_in() {
        None => state.windows.clear(),
        Some(release) => {
            state.message = Some(format!("{} comes in {release}", tab.name()));
        }
    }
}

fn scroll_keys(state: &mut State, lines: isize) {
    let last = screen::keys_below(state.size);
    if let Some(Window::Keys { top }) = state.windows.last_mut() {
        *top = top.saturating_add_signed(lines).min(last);
    }
}

fn on_board(state: &mut State, change: impl FnOnce(&mut OpenBoard)) {
    if let Some(board) = &mut state.board {
        change(board);
    }
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};

    use super::*;
    use crate::board::sample::{item, open, subtask};

    fn state() -> State {
        let now = Now {
            instant: Instant::now(),
            time: "2026-12-24T12:00:00+01:00[Europe/Amsterdam]"
                .parse()
                .unwrap(),
        };
        let mut state = State::new(now, Size::new(80, 24));
        state.board = Some(open(vec![
            item("1", "open"),
            subtask("11", "1", "open"),
            item("2", "open"),
            item("3", "doing"),
        ]));
        state
    }

    fn type_keys(state: &mut State, keys: &str) -> Vec<Task> {
        let press = |state: &mut State, char| {
            let event = KeyEvent::new(KeyCode::Char(char), KeyModifiers::NONE);
            let now = state.now.clone();
            update(state, Message::Key(event), now)
        };
        keys.chars().flat_map(|char| press(state, char)).collect()
    }

    fn cursor(state: &State) -> &str {
        let cursor = state.board.as_ref().unwrap().cursor();
        cursor.item.as_ref().unwrap().as_str()
    }

    fn message(state: &State) -> &str {
        state.message.as_deref().unwrap_or_default()
    }

    #[test]
    fn vim_keys_move_the_cursor() {
        let mut state = state();

        for (keys, item) in [
            ("j", "11"),
            ("j", "2"),
            ("k", "11"),
            ("G", "2"),
            ("gg", "1"),
            ("l", "3"),
            ("h", "1"),
        ] {
            type_keys(&mut state, keys);
            assert_eq!(cursor(&state), item, "after {keys}");
        }
    }

    #[test]
    fn hides_and_shows_subtasks() {
        let mut state = state();

        type_keys(&mut state, "zj");
        assert_eq!(cursor(&state), "2");
        type_keys(&mut state, "zk");
        assert_eq!(cursor(&state), "11");
    }

    #[test]
    fn another_key_ends_the_wait_and_does_its_own_work() {
        let mut state = state();

        type_keys(&mut state, "g");
        assert_eq!(state.begun.as_deref(), Some("g"));
        type_keys(&mut state, "j");

        assert_eq!((cursor(&state), state.begun.as_deref()), ("11", None));
    }

    #[test]
    fn a_key_without_a_letter_does_nothing_and_says_so() {
        let mut state = state();
        type_keys(&mut state, "Gg");
        let down = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
        let now = state.now.clone();

        update(&mut state, Message::Key(down), now);

        assert_eq!(message(&state), "down does nothing here. ? shows all keys");
        type_keys(&mut state, "g");
        assert_eq!((cursor(&state), state.begun.as_deref()), ("2", Some("g")));
    }

    #[test]
    fn says_so_when_a_key_does_nothing() {
        let mut state = state();

        type_keys(&mut state, "X");
        assert_eq!(message(&state), "X does nothing here. ? shows all keys");
        type_keys(&mut state, "j");
        assert_eq!(state.message, None);
        type_keys(&mut state, "q");
        assert_eq!(message(&state), "Nothing to close. ctrl-c leaves Lazyagile");
    }

    #[test]
    fn a_tab_that_is_not_there_says_when_it_comes() {
        let mut state = state();

        for (keys, expected) in [
            ("1", "Home comes in v0.4"),
            ("3", "Backlog comes in v0.3"),
            ("6", "Dev comes in v0.5"),
            ("gt", "Backlog comes in v0.3"),
            ("gT", "Home comes in v0.4"),
            ("2", ""),
        ] {
            type_keys(&mut state, keys);
            assert_eq!(message(&state), expected, "after {keys}");
        }
    }

    #[test]
    fn opens_and_closes_the_list_of_keys() {
        let mut state = state();

        type_keys(&mut state, "??");
        assert_eq!(state.windows, [Window::Keys { top: 0 }]);
        type_keys(&mut state, "q");
        assert_eq!(state.windows, []);
        type_keys(&mut state, "?2");
        assert_eq!(state.windows, []);
    }

    #[test]
    fn scrolls_the_list_of_keys_as_far_as_it_goes() {
        let mut state = state();
        let top = |state: &State| match state.windows.last() {
            Some(Window::Keys { top }) => *top,
            None => panic!("the list is closed"),
        };
        let resize = |state: &mut State, height| {
            let now = state.now.clone();
            update(state, Message::Resize(Size::new(60, height)), now);
        };
        resize(&mut state, 20);
        let last = screen::keys_below(state.size);
        assert!(last > 0);

        type_keys(&mut state, "?kj");
        assert_eq!(top(&state), 1);
        type_keys(&mut state, &"j".repeat(50));
        assert_eq!(top(&state), last);
        type_keys(&mut state, "k");
        assert_eq!(top(&state), last - 1);
        type_keys(&mut state, "gg");
        assert_eq!(top(&state), 0);
        type_keys(&mut state, "G");
        assert_eq!(top(&state), last);
        resize(&mut state, 60);

        assert_eq!((top(&state), cursor(&state)), (0, "1"));
    }

    #[test]
    fn ctrl_c_quits_from_everywhere() {
        let mut state = state();
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        type_keys(&mut state, "?");
        let now = state.now.clone();

        let tasks = update(&mut state, Message::Key(ctrl_c), now);

        assert_eq!(tasks, [Task::Quit]);
    }

    #[test]
    fn keys_do_nothing_before_a_board_is_open() {
        let mut state = state();
        state.board = None;

        assert_eq!(type_keys(&mut state, "jlGz"), []);
        assert!(state.board.is_none());
    }

    #[test]
    fn a_resize_keeps_the_cursor() {
        let mut state = state();
        type_keys(&mut state, "jj");
        let now = state.now.clone();

        update(&mut state, Message::Resize(Size::new(200, 60)), now);

        assert_eq!((state.size.width, cursor(&state)), (200, "2"));
    }

    #[test]
    fn measures_time_in_both_directions() {
        let mut state = state();
        let start = state.now.instant;
        let later = start + Duration::from_secs(4);
        assert_eq!(state.between(later).as_secs(), 4);
        let mut now = state.now.clone();
        now.instant = later;

        update(&mut state, Message::Tick, now);

        assert_eq!(state.between(start).as_secs(), 4);
    }
}
