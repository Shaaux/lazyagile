//! What to ask Jira, and when. After every message it looks at what is
//! missing, so nothing has to remember to ask again after a failure.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use rules::{Board, BoardId, Item, ItemId, Kind, KindId, ProjectId, Rights, Workflow};

use super::{Connection, Menu, State, Task, Window, item_card};
use crate::board::{Checked, OpenBoard, Progress};
use crate::jira::{BoardName, Details, JiraError, Moves};
use crate::screen;

const TIME_BETWEEN_CHECKS: Duration = Duration::from_secs(10);
const REST_AFTER_REFUSAL: Duration = Duration::from_secs(60);
const WAIT: (Duration, Duration) = (Duration::from_secs(10), Duration::from_secs(60));
const ITEMS_PER_REQUEST: usize = 100;
const MAX_LARGE_AT_ONCE: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    SignIn,
    Boards,
    BoardDetails(BoardId),
    Board(BoardId),
    Order,
    Items(Vec<ItemId>),
    Rights(ProjectId),
    ItemDetails(ItemId),
    Moves {
        menu: u32,
        item: ItemId,
    },
    Workflow(ProjectId, Kind),
    Check {
        known: HashSet<ItemId>,
        changed_by_me: Vec<ItemId>,
        minutes_back: u32,
    },
}

#[derive(Clone, Debug)]
pub enum Answer {
    Boards(Vec<BoardName>),
    BoardDetails(Box<Board>),
    Board(Box<Board>),
    Order(Vec<ItemId>),
    Items(Vec<ItemId>, Vec<Item>),
    Rights(ProjectId, Rights),
    Checked(Checked),
    ItemDetails(Box<Details>),
    Moves { menu: u32, moves: Moves },
    Workflow(ProjectId, KindId, Workflow),
}

#[derive(Debug, Default)]
pub struct Asking {
    /// Goes up when I sign in or open another board. Answers from before
    /// that are ignored.
    pub session: u32,
    pub board_session: u32,
    pub menus_opened: u32,
    pub last_checked: Option<Instant>,
    underway: Vec<Question>,
    resting: Vec<(Question, Instant)>,
    failures: u32,
}

impl Asking {
    pub fn start_over(&mut self) {
        self.session += 1;
        self.underway.clear();
        self.resting.clear();
    }

    pub fn still_counts(&mut self, session: u32, question: &Question) -> bool {
        if session != self.session {
            return false;
        }
        self.underway.retain(|other| other != question);
        true
    }

    pub fn succeeded(&mut self) {
        self.failures = 0;
    }

    pub fn ask_again_later(&mut self, question: Question, now: Instant) {
        self.resting.push((question, now + REST_AFTER_REFUSAL));
    }

    pub fn next_try(&mut self, now: Instant) -> Instant {
        let (first, longest) = WAIT;
        let factor = 2_u32.saturating_pow(self.failures);
        self.failures += 1;
        now + first.saturating_mul(factor).min(longest)
    }

    fn may_start(&self, question: &Question) -> bool {
        let is_check = |question: &Question| matches!(question, Question::Check { .. });
        let is_same = |other: &Question| question == other || is_check(question) && is_check(other);
        let is_large = |question: &Question| {
            matches!(question, Question::Items(_) | Question::BoardDetails(_))
        };
        let full =
            self.underway.iter().filter(|other| is_large(other)).count() >= MAX_LARGE_AT_ONCE;
        !(self.underway.iter().any(is_same)
            || self.resting.iter().any(|(other, _)| is_same(other))
            || is_large(question) && full)
    }

    pub fn has_failed(&self, question: &Question) -> bool {
        self.resting.iter().any(|(other, _)| other == question)
    }

    fn items_underway(&self) -> HashSet<&ItemId> {
        let items = self.underway.iter().filter_map(|question| {
            if let Question::Items(ids) = question {
                Some(ids)
            } else {
                None
            }
        });
        items.flatten().collect()
    }
}

pub fn start_wanted_questions(state: &mut State) -> Vec<Task> {
    let now = state.now.instant;
    match state.connection {
        Connection::SignedOut => return Vec::new(),
        Connection::Slowed { until } | Connection::Lost { until } if until > now => {
            return Vec::new();
        }
        Connection::Slowed { .. } | Connection::Lost { .. } => {
            state.connection = Connection::Connecting;
        }
        Connection::Connecting | Connection::Live { .. } => {}
    }
    state.asking.resting.retain(|(_, until)| *until > now);
    let mut tasks = Vec::new();
    for question in wanted_questions(state) {
        if state.asking.may_start(&question) {
            state.asking.underway.push(question.clone());
            tasks.push(Task::Ask(question));
        }
    }
    tasks
}

fn wanted_questions(state: &State) -> Vec<Question> {
    if state.jira.is_none() {
        return state
            .sign_in_attempt
            .iter()
            .map(|_| Question::SignIn)
            .collect();
    }
    let mut wanted = Vec::new();
    for window in &state.windows {
        if let Window::Boards(list) = window {
            if list.names.is_none() {
                wanted.push(Question::Boards);
            }
            let room = screen::boards_that_fit(state.size);
            let ids = list.visible_without_details(room);
            wanted.extend(ids.into_iter().map(Question::BoardDetails));
        }
        if let Window::Card(card) = window
            && state.needs_details(card)
        {
            wanted.push(Question::ItemDetails(card.item.id.clone()));
        }
        if let Window::Move(menu) = window {
            wanted.extend(questions_about_menu(menu, state));
        }
    }
    wanted.extend(state.next_board.clone().map(Question::Board));
    if let Some(board) = &state.board {
        wanted.extend(questions_about_board(
            board,
            &state.asking,
            state.now.instant,
        ));
    }
    wanted
}

