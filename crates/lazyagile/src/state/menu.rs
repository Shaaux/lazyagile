use rules::{Board, Item, StatusId, Text, Workflow, first_status_on_the_way};

use crate::change::Target;
use crate::list;

const RESERVED_KEYS: [char; 6] = ['j', 'k', 'q', 'n', 'a', 'b'];

#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub id: u32,
    pub item: Item,
    pub destinations: Vec<Destination>,
    pub selected: usize,
    pub allowed_now: Option<Vec<StatusId>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    pub key: Option<char>,
    pub name: Text,
    pub target: Target,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanMove {
    Yes,
    Here,
    FirstTo(StatusId),
    No,
}

impl Menu {
    pub fn new(id: u32, item: Item, board: &Board) -> Self {
        let mut taken = RESERVED_KEYS.to_vec();
        let statuses = board.columns.iter().flat_map(|column| &column.statuses);
        let mut destinations: Vec<_> = statuses
            .map(|status| Destination {
                key: free_letter(&status.name, &mut taken),
                name: status.name.clone(),
                target: Target::Status(status.id.clone()),
            })
            .collect();
        if !item.is_subtask() {
            let sprints = board.sprints.iter().flat_map(|sprints| &sprints.planned);
            let digits = ('1'..='9').map(Some).chain(std::iter::repeat(None));
            destinations.extend(sprints.zip(digits).map(|(sprint, key)| Destination {
                key,
                name: sprint.name.clone(),
                target: Target::Sprint(sprint.id.clone()),
            }));
            if board.backlog || board.sprints.is_some() {
                destinations.push(Destination {
                    key: Some('b'),
                    name: Text::clean("Backlog"),
                    target: Target::Backlog,
                });
            }
        }
        Self {
            id,
            item,
            destinations,
            selected: 0,
            allowed_now: None,
        }
    }

    pub fn move_selection(&mut self, places: isize) {
        list::move_selection(&mut self.selected, places, self.destinations.len());
    }

    pub fn select_by_key(&mut self, key: &str) -> bool {
        let has_key =
            |destination: &Destination| destination.key.is_some_and(|own| key == own.to_string());
        let found = self.destinations.iter().position(has_key);
        self.selected = found.unwrap_or(self.selected);
        found.is_some()
    }

    pub fn can_move_to(&self, target: &Target, workflow: Option<&Workflow>) -> CanMove {
        let (Target::Status(status), Some(allowed)) = (target, &self.allowed_now) else {
            return if *target == Target::Status(self.item.status.clone()) {
                CanMove::Here
            } else {
                CanMove::Yes
            };
        };
        if *status == self.item.status {
            return CanMove::Here;
        }
        if allowed.contains(status) {
            return CanMove::Yes;
        }
        let stop = workflow
            .and_then(|workflow| first_status_on_the_way(workflow, &self.item.status, status));
        match stop {
            // Jira has a condition here that I don't meet.
            Some(stop) if stop != *status => CanMove::FirstTo(stop),
            _ => CanMove::No,
        }
    }
}

fn free_letter(name: &Text, taken: &mut Vec<char>) -> Option<char> {
    let mut letters = name.as_str().chars().flat_map(char::to_lowercase);
    let free = letters.find(|letter| letter.is_alphabetic() && !taken.contains(letter))?;
    taken.push(free);
    Some(free)
}

#[cfg(test)]
mod tests {
    use rules::{Column, Group};

    use super::*;
    use crate::board::sample::{board, column, item, status, subtask};

    fn keys(menu: &Menu) -> Vec<(Option<char>, &str)> {
        let destinations = menu.destinations.iter();
        destinations
            .map(|destination| (destination.key, destination.name.as_str()))
            .collect()
    }

    fn with_statuses(names: &[&str]) -> Board {
        let statuses = names.iter().map(|name| status(name, name, Group::ToDo));
        Board {
            columns: vec![
                column("All", statuses.collect()),
                Column {
                    ..column("", vec![])
                },
            ],
            sprints: None,
            backlog: false,
            ..board()
        }
    }

    #[test]
    fn has_every_status_the_planned_sprints_and_the_backlog() {
        let menu = Menu::new(1, item("1", "open"), &board());

        let expected = [
            (Some('o'), "Open"),
            (Some('i'), "In progress"),
            (Some('t'), "Testing"),
            (Some('d'), "Done"),
            (Some('1'), "Sprint 15"),
            (Some('b'), "Backlog"),
        ];
        assert_eq!(keys(&menu), expected);
    }

    #[test]
    fn a_subtask_only_gets_statuses() {
        let menu = Menu::new(1, subtask("11", "1", "open"), &board());

        assert_eq!(menu.destinations.len(), 4);
    }

    #[test]
    fn has_a_backlog_only_if_the_board_has() {
        let has_backlog = |sprints: bool, backlog: bool| {
            let board = Board {
                sprints: board().sprints.filter(|_| sprints),
                backlog,
                ..board()
            };
            let menu = Menu::new(1, item("1", "open"), &board);
            menu.destinations
                .iter()
                .any(|destination| destination.target == Target::Backlog)
        };

        assert!(has_backlog(true, false) && has_backlog(false, true));
        assert!(!has_backlog(false, false));
    }

    #[test]
    fn gives_every_status_a_free_letter() {
        let names = [
            "QA", "Next", "Backlog", "To do", "Today", "Tot", "ÉÉN", "42",
        ];
        let menu = Menu::new(1, item("1", "QA"), &with_statuses(&names));

        let letters: Vec<_> = menu
            .destinations
            .iter()
            .map(|destination| destination.key)
            .collect();
        let expected = [
            None,
            Some('e'),
            Some('c'),
            Some('t'),
            Some('o'),
            None,
            Some('é'),
            None,
        ];
        assert_eq!(letters, expected);
    }

    #[test]
    fn selects_with_a_key_or_step_by_step() {
        let mut menu = Menu::new(1, item("1", "open"), &board());
        assert!(menu.select_by_key("t"));
        assert_eq!(menu.selected, 2);
        assert!(!menu.select_by_key("x") && !menu.select_by_key("enter"));
        assert_eq!(menu.selected, 2);
        menu.move_selection(9);
        assert_eq!(menu.selected, 5);
        menu.move_selection(-9);
        assert_eq!(menu.selected, 0);
    }

    #[test]
    fn knows_where_jira_lets_it_go() {
        let id = |id: &str| StatusId::new(id);
        let to = |status: &str| Target::Status(id(status));
        let workflow = Workflow {
            moves: vec![
                (Some(id("open")), id("doing")),
                (Some(id("doing")), id("done")),
                (Some(id("open")), id("testing")),
            ],
        };
        let mut menu = Menu::new(1, item("1", "open"), &board());
        assert_eq!(menu.can_move_to(&to("done"), Some(&workflow)), CanMove::Yes);
        assert_eq!(menu.can_move_to(&to("open"), None), CanMove::Here);

        menu.allowed_now = Some(vec![id("doing")]);

        for (target, with, without) in [
            (to("open"), CanMove::Here, CanMove::Here),
            (to("doing"), CanMove::Yes, CanMove::Yes),
            (to("done"), CanMove::FirstTo(id("doing")), CanMove::No),
            (to("testing"), CanMove::No, CanMove::No),
            (to("elsewhere"), CanMove::No, CanMove::No),
            (Target::Backlog, CanMove::Yes, CanMove::Yes),
        ] {
            assert_eq!(menu.can_move_to(&target, Some(&workflow)), with);
            assert_eq!(menu.can_move_to(&target, None), without);
        }
    }
}
