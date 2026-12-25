use std::collections::{HashMap, HashSet};
use std::time::Duration;

use rules::{BoardId, Item, ItemId, Person, Rights, StatusId, Text};

use super::form::{FieldQuestion, Form};
use super::menu::{CanMove, Menu};
use super::{Connection, State, Task, Window, asking, on_board};
use crate::board::{ChangeId, Checked, OpenBoard, Progress};
use crate::change::{Change, Field, Side, Target};
use crate::jira::{ChangeError, JiraError};

const MAX_FAILURES: u32 = 3;
const TIME_TO_NOTICE: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AfterSaving {
    Quit,
    Open(BoardId),
}

#[derive(Clone, Copy, Debug)]
pub struct SentChange {
    pub id: ChangeId,
    pub session: u32,
    pub board_session: u32,
}

pub fn send_waiting(state: &mut State) -> Vec<Task> {
    let can_send = match state.connection {
        Connection::Connecting | Connection::Live { .. } => state.jira.is_some(),
        Connection::Slowed { .. } | Connection::Lost { .. } | Connection::SignedOut => false,
    };
    if !can_send {
        return Vec::new();
    }
    let changes = state.board.as_mut().map(OpenBoard::start_sending);
    let changes = changes.unwrap_or_default().into_iter();
    changes.map(|(id, change)| Task::Save(id, change)).collect()
}

pub fn quit_after_saving(state: &mut State) -> Vec<Task> {
    if state.after_saving == Some(AfterSaving::Quit) {
        return vec![Task::Quit];
    }
    state.after_saving = Some(AfterSaving::Quit);
    Vec::new()
}

pub fn leave_when_saved(state: &mut State) -> Vec<Task> {
    if state.count_unsaved() > 0 {
        return Vec::new();
    }
    match state.after_saving.take() {
        None => {}
        Some(AfterSaving::Quit) => return vec![Task::Quit],
        Some(AfterSaving::Open(board)) => {
            state.asking.start_over();
            state.board = None;
            state
                .windows
                .retain(|window| !matches!(window, Window::Move(_) | Window::Card(_)));
            state.next_board = Some(board);
        }
    }
    Vec::new()
}

fn why_nothing_can_change(connection: Connection) -> Option<&'static str> {
    match connection {
        Connection::Lost { .. } => Some("There is no connection, so nothing can change"),
        Connection::SignedOut => Some("You are signed out, so nothing can change"),
        Connection::Connecting | Connection::Live { .. } | Connection::Slowed { .. } => None,
    }
}

fn item_to_change(state: &mut State, needed: fn(&Rights) -> bool) -> Option<Item> {
    let open = state.board.as_ref()?;
    let item = state.item_in_front();
    let may = |item: &Item| open.rights.get(&item.project).is_none_or(needed);
    let problem = match (&item, why_nothing_can_change(state.connection)) {
        (None, _) => "There is no card here",
        (Some(_), Some(reason)) => reason,
        (Some(item), None) if open.last_from_jira(&item.id).is_none() => {
            "This item isn't on the board any more, so it can't change here"
        }
        (Some(item), None) if !may(item) => "You don't have the right to do this in Jira",
        (Some(_), None) => return item,
    };
    state.message = Some(problem.into());
    None
}

pub fn move_to_next_column(state: &mut State, columns: isize) {
    let Some(item) = item_to_change(state, |rights| rights.move_items) else {
        return;
    };
    let Some(open) = &mut state.board else {
        return;
    };
    let from = open.board.column_of(&item.status);
    let target = from.and_then(|index| index.checked_add_signed(columns));
    let column = target.and_then(|index| Some((index, open.board.columns.get(index)?)));
    let problem = match column {
        None if from.is_none() => "Its status isn't in a column of this board. m moves it".into(),
        None => "There is no column on that side".into(),
        Some((_, column)) if column.statuses.is_empty() => {
            format!("{} has no status in Jira", column.name.as_str())
        }
        Some((index, _)) => {
            open.add_change(Change::Move {
                item: item.id,
                to: Target::Column(index),
                answers: Vec::new(),
            });
            return;
        }
    };
    state.message = Some(problem);
}

