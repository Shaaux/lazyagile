use jiff::civil::Date;

use crate::account::{Account, Token};
use crate::jira::{Address, JiraError, Site, SiteError};
use crate::state::SignInAttempt;
use crate::text_field::TextField;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Address,
    Trust,
    Email,
    Token,
    Expires,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignIn {
    pub step: Step,
    pub address: TextField,
    pub email: TextField,
    pub token: TextField,
    pub token_was_kept: bool,
    pub expires: TextField,
    pub address_in_question: Option<Address>,
    pub site: Option<Site>,
    pub problem: Option<String>,
    pub waiting: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    CheckSite(Address),
    SignIn(SignInAttempt),
}

impl SignIn {
    pub fn for_account(
        account: &Account,
        token: &Token,
        today: Date,
        problem: Option<&str>,
    ) -> Self {
        let site = account.address.atlassian();
        let still_valid = Some(account.expires).filter(|expires| *expires > today);
        Self {
            step: if site.is_some() {
                Step::Token
            } else {
                Step::Trust
            },
            address: TextField::new(account.address.host()),
            email: TextField::new(&*account.email),
            token: still_valid.map_or_else(TextField::default, |_| TextField::new(token.secret())),
            token_was_kept: still_valid.is_some() && !token.secret().is_empty(),
            expires: still_valid
                .map_or_else(TextField::default, |date| TextField::new(date.to_string())),
            address_in_question: Some(account.address.clone()),
            site,
            problem: problem.map(Into::into),
            waiting: false,
        }
    }

    pub fn host(&self) -> &str {
        self.address_in_question.as_ref().map_or("", Address::host)
    }

    pub fn active_field(&mut self) -> Option<&mut TextField> {
        if self.waiting {
            return None;
        }
        match self.step {
            Step::Address => Some(&mut self.address),
            Step::Trust => None,
            Step::Email => Some(&mut self.email),
            Step::Token => Some(&mut self.token),
            Step::Expires => Some(&mut self.expires),
        }
    }

    pub fn enter(&mut self, today: Date) -> Option<Request> {
        if self.waiting {
            return None;
        }
        self.problem = None;
        match self.step {
            Step::Address => return self.enter_address(),
            Step::Trust => return self.trust_site(today),
            Step::Email if self.email.text().trim().contains('@') => self.step = Step::Token,
            Step::Email => self.show_problem("Type the email of your Atlassian account."),
            Step::Token if self.token.text().trim().is_empty() => {
                self.show_problem("Paste a token.");
            }
            Step::Token => {
                self.token_was_kept = false;
                self.step = Step::Expires;
            }
            Step::Expires => return self.enter_date(today),
        }
        None
    }

    fn trust_site(&mut self, today: Date) -> Option<Request> {
        self.site = self
            .address_in_question
            .clone()
            .map(Address::confirmed_by_user);
        self.step = Step::Email;
        if self.token_was_kept {
            return self.enter_date(today);
        }
        None
    }

    fn enter_address(&mut self) -> Option<Request> {
        let Ok(address) = Address::read(&self.address.text()) else {
            self.show_problem("This isn't an address. It looks like acme.atlassian.net.");
            return None;
        };
        if self.address_in_question.as_ref() != Some(&address) {
            self.forget_token();
        }
        self.site = None;
        self.address_in_question = Some(address.clone());
        self.waiting = true;
        Some(Request::CheckSite(address))
    }

    fn enter_date(&mut self, today: Date) -> Option<Request> {
        let Ok(expires) = self.expires.text().trim().parse::<Date>() else {
            self.show_problem("Type it as year, month and day, such as 2027-03-01.");
            return None;
        };
        if expires <= today {
            self.show_problem(
                "The token has to be valid after today. Type its new date, or go back with esc.",
            );
            return None;
        }
        let site = self.site.clone()?;
        let account = Account {
            address: site.address().clone(),
            email: self.email.text().trim().to_owned(),
            expires,
        };
        self.waiting = true;
        Some(Request::SignIn(SignInAttempt {
            site,
            account,
            token: Token::new(&self.token.text()),
            save_when_accepted: !self.token_was_kept,
        }))
    }

    pub fn back(&mut self) -> bool {
        self.problem = None;
        if self.waiting {
            self.waiting = false;
            return true;
        }
        self.step = match self.step {
            Step::Address => return false,
            Step::Trust | Step::Email => Step::Address,
            Step::Token => Step::Email,
            Step::Expires => Step::Token,
        };
        true
    }

    pub fn site_checked(&mut self, address: &Address, answer: Result<(), SiteError>) {
        if !self.waiting
            || self.step != Step::Address
            || self.address_in_question.as_ref() != Some(address)
        {
            return;
        }
        self.waiting = false;
        let host = self.host().to_owned();
        match answer {
            Ok(()) => {
                self.site = address.atlassian();
                self.step = if self.site.is_some() {
                    Step::Email
                } else {
                    Step::Trust
                };
            }
            Err(SiteError::NoAnswer) => self.show_problem(&format!(
                "{host} doesn't answer. Is the address right, and are you online?"
            )),
            Err(SiteError::NotAnAddress | SiteError::NotJiraCloud) => {
                self.show_problem(&format!("{host} isn't a site of Jira Cloud."));
            }
        }
    }

