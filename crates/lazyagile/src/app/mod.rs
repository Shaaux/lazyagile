use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use rules::Board;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::account::Token;
use crate::board::ChangeId;
use crate::change::Change;
use crate::computer::{Computer, Remembered};
use crate::jira::{Jira, JiraError};
use crate::state::{Answer, Message, Now, Question, SentChange, State, Task, Window, update};

const MAX_TIME_TO_SAVE: Duration = Duration::from_secs(3);

/// Work for the keychain and the settings file. Either can keep us waiting,
/// so they have their own thread, which does one thing after another.
#[derive(Debug)]
enum Job {
    Read,
    Keep(Token, Remembered),
    KeepInFile(Token, Remembered),
    KeepNowhere(Remembered),
    Remember(Remembered),
}

#[derive(Debug)]
pub struct App {
    pub state: State,
    sender: UnboundedSender<Message>,
    messages: UnboundedReceiver<Message>,
    jobs: mpsc::Sender<Job>,
    unfinished_saves: usize,
    save_finished: mpsc::Receiver<()>,
}

impl App {
    pub fn new(state: State, computer: impl FnOnce() -> Computer + Send + 'static) -> Self {
        let (sender, messages) = unbounded_channel();
        let (jobs, to_do) = mpsc::channel();
        let (report_saved, save_finished) = mpsc::channel();
        let answers = sender.clone();
        thread::spawn(move || {
            let computer = computer();
            for job in to_do {
                let is_save = !matches!(job, Job::Read);
                if let Some(message) = do_job(&computer, job) {
                    answers.send(message).ok();
                }
                if is_save {
                    report_saved.send(()).ok();
                }
            }
        });
        jobs.send(Job::Read).ok();
        Self {
            state,
            sender,
            messages,
            jobs,
            unfinished_saves: 0,
            save_finished,
        }
    }

    pub fn sender(&self) -> UnboundedSender<Message> {
        self.sender.clone()
    }

    pub async fn next(&mut self) -> bool {
        let mut next = self.messages.recv().await;
        while let Some(message) = next {
            for task in update(&mut self.state, message, Now::read()) {
                if task == Task::Quit {
                    return false;
                }
                self.start_task(task);
            }
            next = self.messages.try_recv().ok();
        }
        true
    }

    pub fn finish_saving(mut self) -> Result<(), String> {
        let deadline = Instant::now() + MAX_TIME_TO_SAVE;
        for _ in 0..self.unfinished_saves {
            let time_left = deadline.saturating_duration_since(Instant::now());
            if self.save_finished.recv_timeout(time_left).is_err() {
                return Err("Saving took too long.".into());
            }
        }
        let is_undecided = |window: &Window| matches!(window, Window::KeepInFile(_));
        let mut token_is_lost = self.state.windows.iter().any(is_undecided);
        while let Ok(message) = self.messages.try_recv() {
            if let Message::NotSaved(reason) = message {
                return Err(reason);
            }
            token_is_lost |= matches!(message, Message::NoKeychain(..));
        }
        if token_is_lost {
            return Err("Lazyagile asks for your token next time.".into());
        }
        Ok(())
    }

    fn start_task(&mut self, task: Task) {
        match task {
            Task::Quit => {}
            Task::CheckSite(address) => {
                let sender = self.sender.clone();
                tokio::spawn(async move {
                    let answer = address.check_is_jira_cloud().await;
                    sender.send(Message::SiteChecked(address, answer)).ok();
                });
            }
            Task::Ask(Question::SignIn) => self.sign_in(),
            Task::Ask(question) => self.ask(question),
            Task::Save(id, change) => self.send_change(id, change),
            Task::Keep(token, remembered) => self.save(Job::Keep(token, remembered)),
            Task::KeepInFile(token, remembered) => self.save(Job::KeepInFile(token, remembered)),
            Task::KeepNowhere(remembered) => self.save(Job::KeepNowhere(remembered)),
            Task::Remember(remembered) => self.save(Job::Remember(remembered)),
        }
    }

    fn save(&mut self, job: Job) {
        self.unfinished_saves += 1;
        self.jobs.send(job).ok();
    }