pub fn move_past_neighbor(state: &mut State, side: Side) {
    let Some(item) = item_to_change(state, |rights| rights.order) else {
        return;
    };
    let Some(open) = &mut state.board else {
        return;
    };
    let problem = if !open.board.order_can_change {
        "This board isn't sorted by hand in Jira"
    } else if item.is_subtask() {
        "A subtask can't be placed from here yet"
    } else if let Some(next_to) = neighbor(open, &item.id, side) {
        open.add_change(Change::Rank {
            item: item.id,
            next_to,
            side,
        });
        return;
    } else {
        "There is no card on that side"
    };
    state.message = Some(problem.into());
}

fn neighbor(open: &OpenBoard, item: &ItemId, side: Side) -> Option<ItemId> {
    let column = open.cards().into_iter().nth(open.cursor().column)?;
    let is_subtask = |id: &ItemId| open.last_from_jira(id).is_some_and(Item::is_subtask);
    let mut items: Vec<_> = column.into_iter().map(|card| card.item).collect();
    items.retain(|id| !is_subtask(id));
    let position = items.iter().position(|id| id == item)?;
    let position = match side {
        Side::Before => position.checked_sub(1)?,
        Side::After => position + 1,
    };
    items.get(position).cloned()
}

pub fn show_menu(state: &mut State) {
    if let Some(item) = item_to_change(state, |rights| rights.move_items || rights.order)
        && let Some(open) = &state.board
    {
        state.asking.menus_opened += 1;
        let menu = Menu::new(state.asking.menus_opened, item, &open.board);
        state.windows.push(Window::Move(Box::new(menu)));
    }
}

pub fn move_to_selected_destination(state: &mut State) {
    if let Some(reason) = why_nothing_can_change(state.connection) {
        state.message = Some(reason.into());
        return;
    }
    let Some(Window::Move(menu)) = state.windows.last() else {
        return;
    };
    let Some(destination) = menu.destinations.get(menu.selected) else {
        return;
    };
    let number = menu.item.number.as_str();
    let problem = match state.can_move_to(menu, &destination.target) {
        CanMove::Yes => {
            let change = Change::Move {
                item: menu.item.id.clone(),
                to: destination.target.clone(),
                answers: Vec::new(),
            };
            state.windows.pop();
            on_board(state, |open| {
                open.add_change(change);
            });
            return;
        }
        CanMove::Here => format!("{number} is already there"),
        CanMove::No => "Jira doesn't allow this move".into(),
        CanMove::FirstTo(status) => {
            format!("Jira wants it in {} first", state.status_name(&status))
        }
    };
    state.message = Some(problem);
}

pub fn change_answered(
    state: &mut State,
    sent: SentChange,
    result: Result<Option<StatusId>, ChangeError>,
) {
    let SentChange {
        id,
        session,
        board_session,
    } = sent;
    if board_session != state.asking.board_session {
        return;
    }
    let now = state.now.instant;
    // A sign-in since then must not suffer from what came before it.
    let is_current = session == state.asking.session;
    let error = match result {
        Ok(status) => {
            on_board(state, |open| open.mark_saved(id, status, now));
            return;
        }
        Err(ChangeError::NeedsFields(message, fields)) => {
            open_form(state, id, message, fields);
            return;
        }
        Err(ChangeError::Jira(error)) => error,
    };
    match error {
        JiraError::NoConnection => {
            on_board(state, |open| open.mark_unclear(id, now));
            if is_current {
                asking::handle_no_connection(state);
            }
        }
        JiraError::Unexpected => check_or_give_up(state, id),
        JiraError::SlowDown(time) => {
            on_board(state, |open| open.send_again_later(id));
            if is_current {
                state.connection = Connection::Slowed { until: now + time };
            }
        }
        JiraError::SignedOut => {
            on_board(state, |open| open.send_again_later(id));
            if is_current {
                state.signed_out();
            }
        }
        JiraError::NotAllowed(_) | JiraError::Refused(_) | JiraError::NotFound => {
            take_back(state, id, &error.explain());
        }
    }
}

fn check_or_give_up(state: &mut State, id: ChangeId) {
    let now = state.now.instant;
    let Some(open) = &mut state.board else {
        return;
    };
    if open.count_failure(id) >= MAX_FAILURES {
        take_back(
            state,
            id,
            "Jira failed at it several times. Try it in Jira itself.",
        );
        return;
    }
    open.mark_unclear(id, now);
    state.message = Some("Jira's answer was unclear. The next check shows if it arrived.".into());
}

