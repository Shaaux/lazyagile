use jiff::Timestamp;

use crate::{BoardId, FieldId, SprintId, StatusId, Text};

/// A board as it is set up in Jira, without its items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub id: BoardId,
    pub name: Text,
    pub columns: Vec<Column>,
    pub estimate: Estimate,
    /// The field that marks an item as blocked.
    pub flag: Option<FieldId>,
    /// The field that holds the sprint of an item.
    pub sprint_field: Option<FieldId>,
    /// Which items a board without sprints shows, as a search in Jira's words.
    /// Empty if it shows all of them.
    pub filter_jql: Option<String>,
    /// Empty if the board doesn't use sprints.
    pub sprints: Option<Sprints>,
    pub backlog: bool,
    /// Whether people can change the order. A board can also be sorted by
    /// something else, such as the priority.
    pub ranked: bool,
}

impl Board {
    /// The column that shows this status. Jira can leave a status out.
    pub fn column_of(&self, status: &StatusId) -> Option<usize> {
        self.columns
            .iter()
            .position(|column| column.statuses.iter().any(|known| known.id == *status))
    }

    pub fn status(&self, id: &StatusId) -> Option<&Status> {
        self.columns
            .iter()
            .flat_map(|column| &column.statuses)
            .find(|status| status.id == *id)
    }

    /// The sprint on screen. Of several, it is the one that started first.
    pub fn running_sprint(&self) -> Option<&Sprint> {
        self.sprints
            .as_ref()?
            .running
            .iter()
            .min_by_key(|sprint| (sprint.start.is_none(), sprint.start))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: Text,
    pub statuses: Vec<Status>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub id: StatusId,
    pub name: Text,
    pub group: Group,
}

/// Jira puts every status in one of these, whatever its name is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    ToDo,
    InProgress,
    Done,
}

/// What the board counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Estimate {
    None,
    /// Jira keeps points in a field that differs per site.
    Points(FieldId),
    Hours,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sprints {
    pub running: Vec<Sprint>,
    pub planned: Vec<Sprint>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprint {
    pub id: SprintId,
    pub name: Text,
    pub goal: Text,
    pub start: Option<Timestamp>,
    pub end: Option<Timestamp>,
}

/// What I may do in a project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rights {
    pub move_items: bool,
    pub assign: bool,
    pub order: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(id: &str, group: Group) -> Status {
        Status {
            id: StatusId::new(id),
            name: Text::clean(id),
            group,
        }
    }

    fn sprint(id: &str, start: Option<&str>) -> Sprint {
        Sprint {
            id: SprintId::new(id),
            name: Text::clean(id),
            goal: Text::default(),
            start: start.map(|time| time.parse().unwrap()),
            end: None,
        }
    }

    fn board(sprints: Option<Sprints>) -> Board {
        Board {
            id: BoardId::new("1"),
            name: Text::clean("Platform"),
            columns: vec![
                Column {
                    name: Text::clean("To do"),
                    statuses: vec![status("open", Group::ToDo)],
                },
                Column {
                    name: Text::clean("Testing"),
                    statuses: vec![
                        status("test", Group::InProgress),
                        status("retest", Group::InProgress),
                    ],
                },
            ],
            estimate: Estimate::None,
            flag: None,
            sprint_field: None,
            filter_jql: None,
            sprints,
            backlog: true,
            ranked: true,
        }
    }

    #[test]
    fn finds_the_column_of_a_status() {
        let board = board(None);

        assert_eq!(board.column_of(&StatusId::new("open")), Some(0));
        assert_eq!(board.column_of(&StatusId::new("retest")), Some(1));
        assert_eq!(board.column_of(&StatusId::new("hidden")), None);
    }

    #[test]
    fn finds_a_status_in_any_column() {
        let board = board(None);

        assert_eq!(
            board.status(&StatusId::new("retest")),
            Some(&status("retest", Group::InProgress))
        );
        assert_eq!(board.status(&StatusId::new("hidden")), None);
    }

    #[test]
    fn shows_the_sprint_that_started_first() {
        let running = vec![
            sprint("no date", None),
            sprint("second", Some("2026-12-20T08:00:00Z")),
            sprint("first", Some("2026-12-10T08:00:00Z")),
        ];
        let board = board(Some(Sprints {
            running,
            planned: vec![],
        }));

        assert_eq!(board.running_sprint().unwrap().id, SprintId::new("first"));
    }

    #[test]
    fn shows_no_sprint_if_none_is_running() {
        assert_eq!(board(None).running_sprint(), None);
        assert_eq!(board(Some(Sprints::default())).running_sprint(), None);
    }
}
