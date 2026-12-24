use ratatui::crossterm::event::KeyEvent;

use super::changes::{self, AfterSaving};
use super::sign_in::Request;
use super::{BoardList, Connection, Input, Pick, State, Task, Window, item_card, on_board};
use crate::board::OpenBoard;
use crate::change::Side;
use crate::keys::{self, Action, Found, Place, Tab};
use crate::screen;
use crate::text_field::{PastedText, TextField};

pub fn press(state: &mut State, event: &KeyEvent) -> Vec<Task> {
    let Some(key) = keys::name(event) else {
        return Vec::new();
    };
    let can_go = |until| until <= state.now.instant;
    if state.message_stays_until.is_none_or(can_go) {
        state.message = None;
    }
    let place = state.place();
    if place == Place::Text && type_text(state, &key) {
        return Vec::new();
    }
    if let Some(Window::Move(menu)) = state.windows.last_mut()
        && menu.select_by_key(&key)
    {
        changes::move_to_selected_destination(state);
        return Vec::new();
    }
    if let Some(first) = state.first_of_two_keys.take()
        && let Found::Action(action) = keys::find(&format!("{first}{key}"), place)
    {
        return do_action(state, action);
    }
    match keys::find(&key, place) {
        Found::Action(action) => do_action(state, action),
        Found::FirstOfTwo => {
            state.first_of_two_keys = Some(key);
            Vec::new()
        }
        Found::Nothing => {
            state.message = Some(match place {
                Place::Text => format!("{key} does nothing here"),
                Place::Question => "Press y for yes, or n for no".into(),
                Place::Everywhere
                | Place::Board
                | Place::Reading
                | Place::Boards
                | Place::Card
                | Place::Menu
                | Place::Choices => {
                    format!("{key} does nothing here. ? shows all keys")
                }
            });
            Vec::new()
        }
    }
}

pub fn paste(state: &mut State, pasted: &PastedText) {
    if state.place() != Place::Text {
        state.message = Some("There is nothing to paste into here".into());
    } else if let Some(field) = active_text_field(state) {
        field.insert(&pasted.0);
    }
}

fn active_text_field(state: &mut State) -> Option<&mut TextField> {
    match state.windows.last_mut()? {
        Window::SignIn(sign_in) => sign_in.active_field(),
        Window::Form(form) => match form.input()? {
            Input::Text(field) => Some(field),
            Input::Pick(_) => None,
        },
        Window::Keys { .. }
        | Window::Account { .. }
        | Window::Boards(_)
        | Window::Card(_)
        | Window::Move(_)
        | Window::KeepInFile(_) => None,
    }
}

fn active_choices(state: &mut State) -> Option<&mut Pick> {
    let Some(Window::Form(form)) = state.windows.last_mut() else {
        return None;
    };
    match form.input()? {
        Input::Pick(pick) => Some(pick),
        Input::Text(_) => None,
    }
}

fn type_text(state: &mut State, key: &str) -> bool {
    let key = if key == "space" { " " } else { key };
    let is_letter = key.chars().count() == 1;
    match active_text_field(state) {
        Some(field) if is_letter => field.insert(key),
        Some(field) => return field.press(key),
        None => return is_letter,
    }
    true
}

fn do_action(state: &mut State, action: Action) -> Vec<Task> {
    match action {
        Action::Quit => return changes::quit_after_saving(state),
        Action::Enter | Action::Yes => return confirm(state),
        Action::Back => return go_back(state),
        Action::Go(tab) => go_to_tab(state, tab),
        Action::NextTab => go_to_tab(state, Tab::Backlog),
        Action::PreviousTab => go_to_tab(state, Tab::Home),
        Action::ShowKeys => bring_to_front(state, Window::Keys { top: 0 }),
        Action::ShowAccount => bring_to_front(state, Window::Account { top: 0 }),
        Action::ShowBoards => show_boards(state),
        Action::Down => move_down(state, 1),
        Action::Up => move_down(state, -1),
        Action::First => jump_to_end(state, isize::MIN, OpenBoard::move_cursor_to_first),
        Action::Last => jump_to_end(state, isize::MAX, OpenBoard::move_cursor_to_last),
        Action::Left => on_board(state, |board| board.move_cursor_right(-1)),
        Action::Right => on_board(state, |board| board.move_cursor_right(1)),
        Action::MoveCardLeft => changes::move_to_next_column(state, -1),
        Action::MoveCardRight => changes::move_to_next_column(state, 1),
        Action::MoveCardDown => changes::move_past_neighbor(state, Side::After),
        Action::MoveCardUp => changes::move_past_neighbor(state, Side::Before),
        Action::ShowMoveMenu => changes::show_menu(state),
        Action::MarkChoice => {
            if active_choices(state).is_some_and(|pick| !pick.toggle()) {
                state.message = Some("There is one answer here. enter picks it".into());
            }
        }
        Action::FoldSubtasks => {
            on_board(state, |board| board.show_subtasks(!board.shows_subtasks()));
        }
    }
    Vec::new()
}

fn show_boards(state: &mut State) {
    if state.jira.is_none() {
        state.change_sign_in();
        return;
    }
    state
        .windows
        .retain(|window| !matches!(window, Window::Boards(_)));
    state.windows.push(Window::Boards(BoardList::default()));
}

fn bring_to_front(state: &mut State, window: Window) {
    let is_same = |other: &Window| std::mem::discriminant(other) == std::mem::discriminant(&window);
    let window = match state.windows.iter().position(is_same) {
        Some(place) => state.windows.remove(place),
        None => window,
    };
    state.windows.push(window);
}