    pub fn jira_refused(&mut self, error: &JiraError) {
        self.waiting = false;
        if *error == JiraError::SignedOut {
            self.step = Step::Email;
            self.forget_token();
            self.show_problem("Jira refused this. The email or the token is wrong.");
            return;
        }
        self.show_problem(&format!("{} enter tries again.", error.explain()));
    }

    fn forget_token(&mut self) {
        self.token = TextField::default();
        self.token_was_kept = false;
    }

    fn show_problem(&mut self, problem: &str) {
        self.problem = Some(problem.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rules::Text;

    use super::*;

    const TODAY: Date = Date::constant(2026, 12, 24);

    fn address(typed: &str) -> Address {
        Address::read(typed).unwrap()
    }

    fn at(step: Step) -> SignIn {
        SignIn {
            step,
            address: TextField::new("acme.atlassian.net"),
            email: TextField::new("me@acme.test"),
            token: TextField::new("secret"),
            expires: TextField::new("2027-03-01"),
            address_in_question: Some(address("acme.atlassian.net")),
            site: address("acme.atlassian.net").atlassian(),
            ..SignIn::default()
        }
    }

    fn enter(step: Step, answer: &str) -> (Step, Option<String>) {
        let mut sign_in = at(step);
        *sign_in.active_field().unwrap() = TextField::new(answer);
        assert_eq!(sign_in.enter(TODAY), None);
        (sign_in.step, sign_in.problem)
    }

    #[test]
    fn asks_the_site_before_anything_else() {
        let mut sign_in = at(Step::Address);
        let request = sign_in.enter(TODAY);

        let asked = address("acme.atlassian.net");
        assert_eq!(request, Some(Request::CheckSite(asked.clone())));
        assert_eq!(sign_in.enter(TODAY), None);
        assert_eq!(sign_in.active_field(), None);
        sign_in.site_checked(&asked, Ok(()));

        assert_eq!((sign_in.step, sign_in.waiting), (Step::Email, false));
    }

    #[test]
    fn asks_whether_to_trust_another_site() {
        let mut sign_in = at(Step::Address);
        sign_in.address = TextField::new("jira.acme.com");
        sign_in.enter(TODAY);
        sign_in.site_checked(&address("jira.acme.com"), Ok(()));

        assert_eq!(
            (sign_in.step, sign_in.host()),
            (Step::Trust, "jira.acme.com")
        );
        assert_eq!(sign_in.active_field(), None);
        assert_eq!(sign_in.site, None);
        sign_in.enter(TODAY);
        assert_eq!(sign_in.step, Step::Email);
        let trusted = sign_in.site.unwrap();
        assert_eq!(trusted.address().host(), "jira.acme.com");
    }

    #[test]
    fn a_trusted_site_does_not_make_the_next_one_trusted() {
        let mut sign_in = at(Step::Address);
        sign_in.address = TextField::new("jira.acme.com");

        sign_in.enter(TODAY);
        sign_in.site_checked(&address("jira.acme.com"), Ok(()));

        assert_eq!((sign_in.step, sign_in.site), (Step::Trust, None));
    }

    #[test]
    fn a_token_is_forgotten_when_the_address_becomes_another_one() {
        let token_after = |typed| {
            let mut sign_in = at(Step::Address);
            sign_in.address = TextField::new(typed);
            sign_in.enter(TODAY);
            sign_in.token.text()
        };

        assert_eq!(token_after("https://acme.atlassian.net/"), "secret");
        assert_eq!(token_after("other.atlassian.net"), "");
    }

    #[test]
    fn says_what_is_wrong_with_a_site() {
        let problem = |error| {
            let mut sign_in = at(Step::Address);
            sign_in.enter(TODAY);
            sign_in.site_checked(&address("acme.atlassian.net"), Err(error));
            assert_eq!((sign_in.step, sign_in.waiting), (Step::Address, false));
            sign_in.problem.unwrap()
        };

        assert!(problem(SiteError::NoAnswer).contains("doesn't answer"));
        assert!(problem(SiteError::NotJiraCloud).contains("isn't a site of Jira Cloud"));
    }

    #[test]
    fn ignores_an_answer_it_no_longer_waits_for() {
        let mut other = at(Step::Address);
        other.enter(TODAY);
        other.site_checked(&address("other.atlassian.net"), Ok(()));
        assert_eq!((other.step, other.waiting), (Step::Address, true));

        let mut stopped = at(Step::Address);
        stopped.enter(TODAY);
        assert!(stopped.back());
        stopped.site_checked(&address("acme.atlassian.net"), Ok(()));
        assert_eq!(stopped.step, Step::Address);

        let mut later = at(Step::Expires);
        later.enter(TODAY);
        later.site_checked(&address("acme.atlassian.net"), Ok(()));
        assert_eq!((later.step, later.waiting), (Step::Expires, true));
    }

    #[test]
    fn refuses_answers_that_cannot_be_right() {
        let problem = |step, answer| {
            let (now, problem) = enter(step, answer);
            assert_eq!(now, step);
            problem.unwrap()
        };

        assert!(problem(Step::Address, "acme").contains("isn't an address"));
        assert!(problem(Step::Email, "me").contains("email"));
        assert!(problem(Step::Token, "  ").contains("token"));
        assert!(problem(Step::Expires, "1 March").contains("2027-03-01"));
        assert!(problem(Step::Expires, "2026-12-24").contains("after today"));
        assert_eq!(enter(Step::Email, " me@acme.test"), (Step::Token, None));
        assert_eq!(enter(Step::Token, "secret"), (Step::Expires, None));
    }

    #[test]
    fn signs_in_with_every_answer() {
        let mut sign_in = at(Step::Expires);
        sign_in.token = TextField::new(" secret ");
        sign_in.expires = TextField::new("2026-12-25");
        let account = Account {
            address: address("acme.atlassian.net"),
            email: "me@acme.test".into(),
            expires: Date::constant(2026, 12, 25),
        };

        let request = sign_in.enter(TODAY);

        let expected = Request::SignIn(SignInAttempt {
            site: account.address.atlassian().unwrap(),
            account,
            token: Token::new("secret"),
            save_when_accepted: true,
        });
        assert_eq!(request, Some(expected));
        assert!(sign_in.waiting);
    }

    #[test]
    fn goes_back_one_question_at_a_time() {
        let mut sign_in = at(Step::Expires);
        let mut steps = Vec::new();
        for _ in 0..3 {
            assert!(sign_in.back());
            steps.push(sign_in.step);
        }
        assert!(!sign_in.back());

        assert_eq!(steps, [Step::Token, Step::Email, Step::Address]);
        assert_eq!(sign_in.token.text(), "secret");
        let mut trust = at(Step::Trust);
        trust.back();
        assert_eq!(trust.step, Step::Address);
    }

    #[test]
    fn says_why_jira_did_not_let_me_in() {
        let refused = |error: JiraError| {
            let mut sign_in = at(Step::Expires);
            sign_in.enter(TODAY);
            sign_in.jira_refused(&error);
            assert!(!sign_in.waiting);
            (sign_in.step, sign_in.problem.unwrap())
        };

        let (step, problem) = refused(JiraError::SignedOut);
        assert_eq!(step, Step::Email);
        assert!(problem.contains("email or the token"));
        for (error, text) in [
            (JiraError::NoConnection, "No connection"),
            (JiraError::SlowDown(Duration::from_secs(20)), "20"),
            (JiraError::NotAllowed(Text::clean("Not you.")), "Not you."),
        ] {
            let (step, problem) = refused(error);
            assert_eq!(step, Step::Expires);
            assert!(problem.contains(text) && problem.ends_with("tries again."));
        }
    }

    #[test]
    fn asks_only_for_the_token_when_it_expired() {
        let Some(Request::SignIn(first)) = at(Step::Expires).enter(TODAY) else {
            panic!("it should sign in");
        };
        let mut again =
            SignIn::for_account(&first.account, &Token::new(""), TODAY, Some("expired"));

        assert_eq!(
            (again.step, again.token.text()),
            (Step::Token, String::new())
        );
        assert_eq!(again.problem.as_deref(), Some("expired"));
        again.token.insert("new");
        again.enter(TODAY);
        let request = again.enter(TODAY);
        let expected = Request::SignIn(SignInAttempt {
            token: Token::new("new"),
            ..first
        });
        assert_eq!(request, Some(expected));
    }

    #[test]
    fn a_date_that_passed_is_not_filled_in_again() {
        let account = |expires| Account {
            address: address("acme.atlassian.net"),
            email: "me@acme.test".into(),
            expires,
        };
        let filled_in = |expires| {
            let token = Token::new("");
            let sign_in = SignIn::for_account(&account(expires), &token, TODAY, None);
            sign_in.expires.text()
        };

        assert_eq!(filled_in(TODAY), "");
        assert_eq!(filled_in(Date::constant(2026, 12, 25)), "2026-12-25");
    }

    #[test]
    fn a_refused_token_makes_room_for_another() {
        let mut sign_in = at(Step::Expires);
        sign_in.enter(TODAY);

        sign_in.jira_refused(&JiraError::SignedOut);

        assert_eq!(sign_in.token.text(), "");
    }

    #[test]
    fn a_kept_token_whose_date_passed_is_not_filled_in_again() {
        let account = Account {
            address: address("jira.acme.com"),
            email: "me@acme.test".into(),
            expires: TODAY,
        };
        let mut sign_in = SignIn::for_account(&account, &Token::new("old"), TODAY, None);

        assert_eq!(sign_in.token.text(), "");
        assert_eq!(sign_in.enter(TODAY), None);
        assert_eq!((sign_in.step, sign_in.problem), (Step::Email, None));
    }

    #[test]
    fn printing_it_shows_no_token() {
        assert!(!format!("{:?}", at(Step::Token)).contains("secret"));
    }
}