fn questions_about_menu(menu: &Menu, state: &State) -> Vec<Question> {
    let mut wanted = Vec::new();
    let item = &menu.item;
    let is_changing = |open: &OpenBoard| open.has_unsaved_change(&item.id);
    if menu.allowed_now.is_none() && !state.board.as_ref().is_some_and(is_changing) {
        wanted.push(Question::Moves {
            menu: menu.id,
            item: item.id.clone(),
        });
    }
    let workflow = (item.project.clone(), item.kind.id.clone());
    if !state.workflows.contains_key(&workflow) {
        wanted.push(Question::Workflow(item.project.clone(), item.kind.clone()));
    }
    wanted
}

fn questions_about_board(board: &OpenBoard, asking: &Asking, now: Instant) -> Vec<Question> {
    let Some(checked) = asking.last_checked else {
        return vec![Question::Order];
    };
    let underway = asking.items_underway();
    let mut missing = board.missing_item_ids();
    missing.retain(|id| !underway.contains(id));
    let mut wanted: Vec<_> = missing
        .chunks(ITEMS_PER_REQUEST)
        .map(|ids| Question::Items(ids.to_vec()))
        .collect();
    let mut projects = HashSet::new();
    for item in board.items() {
        if !board.rights.contains_key(&item.project) && projects.insert(&item.project) {
            wanted.push(Question::Rights(item.project.clone()));
        }
    }
    if now >= checked + TIME_BETWEEN_CHECKS {
        wanted.push(Question::Check {
            known: board.known_item_ids(),
            changed_by_me: changed_by_me(board),
            minutes_back: minutes_to_search_back(
                now.saturating_duration_since(board.up_to_date_since()),
            ),
        });
    }
    wanted
}

fn changed_by_me(board: &OpenBoard) -> Vec<ItemId> {
    let mut items = Vec::new();
    for pending in board.pending() {
        let item = pending.change.item();
        let may_have_arrived = matches!(
            pending.progress,
            Progress::Saved { .. } | Progress::Unclear { .. }
        );
        if may_have_arrived && !items.contains(item) {
            items.push(item.clone());
        }
    }
    items
}

/// Jira searches by the minute, so one more makes sure nothing is missed.
fn minutes_to_search_back(since: Duration) -> u32 {
    u32::try_from(since.as_secs().div_ceil(60)).map_or(u32::MAX, |minutes| minutes + 1)
}

pub fn handle_no_connection(state: &mut State) {
    // Other requests fail at the same moment. That counts once.
    if !matches!(state.connection, Connection::Lost { .. }) {
        let until = state.asking.next_try(state.now.instant);
        state.connection = Connection::Lost { until };
    }
}

pub fn handle_failure(state: &mut State, question: Question, error: &JiraError) {
    let now = state.now.instant;
    match error {
        JiraError::NoConnection => handle_no_connection(state),
        JiraError::SlowDown(time) => {
            state.connection = Connection::Slowed { until: now + *time };
        }
        JiraError::SignedOut => state.signed_out(),
        JiraError::NotAllowed(_)
        | JiraError::Refused(_)
        | JiraError::NotFound
        | JiraError::Unexpected => {
            let is_final = *error != JiraError::Unexpected;
            if let (Question::Workflow(project, kind), true) = (&question, is_final) {
                // Not everyone may see it, and the menu works without it too.
                let workflow = (project.clone(), kind.id.clone());
                state.workflows.insert(workflow, None);
            } else if let (Question::ItemDetails(item), JiraError::NotFound) = (&question, error) {
                item_card::close_card_of_gone_item(state, item);
            } else if matches!(question, Question::Board(_)) && is_final {
                state.next_board = None;
                state.message = Some(format!(
                    "This board can't be opened. {} Pick another one",
                    error.explain()
                ));
            } else {
                state.asking.ask_again_later(question, now);
                state.message = Some(error.explain());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_minutes_to_look_back() {
        let of = |seconds| minutes_to_search_back(Duration::from_secs(seconds));

        assert_eq!([0, 1, 60, 61, 600].map(of), [1, 2, 2, 3, 11]);
        assert_eq!(of(u64::MAX), u32::MAX);
    }

    #[test]
    fn waits_longer_after_every_failure() {
        let now = Instant::now();
        let mut asking = Asking::default();
        let mut wait = || (asking.next_try(now) - now).as_secs();

        assert_eq!([wait(), wait(), wait(), wait()], [10, 20, 40, 60]);
        for _ in 0..40 {
            assert_eq!(wait(), 60);
        }
        asking.succeeded();
        assert_eq!((asking.next_try(now) - now).as_secs(), 10);
    }

    #[test]
    fn a_few_big_questions_run_at_the_same_time() {
        let items = |id: usize| Question::Items(vec![ItemId::new(id.to_string())]);
        let mut asking = Asking {
            underway: (1..MAX_LARGE_AT_ONCE).map(items).collect(),
            ..Asking::default()
        };
        assert!(asking.may_start(&items(8)));
        assert!(!asking.may_start(&items(1)));

        asking.underway.push(items(9));

        assert!(!asking.may_start(&items(8)));
        assert!(!asking.may_start(&Question::BoardDetails(BoardId::new("7"))));
        assert!(asking.may_start(&Question::Order));
    }
}
