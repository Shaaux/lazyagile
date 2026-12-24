use std::collections::BTreeSet;

use jiff::civil::Date;
use rules::{Person, Text};

use crate::board::ChangeId;
use crate::change::{Choice, Field, FieldAnswer, FieldKind, Value};
use crate::list;
use crate::text_field::TextField;

#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub change: ChangeId,
    pub number: Text,
    pub message: Text,
    pub questions: Vec<FieldQuestion>,
    pub current: usize,
    pub problem: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldQuestion {
    pub field: Field,
    pub input: Input,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    Text(TextField),
    Pick(Pick),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    pub choices: Vec<Choice>,
    pub selected: usize,
    pub marked: Option<BTreeSet<usize>>,
}

impl FieldQuestion {
    pub fn new(field: Field, people: &[Person]) -> Self {
        let pick = |choices: Vec<Choice>, marked| {
            Input::Pick(Pick {
                choices,
                selected: 0,
                marked,
            })
        };
        let input = match &field.kind {
            FieldKind::Line
            | FieldKind::Paragraph
            | FieldKind::Number
            | FieldKind::Date
            | FieldKind::Unsupported => Input::Text(TextField::default()),
            FieldKind::OneOf(choices) => pick(choices.clone(), None),
            FieldKind::SeveralOf(choices) => pick(choices.clone(), Some(BTreeSet::new())),
            FieldKind::Person | FieldKind::Assignee => {
                let people = people.iter().map(|person| Choice {
                    id: person.id.as_str().to_owned(),
                    name: person.name.clone(),
                });
                pick(people.collect(), None)
            }
        };
        Self { field, input }
    }

    pub fn fill_in(&mut self, earlier: Input) {
        match (&mut self.input, earlier) {
            (Input::Text(text), Input::Text(earlier)) => *text = earlier,
            (Input::Pick(pick), Input::Pick(earlier)) => pick.pick_again(&earlier),
            (Input::Text(_), Input::Pick(_)) | (Input::Pick(_), Input::Text(_)) => {}
        }
    }

    fn value(&self) -> Result<Value, &'static str> {
        match &self.input {
            Input::Text(text) => parse_answer(text.text().trim(), &self.field.kind),
            Input::Pick(pick) => {
                let picked = pick.picked();
                if picked.is_empty() {
                    return Err("Pick at least one. space picks the one under the cursor.");
                }
                Ok(Value::Chosen(picked))
            }
        }
    }
}

impl Pick {
    pub fn move_selection(&mut self, choices: isize) {
        list::move_selection(&mut self.selected, choices, self.choices.len());
    }

    fn pick_again(&mut self, earlier: &Self) {
        let choices = &self.choices;
        let find = |index: &usize| {
            let choice = earlier.choices.get(*index)?;
            choices.iter().position(|now| now.id == choice.id)
        };
        self.selected = find(&earlier.selected).unwrap_or(self.selected);
        if let (Some(marked), Some(earlier_marks)) = (&mut self.marked, &earlier.marked) {
            marked.extend(earlier_marks.iter().filter_map(find));
        }
    }

    pub fn toggle(&mut self) -> bool {
        let Some(marked) = &mut self.marked else {
            return false;
        };
        if !marked.remove(&self.selected) {
            marked.insert(self.selected);
        }
        true
    }

    fn picked(&self) -> Vec<String> {
        let one = BTreeSet::from([self.selected]);
        let picked = self.marked.as_ref().unwrap_or(&one);
        let choices = picked.iter().filter_map(|index| self.choices.get(*index));
        choices.map(|choice| choice.id.clone()).collect()
    }
}

impl Form {
    pub fn question(&self) -> Option<&FieldQuestion> {
        self.questions.get(self.current)
    }

    pub fn input(&mut self) -> Option<&mut Input> {
        self.questions
            .get_mut(self.current)
            .map(|question| &mut question.input)
    }