fn move_down(state: &mut State, lines: isize) {
    match state.windows.last_mut() {
        None => on_board(state, |board| board.move_cursor_down(lines)),
        Some(Window::Boards(list)) => list.move_selection(lines),
        Some(Window::Move(menu)) => menu.move_selection(lines),
        Some(Window::Card(_)) => item_card::select_next_subtask_or_scroll(state, lines),
        Some(Window::Form(_)) => {
            if let Some(pick) = active_choices(state) {
                pick.move_selection(lines);
            }
        }
        Some(_) => scroll_text(state, lines),
    }
}

fn jump_to_end(state: &mut State, far: isize, on_the_board: impl FnOnce(&mut OpenBoard)) {
    match state.windows.last_mut() {
        None => on_board(state, on_the_board),
        Some(Window::Boards(list)) => list.move_selection(far),
        Some(_) => scroll_text(state, far),
    }
}

pub fn scroll_text(state: &mut State, lines: isize) {
    let last = screen::hidden_lines(state);
    let top = match state.windows.last_mut() {
        Some(Window::Keys { top } | Window::Account { top }) => top,
        Some(Window::Card(card)) => return card.scroll(lines),
        _ => return,
    };
    *top = top.saturating_add_signed(lines).min(last);
}

fn go_to_tab(state: &mut State, tab: Tab) {
    let Some(release) = tab.coming_in_release() else {
        let has_board = state.board.is_some() || state.next_board.is_some();
        state.windows.retain(|window| match window {
            Window::Keys { .. } | Window::Account { .. } | Window::Card(_) | Window::Move(_) => {
                false
            }
            Window::Boards(_) => !has_board,
            Window::SignIn(_) | Window::KeepInFile(_) | Window::Form(_) => true,
        });
        return;
    };
    state.message = Some(format!("{} comes in {release}", tab.name()));
}

fn confirm(state: &mut State) -> Vec<Task> {
    match state.windows.last() {
        Some(Window::Boards(_)) => {
            open_selected_board(state);
            Vec::new()
        }
        Some(Window::SignIn(_)) => answer_sign_in_question(state),
        Some(Window::Move(_)) => {
            changes::move_to_selected_destination(state);
            Vec::new()
        }
        Some(Window::Form(_)) => {
            changes::answer_form_question(state);
            Vec::new()
        }
        Some(Window::KeepInFile(token)) => {
            let token = token.clone();
            state.windows.pop();
            let remembered = state.to_remember();
            remembered
                .map(|remembered| Task::KeepInFile(token, remembered))
                .into_iter()
                .collect()
        }
        Some(Window::Card(_)) => {
            item_card::open_selected_subtask(state);
            Vec::new()
        }
        None => {
            item_card::open_item_under_cursor(state);
            Vec::new()
        }
        Some(Window::Keys { .. } | Window::Account { .. }) => Vec::new(),
    }
}

fn open_selected_board(state: &mut State) {
    let picked = state.board_list().and_then(|list| list.selected_board());
    let Some(id) = picked.map(|board| board.id.clone()) else {
        return;
    };
    let open = state.board.as_ref().map(|open| &open.board.id);
    let is_another = open != Some(&id);
    let can_load = state.jira.is_some() && !matches!(state.connection, Connection::Lost { .. });
    if is_another && !can_load {
        state.message = Some("Another board can only open when Jira answers".into());
        return;
    }
    state.after_saving = is_another.then_some(AfterSaving::Open(id));
    state
        .windows
        .retain(|window| !matches!(window, Window::Boards(_)));
}

fn answer_sign_in_question(state: &mut State) -> Vec<Task> {
    let today = state.now.time.date();
    let request = state
        .sign_in_window()
        .and_then(|sign_in| sign_in.enter(today));
    match request {
        None => {}
        Some(Request::CheckSite(address)) => return vec![Task::CheckSite(address)],
        Some(Request::SignIn(attempt)) => {
            state.sign_in_attempt = Some(attempt);
            state.connection = Connection::Connecting;
        }
    }
    Vec::new()
}

fn go_back(state: &mut State) -> Vec<Task> {
    let has_board = state.board.is_some() || state.next_board.is_some();
    match state.windows.last_mut() {
        None => state.message = Some("Nothing to close. ctrl-c leaves Lazyagile".into()),
        Some(Window::Boards(_)) if !has_board => {
            state.message = Some("Pick a board, or leave with ctrl-c".into());
        }
        Some(Window::SignIn(sign_in)) => {
            if !sign_in.back() {
                if state.board.is_some() {
                    state.windows.pop();
                    state.message = Some("You can still read. S signs in again".into());
                } else {
                    let message = "This is the first question. ctrl-c leaves Lazyagile";
                    state.message = Some(message.into());
                }
            }
            if state.sign_in_attempt.take().is_some() {
                state.connection = Connection::SignedOut;
                state.asking.start_over();
            }
        }
        Some(Window::KeepInFile(_)) => {
            state.windows.pop();
            state.message = Some("Next time you'll be asked for the token again".into());
            let remembered = state.to_remember();
            return remembered.map(Task::KeepNowhere).into_iter().collect();
        }
        Some(Window::Form(_)) => changes::go_back_in_form(state),
        Some(
            Window::Boards(_)
            | Window::Card(_)
            | Window::Move(_)
            | Window::Keys { .. }
            | Window::Account { .. },
        ) => {
            state.windows.pop();
        }
    }
    Vec::new()
}