    fn sign_in(&self) {
        let Some(attempt) = self.state.sign_in_attempt.clone() else {
            return;
        };
        let (sender, session) = (self.sender.clone(), self.state.asking.session);
        tokio::spawn(async move {
            let result = Jira::sign_in(attempt.site, attempt.account.email, attempt.token).await;
            let result = result.map(Box::new);
            sender.send(Message::SignedIn { session, result }).ok();
        });
    }

    fn send_change(&self, id: ChangeId, change: Change) {
        let (Some(jira), Some(open)) = (self.state.jira.clone(), &self.state.board) else {
            return;
        };
        let (board, me) = (open.board.clone(), open.me.clone());
        let (sender, asking) = (self.sender.clone(), &self.state.asking);
        let sent = SentChange {
            id,
            session: asking.session,
            board_session: asking.board_session,
        };
        tokio::spawn(async move {
            let result = jira.save(&change, &board, &me).await;
            sender.send(Message::ChangeAnswered(sent, result)).ok();
        });
    }

    fn ask(&self, question: Question) {
        let Some(jira) = self.state.jira.clone() else {
            return;
        };
        let board = self.state.board.as_ref().map(|open| open.board.clone());
        let (sender, session) = (self.sender.clone(), self.state.asking.session);
        tokio::spawn(async move {
            let result = ask_jira(&jira, board, question.clone()).await;
            let message = Message::Answered {
                session,
                question,
                result,
            };
            sender.send(message).ok();
        });
    }
}

async fn ask_jira(
    jira: &Jira,
    board: Option<Board>,
    question: Question,
) -> Result<Answer, JiraError> {
    let board = board.ok_or(JiraError::Unexpected);
    Ok(match question {
        Question::SignIn => return Err(JiraError::Unexpected),
        Question::Boards => Answer::Boards(jira.boards().await?),
        Question::BoardDetails(id) => Answer::BoardDetails(Box::new(jira.board(&id).await?)),
        Question::Board(id) => Answer::Board(Box::new(jira.board(&id).await?)),
        Question::Order => Answer::Order(jira.item_ids(&board?).await?),
        Question::Items(ids) => {
            let items = jira.items(&ids, &board?).await?;
            Answer::Items(ids, items)
        }
        Question::Rights(project) => {
            let rights = jira.rights(&project).await?;
            Answer::Rights(project, rights)
        }
        Question::ItemDetails(item) => {
            let details = jira.details(&item, &board?).await?;
            Answer::ItemDetails(Box::new(details))
        }
        Question::Moves { menu, item } => {
            let moves = jira.moves(&item).await?;
            Answer::Moves { menu, moves }
        }
        Question::Workflow(project, kind) => {
            let workflow = jira.workflow(&project, &kind).await?;
            Answer::Workflow(project, kind.id, workflow)
        }
        Question::Check {
            known,
            changed_by_me,
            minutes_back,
        } => {
            let board = board?;
            let check = jira.check(&board, &known, &changed_by_me, minutes_back);
            Answer::Checked(check.await?)
        }
    })
}

fn do_job(computer: &Computer, job: Job) -> Option<Message> {
    let saved = match job {
        Job::Read => {
            let remembered = computer.load_remembered();
            let token = remembered
                .as_ref()
                .and_then(|remembered| computer.load_token(&remembered.account));
            return Some(Message::RememberedLoaded(remembered, token));
        }
        Job::Keep(token, remembered) => {
            let account = &remembered.account;
            if computer.keep_token_in_keychain(account, &token) {
                computer.remember(&remembered)
            } else if computer.has_token_in_file(account) {
                computer
                    .keep_token_in_file(account, &token)
                    .and_then(|()| computer.remember(&remembered))
            } else if let Err(error) = computer.remember(&remembered) {
                Err(error)
            } else {
                return Some(Message::NoKeychain(token, remembered.account));
            }
        }
        Job::KeepInFile(token, remembered) => computer
            .keep_token_in_file(&remembered.account, &token)
            .and_then(|()| computer.remember(&remembered)),
        Job::KeepNowhere(remembered) => computer
            .forget_token_in_file()
            .and_then(|()| computer.remember(&remembered)),
        Job::Remember(remembered) => computer.remember(&remembered),
    };
    saved
        .err()
        .map(|error| Message::NotSaved(error.to_string()))
}

#[cfg(test)]
mod tests;
