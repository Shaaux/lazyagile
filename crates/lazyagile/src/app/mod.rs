use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rules::Board;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::account::Token;
use crate::computer::{Computer, Remembered};
use crate::jira::{Jira, JiraError};
use crate::state::{Answer, Message, Now, Question, State, Task, update};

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
    finished: mpsc::Receiver<()>,
}

impl App {
    pub fn new(state: State, computer: impl FnOnce() -> Computer + Send + 'static) -> Self {
        let (sender, messages) = unbounded_channel();
        let (jobs, to_do) = mpsc::channel();
        let (finishing, finished) = mpsc::channel();
        let answers = sender.clone();
        thread::spawn(move || {
            let computer = computer();
            for job in to_do {
                if let Some(message) = do_job(&computer, job) {
                    answers.send(message).ok();
                }
            }
            finishing.send(()).ok();
        });
        jobs.send(Job::Read).ok();
        Self {
            state,
            sender,
            messages,
            jobs,
            finished,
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
        drop(self.jobs);
        if self.finished.recv_timeout(MAX_TIME_TO_SAVE).is_err() {
            return Err("Saving took too long.".into());
        }
        while let Ok(message) = self.messages.try_recv() {
            if let Message::NotSaved(reason) = message {
                return Err(reason);
            }
        }
        Ok(())
    }

    fn start_task(&self, task: Task) {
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
            Task::Keep(token, remembered) => self.save(Job::Keep(token, remembered)),
            Task::KeepInFile(token, remembered) => self.save(Job::KeepInFile(token, remembered)),
            Task::KeepNowhere(remembered) => self.save(Job::KeepNowhere(remembered)),
            Task::Remember(remembered) => self.save(Job::Remember(remembered)),
        }
    }

    fn save(&self, job: Job) {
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
        Question::Details(id) => Answer::Details(Box::new(jira.board(&id).await?)),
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
        Question::Check {
            known,
            minutes_back,
        } => Answer::Checked(jira.check(&board?, &known, &[], minutes_back).await?),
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
            if !computer.keep_token_in_keychain(&remembered.account, &token) {
                return Some(Message::NoKeychain(token, remembered.account));
            }
            computer.remember(&remembered)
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