    pub fn go_to_next(&mut self) -> Option<Vec<FieldAnswer>> {
        self.problem = None;
        if let Some(Err(problem)) = self.question().map(FieldQuestion::value) {
            self.problem = Some(problem);
            return None;
        }
        self.current += 1;
        if self.current < self.questions.len() {
            return None;
        }
        let answers = self.questions.iter().filter_map(|question| {
            Some(FieldAnswer {
                field: question.field.clone(),
                value: question.value().ok()?,
            })
        });
        Some(answers.collect())
    }

    pub fn go_to_previous(&mut self) -> bool {
        self.problem = None;
        let previous = self.current.checked_sub(1);
        self.current = previous.unwrap_or(0);
        previous.is_some()
    }
}

fn could_be_thousands(number: &str) -> bool {
    number
        .rsplit_once(',')
        .is_some_and(|(_, decimals)| decimals.len() == 3)
}

fn parse_answer(text: &str, kind: &FieldKind) -> Result<Value, &'static str> {
    if text.is_empty() {
        return Err("Jira needs an answer here.");
    }
    match kind {
        FieldKind::Number if could_be_thousands(text) => {
            Err("Type it without a comma, such as 1000 or 0.5.")
        }
        FieldKind::Number => match text.replace(',', ".").parse::<f64>() {
            Ok(number) if number.is_finite() => Ok(Value::Number(number)),
            _ => Err("Type a number, such as 3 or 0.5."),
        },
        FieldKind::Date => match text.parse::<Date>() {
            Ok(date) => Ok(Value::Text(date.to_string())),
            Err(_) => Err("Type it as year, month and day, such as 2027-03-01."),
        },
        FieldKind::Line
        | FieldKind::Paragraph
        | FieldKind::OneOf(_)
        | FieldKind::SeveralOf(_)
        | FieldKind::Person
        | FieldKind::Assignee
        | FieldKind::Unsupported => Ok(Value::Text(text.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use rules::FieldId;

    use super::*;
    use crate::board::sample::{item, me, open, person};
    use crate::change::{Change, Target};

    fn field(name: &str, kind: FieldKind) -> Field {
        Field {
            id: FieldId::new(name),
            name: Text::clean(name),
            kind,
            sent_with_move: true,
        }
    }

    fn choices(names: &[&str]) -> Vec<Choice> {
        let choice = |name: &&str| Choice {
            id: (*name).to_owned(),
            name: Text::clean(name),
        };
        names.iter().map(choice).collect()
    }

    #[test]
    fn reads_numbers_and_dates_carefully() {
        let read = |text, kind| parse_answer(text, &kind).ok();
        let number = |text| read(text, FieldKind::Number);

        assert_eq!(number("1,5"), Some(Value::Number(1.5)));
        assert_eq!(number("1,0005"), Some(Value::Number(1.0005)));
        assert_eq!(number("1.125"), Some(Value::Number(1.125)));
        assert_eq!([number("1,000"), number("inf")], [None, None]);
        let day = Value::Text("2027-03-01".into());
        assert_eq!(read("2027-03-01", FieldKind::Date), Some(day.clone()));
        assert_eq!(read("20270301", FieldKind::Date), Some(day));
    }

    fn form(kinds: Vec<FieldKind>) -> Form {
        let mut open = open(vec![item("1", "open")]);
        let change = open.add_change(Change::Move {
            item: rules::ItemId::new("1"),
            to: Target::Column(1),
            answers: vec![],
        });
        let people = [me(), person("mira", "Mira")];
        let question = |kind| FieldQuestion::new(field("Field", kind), &people);
        Form {
            change,
            number: Text::clean("LA-1"),
            message: Text::default(),
            questions: kinds.into_iter().map(question).collect(),
            current: 0,
            problem: None,
        }
    }

    fn typed(kind: FieldKind, text: &str) -> Result<Value, &'static str> {
        let mut form = form(vec![kind]);
        let Some(Input::Text(field)) = form.input() else {
            panic!("it should be a text field");
        };
        field.insert(text);
        match form.go_to_next() {
            Some(mut answers) => Ok(answers.remove(0).value),
            None => Err(form.problem.unwrap()),
        }
    }

    fn pick(form: &mut Form) -> &mut Pick {
        match form.input() {
            Some(Input::Pick(pick)) => pick,
            other => panic!("{other:?} should be a list"),
        }
    }

    #[test]
    fn reads_what_i_typed() {
        for kind in [FieldKind::Line, FieldKind::Paragraph] {
            assert_eq!(
                typed(kind.clone(), " Fixed "),
                Ok(Value::Text("Fixed".into()))
            );
            assert!(typed(kind, "  ").is_err());
        }
        assert_eq!(typed(FieldKind::Number, "0,5"), Ok(Value::Number(0.5)));
        for wrong in ["half", "inf", "NaN"] {
            assert!(
                typed(FieldKind::Number, wrong)
                    .unwrap_err()
                    .contains("number")
            );
        }
        let day = Value::Text("2027-03-01".into());
        assert_eq!(typed(FieldKind::Date, "2027-03-01"), Ok(day));
        assert!(
            typed(FieldKind::Date, "tomorrow")
                .unwrap_err()
                .contains("year")
        );
    }

    #[test]
    fn picks_one_from_a_list() {
        let mut form = form(vec![FieldKind::OneOf(choices(&["a", "b", "c"]))]);
        pick(&mut form).move_selection(5);
        pick(&mut form).toggle();
        pick(&mut form).move_selection(-1);

        let answers = form.go_to_next().unwrap();

        assert_eq!(answers[0].value, Value::Chosen(vec!["b".into()]));
    }

    #[test]
    fn picks_several_from_a_list() {
        let mut form = form(vec![FieldKind::SeveralOf(choices(&["a", "b", "c"]))]);
        assert_eq!(form.go_to_next(), None);
        assert!(form.problem.unwrap().contains("at least one"));

        for step in [2, -2, 1, 0] {
            pick(&mut form).move_selection(step);
            pick(&mut form).toggle();
        }
        let answers = form.go_to_next().unwrap();

        let picked = Value::Chosen(vec!["a".into(), "c".into()]);
        assert_eq!((&answers[0].value, form.problem), (&picked, None));
    }

    #[test]
    fn picks_a_person_from_the_board() {
        let mut form = form(vec![FieldKind::Person]);
        pick(&mut form).move_selection(1);

        let answers = form.go_to_next().unwrap();

        assert_eq!(answers[0].value, Value::Chosen(vec!["mira".into()]));
    }

    #[test]
    fn asks_one_question_after_another() {
        let one = || FieldKind::OneOf(choices(&["a"]));
        let mut form = form(vec![one(), one()]);

        assert_eq!((form.go_to_next(), form.current), (None, 1));
        assert!(form.go_to_previous());
        assert!(!form.go_to_previous());
        assert_eq!((form.go_to_next(), form.current), (None, 1));
        assert_eq!(form.go_to_next().unwrap().len(), 2);
    }

    #[test]
    fn finds_an_earlier_answer_in_a_list_that_changed() {
        let ask = |kind| FieldQuestion::new(field("Field", kind), &[]);
        let mut earlier = Pick {
            choices: choices(&["a", "b", "c"]),
            selected: 1,
            marked: Some(BTreeSet::from([0, 2])),
        };

        let mut several = ask(FieldKind::SeveralOf(choices(&["c", "new", "b"])));
        several.fill_in(Input::Pick(earlier.clone()));
        let Input::Pick(pick) = several.input else {
            panic!("it should be a list");
        };
        assert_eq!((pick.selected, pick.marked), (2, Some(BTreeSet::from([0]))));

        earlier.selected = 0;
        let mut one = ask(FieldKind::OneOf(choices(&["c", "new"])));
        let empty = one.input.clone();
        one.fill_in(Input::Pick(earlier.clone()));
        assert_eq!(one.input, empty);

        let mut text = ask(FieldKind::Line);
        let empty = text.input.clone();
        text.fill_in(Input::Pick(earlier));
        assert_eq!(text.input, empty);
        text.fill_in(Input::Text(TextField::new("Fixed")));
        assert_eq!(text.input, Input::Text(TextField::new("Fixed")));
    }
}