fn take_back(state: &mut State, id: ChangeId, reason: &str) {
    if let Some(open) = &mut state.board {
        let numbers = open.numbers_of_changing_items();
        let changes = open.take_back(id);
        explain_taken_back(state, &numbers, &changes, reason);
    }
}

pub fn apply_check(state: &mut State, checked: Checked) {
    if let Some(open) = &mut state.board {
        let numbers = open.numbers_of_changing_items();
        let changes = open.apply_check(checked, state.now.instant);
        let reason = "Something else happened in the meantime.";
        explain_taken_back(state, &numbers, &changes, reason);
    }
}

fn explain_taken_back(
    state: &mut State,
    numbers: &HashMap<ItemId, Text>,
    changes: &[Change],
    reason: &str,
) {
    if changes.is_empty() {
        return;
    }
    state.after_saving = None;
    let mut explained = HashSet::new();
    let first_of_each = changes
        .iter()
        .filter(|change| explained.insert(change.item()));
    let sentences = first_of_each.map(|change| {
        let number = numbers.get(change.item()).map_or("An item", Text::as_str);
        let what = match change {
            Change::Move { .. } => "wasn't moved",
            Change::Rank { .. } => "keeps its place",
            Change::AssignToMe { .. } => "was moved, but not assigned to you",
        };
        format!("{number} {what}. ")
    });
    state.message = Some(sentences.collect::<String>() + reason);
    state.message_stays_until = Some(state.now.instant + TIME_TO_NOTICE);
}

fn open_form(state: &mut State, id: ChangeId, message: Text, fields: Vec<Field>) {
    let Some(open) = &mut state.board else {
        return;
    };
    let Some(item) = open.item_of_change(id) else {
        return;
    };
    let number = open.last_from_jira(&item).map(|item| item.number.clone());
    let people = me_and_others(open);
    open.ask_for_fields(id, message.clone(), fields.clone());
    let questions = fields.into_iter().map(|field| {
        let earlier = state.earlier_answers.get(&(item.clone(), field.id.clone()));
        let mut question = FieldQuestion::new(field, &people);
        if let Some(earlier) = earlier {
            question.fill_in(earlier.clone());
        }
        question
    });
    let form = Form {
        change: id,
        number: number.unwrap_or_default(),
        message,
        questions: questions.collect(),
        current: 0,
        problem: None,
    };
    state.open_below_what_i_answer(Window::Form(form));
}

fn me_and_others(open: &OpenBoard) -> Vec<Person> {
    let people = open.items().filter_map(|item| item.person.clone());
    let mut others: Vec<_> = people.filter(|person| person.id != open.me.id).collect();
    others.sort_by(|one, other| (&one.name, &one.id).cmp(&(&other.name, &other.id)));
    others.dedup_by(|one, other| one.id == other.id);
    others.insert(0, open.me.clone());
    others
}

pub fn answer_form_question(state: &mut State) {
    let Some(Window::Form(form)) = state.windows.last_mut() else {
        return;
    };
    let id = form.change;
    if let Some(answers) = form.go_to_next() {
        close_form(state);
        on_board(state, |open| open.add_answers(id, answers));
    }
}

pub fn go_back_in_form(state: &mut State) {
    let Some(Window::Form(form)) = state.windows.last_mut() else {
        return;
    };
    if form.go_to_previous() {
        return;
    }
    let id = form.change;
    close_form(state);
    take_back(state, id, "Your answers are kept until you quit.");
}

fn close_form(state: &mut State) {
    let Some(Window::Form(form)) = state.windows.pop() else {
        return;
    };
    let open = state.board.as_ref();
    let Some(item) = open.and_then(|open| open.item_of_change(form.change)) else {
        return;
    };
    let answers = form.questions.into_iter();
    let answers = answers.map(|question| ((item.clone(), question.field.id), question.input));
    state.earlier_answers.extend(answers);
}

pub fn close_forms_of_gone_changes(state: &mut State) {
    let open = state.board.as_ref();
    let is_asking = |id: ChangeId| {
        let mut pending = open.into_iter().flat_map(OpenBoard::pending);
        pending.any(|pending| pending.id == id && matches!(pending.progress, Progress::Asking(..)))
    };
    state.windows.retain(|window| match window {
        Window::Form(form) => is_asking(form.change),
        Window::Keys { .. }
        | Window::Account { .. }
        | Window::Boards(_)
        | Window::SignIn(_)
        | Window::Card(_)
        | Window::Move(_)
        | Window::KeepInFile(_) => true,
    });
}
