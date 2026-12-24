mod asking;
mod board_list;
mod changes;
#[cfg(test)]
mod changes_tests;
mod form;
mod item_card;
#[cfg(test)]
mod item_card_tests;
mod keys;
mod menu;
#[cfg(test)]
pub mod sample;
mod sign_in;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::time::{Duration, Instant};

use jiff::ZonedDateTime;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::Size;
use rules::{
    BoardId, FieldId, Item, ItemId, KindId, Person, ProjectId, Rights, StatusId, Workflow,
};

use crate::account::{Account, Token};
use crate::board::{ChangeId, OpenBoard};
use crate::change::{Change, Target};
use crate::computer::Remembered;
use crate::jira::{Address, ChangeError, Jira, JiraError, Site, SiteError};
use crate::keys::{Entry, Place};
use crate::text_field::PastedText;

pub use asking::{Answer, Asking, Question};
pub use board_list::BoardList;
pub use changes::{AfterSaving, SentChange};
#[cfg(test)]
pub use form::FieldQuestion;
pub use form::{Form, Input, Pick};
pub use item_card::ItemCard;
pub use menu::{CanMove, Menu};
pub use sign_in::{SignIn, Step};

#[derive(Clone, Debug)]
pub struct Now {
    pub instant: Instant,
    pub time: ZonedDateTime,
}

impl Now {
    pub fn read() -> Self {
        Self {
            instant: Instant::now(),
            time: ZonedDateTime::now(),
        }
    }
}

#[derive(Debug)]
pub struct State {
    pub now: Now,
    pub size: Size,
    pub connection: Connection,
    pub jira: Option<Jira>,
    pub me: Option<Person>,
    pub account: Option<Account>,
    pub sign_in_attempt: Option<SignInAttempt>,
    pub board: Option<OpenBoard>,
    pub start_with_board_list: bool,
    pub next_board: Option<BoardId>,
    pub last_board: Option<BoardId>,
    pub asking: Asking,
    pub workflows: HashMap<(ProjectId, KindId), Option<Workflow>>,
    pub earlier_answers: HashMap<(ItemId, FieldId), Input>,
    pub after_saving: Option<AfterSaving>,
    pub windows: Vec<Window>,
    pub first_of_two_keys: Option<String>,
    pub message: Option<String>,
    pub message_stays_until: Option<Instant>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignInAttempt {
    pub site: Site,
    pub account: Account,
    pub token: Token,
    pub save_when_accepted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connection {
    Connecting,
    Live { checked: Instant },
    Slowed { until: Instant },
    Lost { until: Instant },
    SignedOut,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Window {
    Keys { top: usize },
    Account { top: usize },
    Boards(BoardList),
    SignIn(Box<SignIn>),
    Card(Box<ItemCard>),
    Move(Box<Menu>),
    Form(Form),
    KeepInFile(Token),
}

#[derive(Clone, Debug)]
pub enum Message {
    Key(KeyEvent),
    Paste(PastedText),
    Resize(Size),
    Tick,
    NoTerminal,
    RememberedLoaded(Option<Remembered>, Option<Token>),
    SiteChecked(Address, Result<(), SiteError>),
    SignedIn {
        session: u32,
        result: Result<Box<(Jira, Person)>, JiraError>,
    },
    Answered {
        session: u32,
        question: Question,
        result: Result<Answer, JiraError>,
    },
    ChangeAnswered(SentChange, Result<Option<StatusId>, ChangeError>),
    NoKeychain(Token, Account),
    NotSaved(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    Quit,
    CheckSite(Address),
    Ask(Question),
    Save(ChangeId, Change),
    Keep(Token, Remembered),
    KeepInFile(Token, Remembered),
    KeepNowhere(Remembered),
    Remember(Remembered),
}

impl State {
    pub fn new(now: Now, size: Size) -> Self {
        Self {
            now,
            size,
            connection: Connection::Connecting,
            jira: None,
            me: None,
            account: None,
            sign_in_attempt: None,
            board: None,
            start_with_board_list: false,
            next_board: None,
            last_board: None,
            asking: Asking::default(),
            workflows: HashMap::new(),
            earlier_answers: HashMap::new(),
            after_saving: None,
            windows: Vec::new(),
            first_of_two_keys: None,
            message: None,
            message_stays_until: None,
        }
    }

    pub fn place(&self) -> Place {
        match self.windows.last() {
            None => Place::Board,
            Some(Window::Keys { .. } | Window::Account { .. }) => Place::Reading,
            Some(Window::Boards(_)) => Place::Boards,
            Some(Window::Card(_)) => Place::Card,
            Some(Window::Move(_)) => Place::Menu,
            Some(Window::Form(form)) => match form.question().map(|question| &question.input) {
                Some(Input::Pick(_)) => Place::Choices,
                Some(Input::Text(_)) | None => Place::Text,
            },
            Some(Window::KeepInFile(_)) => Place::Question,
            Some(Window::SignIn(sign_in)) if sign_in.step == Step::Trust => Place::Question,
            Some(Window::SignIn(_)) => Place::Text,
        }
    }

    pub fn time_to_or_since(&self, moment: Instant) -> Duration {
        let ago = self.now.instant.saturating_duration_since(moment);
        ago.max(moment.saturating_duration_since(self.now.instant))
    }

    fn sign_in_window(&mut self) -> Option<&mut SignIn> {
        self.find_window(|window| {
            if let Window::SignIn(sign_in) = window {
                Some(&mut **sign_in)
            } else {
                None
            }
        })
    }

    fn board_list(&mut self) -> Option<&mut BoardList> {
        self.find_window(|window| {
            if let Window::Boards(list) = window {
                Some(list)
            } else {
                None
            }
        })
    }

    fn menu(&mut self) -> Option<&mut Menu> {
        self.find_window(|window| {
            if let Window::Move(menu) = window {
                Some(&mut **menu)
            } else {
                None
            }
        })
    }

    fn find_window<T>(&mut self, pick: fn(&mut Window) -> Option<&mut T>) -> Option<&mut T> {
        self.windows.iter_mut().find_map(pick)
    }

    /// For a window that opens by itself: what I type must not end up in it.
    fn open_below_what_i_answer(&mut self, window: Window) {
        let is_answered = |window: &Window| {
            matches!(
                window,
                Window::Move(_) | Window::Form(_) | Window::SignIn(_) | Window::KeepInFile(_)
            )
        };
        let position = self.windows.iter().position(is_answered);
        let position = position.unwrap_or(self.windows.len());
        self.windows.insert(position, window);
    }

    pub fn count_unsaved(&self) -> usize {
        self.board.as_ref().map_or(0, OpenBoard::count_unsaved)
    }

    fn workflow_of(&self, item: &Item) -> Option<&Workflow> {
        let key = (item.project.clone(), item.kind.id.clone());
        self.workflows.get(&key)?.as_ref()
    }

    pub fn can_move_to(&self, menu: &Menu, target: &Target) -> CanMove {
        let open = self.board.as_ref();
        let rights = open.and_then(|open| open.rights.get(&menu.item.project));
        let may_move = rights.is_none_or(|rights| match target {
            Target::Column(_) | Target::Status(_) => rights.move_items,
            Target::Sprint(_) | Target::Backlog => rights.order,
        });
        if may_move {
            menu.can_move_to(target, self.workflow_of(&menu.item))
        } else {
            CanMove::No
        }
    }

    pub fn status_name(&self, id: &StatusId) -> &str {
        let status = self.board.as_ref().and_then(|open| open.board.status(id));
        status.map_or("another status", |status| status.name.as_str())
    }

    fn to_remember(&self) -> Option<Remembered> {
        Some(Remembered {
            account: self.account.clone()?,
            board: self.last_board.clone(),
        })
    }

    fn signed_out(&mut self) {
        self.connection = Connection::SignedOut;
        self.jira = None;
        self.sign_in_attempt = None;
        self.asking.start_over();
        let problem = "Jira doesn't accept your token any more. Make a new one.";
        if let Some(window) = self.new_sign_in_window(&Token::new(""), Some(problem)) {
            self.open_below_what_i_answer(window);
        }
    }

    fn change_sign_in(&mut self) {
        let attempt = self.sign_in_attempt.take();
        let token = attempt.map_or_else(|| Token::new(""), |attempt| attempt.token);
        self.connection = Connection::SignedOut;
        self.asking.start_over();
        self.windows.extend(self.new_sign_in_window(&token, None));
    }

    fn new_sign_in_window(&self, token: &Token, problem: Option<&str>) -> Option<Window> {
        let account = self.account.as_ref()?;
        let sign_in = SignIn::for_account(account, token, self.now.time.date(), problem);
        Some(Window::SignIn(Box::new(sign_in)))
    }

    fn rights_here(&self) -> Option<&Rights> {
        let open = self.board.as_ref()?;
        open.rights.get(&self.item_in_front()?.project)
    }

    pub fn may_use(&self, entry: &Entry) -> bool {
        let Some((needed, rights)) = entry.needs.zip(self.rights_here()) else {
            return true;
        };
        needed(rights)
    }
}

pub fn update(state: &mut State, message: Message, now: Now) -> Vec<Task> {
    state.now = now;
    let mut tasks = handle_message(state, message);
    changes::close_forms_of_gone_changes(state);
    item_card::refresh_cards(state);
    tasks.extend(changes::leave_when_saved(state));
    show_board_list_if_no_board_is_open(state);
    tasks.extend(asking::start_wanted_questions(state));
    tasks.extend(changes::send_waiting(state));
    tasks
}

fn handle_message(state: &mut State, message: Message) -> Vec<Task> {
    match message {
        Message::Key(event) => keys::press(state, &event),
        Message::Paste(text) => {
            keys::paste(state, &text);
            Vec::new()
        }
        Message::Resize(size) => {
            state.size = size;
            keys::scroll_text(state, 0);
            Vec::new()
        }
        Message::Tick => Vec::new(),
        Message::NoTerminal => vec![Task::Quit],
        Message::RememberedLoaded(remembered, token) => {
            start_with_remembered(state, remembered, token);
            Vec::new()
        }
        Message::SiteChecked(address, answer) => {
            if let Some(sign_in) = state.sign_in_window() {
                sign_in.site_checked(&address, answer);
            }
            Vec::new()
        }
        Message::SignedIn { session, result } => {
            if state.asking.still_counts(session, &Question::SignIn) {
                signed_in(state, result)
            } else {
                Vec::new()
            }
        }
        Message::Answered {
            session,
            question,
            result,
        } => {
            if state.asking.still_counts(session, &question) {
                answered(state, question, result)
            } else {
                Vec::new()
            }
        }
        Message::ChangeAnswered(sent, result) => {
            changes::change_answered(state, sent, result);
            Vec::new()
        }
        Message::NoKeychain(token, account) => {
            ask_to_keep_in_file(state, token, &account);
            Vec::new()
        }
        Message::NotSaved(reason) => {
            state.message = Some(format!("This computer couldn't save it. {reason}"));
            Vec::new()
        }
    }
}

fn ask_to_keep_in_file(state: &mut State, token: Token, account: &Account) {
    if state.account.as_ref() == Some(account) {
        state.open_below_what_i_answer(Window::KeepInFile(token));
    }
}

fn start_with_remembered(state: &mut State, remembered: Option<Remembered>, token: Option<Token>) {
    let Some(Remembered { account, board }) = remembered else {
        state.connection = Connection::SignedOut;
        let sign_in = SignIn::default();
        state.windows.push(Window::SignIn(Box::new(sign_in)));
        return;
    };
    state.account = Some(account.clone());
    state.next_board = board.clone().filter(|_| !state.start_with_board_list);
    state.last_board = board;
    if let (Some(site), Some(token)) = (account.address.atlassian(), &token) {
        state.sign_in_attempt = Some(SignInAttempt {
            site,
            account,
            token: token.clone(),
            save_when_accepted: false,
        });
        return;
    }
    state.connection = Connection::SignedOut;
    let token = token.unwrap_or_else(|| Token::new(""));
    state.windows.extend(state.new_sign_in_window(&token, None));
}

fn signed_in(state: &mut State, result: Result<Box<(Jira, Person)>, JiraError>) -> Vec<Task> {
    let (jira, me) = match result {
        Ok(signed_in) => *signed_in,
        Err(error) => {
            sign_in_refused(state, &error);
            return Vec::new();
        }
    };
    let Some(attempt) = state.sign_in_attempt.take() else {
        return Vec::new();
    };
    let is_same = |old: &Account| {
        old.address == attempt.account.address && old.email == attempt.account.email
    };
    if !state.account.as_ref().is_some_and(is_same) {
        let unsaved = state.count_unsaved();
        if unsaved > 0 {
            let message = format!("Not saved, because this is another account: {unsaved}");
            state.message = Some(message);
        }
        state.board = None;
        state.next_board = None;
        state.last_board = None;
        state.after_saving = None;
        state.earlier_answers.clear();
        state.windows.clear();
    }
    if let Some(open) = &mut state.board {
        open.me = me.clone();
    }
    state.asking.start_over();
    state.jira = Some(jira);
    state.me = Some(me);
    state.account = Some(attempt.account);
    state
        .windows
        .retain(|window| !matches!(window, Window::SignIn(_) | Window::KeepInFile(_)));
    let remembered = state.to_remember().filter(|_| attempt.save_when_accepted);
    remembered
        .map(|remembered| Task::Keep(attempt.token, remembered))
        .into_iter()
        .collect()
}

fn sign_in_refused(state: &mut State, error: &JiraError) {
    if let Some(sign_in) = state.sign_in_window() {
        sign_in.jira_refused(error);
        state.sign_in_attempt = None;
        state.connection = Connection::SignedOut;
        return;
    }
    asking::handle_failure(state, Question::SignIn, error);
}

fn answered(state: &mut State, question: Question, result: Result<Answer, JiraError>) -> Vec<Task> {
    let now = state.now.instant;
    let answer = match result {
        Ok(answer) => answer,
        Err(error) => {
            asking::handle_failure(state, question, &error);
            return Vec::new();
        }
    };
    state.asking.succeeded();
    if state.connection == Connection::Connecting {
        let checked = state.asking.last_checked.unwrap_or(now);
        state.connection = Connection::Live { checked };
    }
    match answer {
        Answer::Boards(names) => board_names_arrived(state, names),
        Answer::BoardDetails(board) => {
            if let Some(list) = state.board_list() {
                list.details.insert(board.id.clone(), *board);
            }
        }
        Answer::Board(board) => return open_board(state, *board),
        Answer::Order(order) => {
            on_board(state, |open| open.order_loaded(order));
            mark_up_to_date(state);
        }
        Answer::Items(asked, items) => on_board(state, |open| open.items_loaded(&asked, items)),
        Answer::Rights(project, rights) => on_board(state, |open| {
            open.rights.insert(project, rights);
        }),
        Answer::Checked(checked) => {
            changes::apply_check(state, checked);
            mark_up_to_date(state);
        }
        Answer::ItemDetails(details) => item_card::details_arrived(state, &details),
        Answer::Moves { menu: id, moves } => {
            if let Some(menu) = state.menu().filter(|menu| menu.id == id) {
                menu.item.status = moves.status;
                menu.allowed_now = Some(moves.moves.into_iter().map(|step| step.to).collect());
            }
        }
        Answer::Workflow(project, kind, workflow) => {
            state.workflows.insert((project, kind), Some(workflow));
        }
    }
    Vec::new()
}

fn board_names_arrived(state: &mut State, names: Vec<crate::jira::BoardName>) {
    if let [only] = names.as_slice()
        && state.board.is_none()
        && state.next_board.is_none()
    {
        state.next_board = Some(only.id.clone());
    }
    if let Some(list) = state.board_list() {
        list.names = Some(names);
    }
}

fn open_board(state: &mut State, board: rules::Board) -> Vec<Task> {
    let Some(me) = state.me.clone() else {
        return Vec::new();
    };
    state.next_board = None;
    state.last_board = Some(board.id.clone());
    state.asking.last_checked = None;
    state.asking.board_session += 1;
    state.workflows.clear();
    state.board = Some(OpenBoard::new(board, me, state.now.instant));
    state
        .windows
        .retain(|window| !matches!(window, Window::Boards(_)));
    state
        .to_remember()
        .map(Task::Remember)
        .into_iter()
        .collect()
}

fn mark_up_to_date(state: &mut State) {
    let checked = state.now.instant;
    state.asking.last_checked = Some(checked);
    if let Connection::Live { .. } = state.connection {
        state.connection = Connection::Live { checked };
    }
}

fn show_board_list_if_no_board_is_open(state: &mut State) {
    let none = state.board.is_none() && state.next_board.is_none();
    if state.jira.is_some() && none && state.board_list().is_none() {
        let list = Window::Boards(BoardList::default());
        state.windows.insert(0, list);
    }
}

fn on_board(state: &mut State, change: impl FnOnce(&mut OpenBoard)) {
    if let Some(board) = &mut state.board {
        change(board);
    }
}
