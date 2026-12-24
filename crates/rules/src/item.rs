use jiff::Timestamp;
use jiff::civil::Date;

use crate::{ItemId, KindId, PersonId, ProjectId, SprintId, StatusId, Text};

/// A story, task, bug or subtask, with what a card on the board shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: ItemId,
    /// What people call it, such as `LA-142`.
    pub number: Text,
    pub title: Text,
    pub kind: Kind,
    pub project: ProjectId,
    pub status: StatusId,
    pub person: Option<Person>,
    pub parent: Option<Parent>,
    /// The running or planned sprint it is in.
    pub sprint: Option<SprintId>,
    pub subtasks: Vec<ItemId>,
    pub priority: Option<Priority>,
    pub due: Option<Date>,
    /// Points or hours, whichever the board counts.
    pub estimate: Option<f64>,
    pub labels: Vec<Text>,
    pub blocked: bool,
    pub comments: u32,
    pub updated: Timestamp,
}

impl Item {
    pub fn is_subtask(&self) -> bool {
        self.kind.level == Level::Subtask
    }
}

/// The type of an item. Every site can make its own.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Kind {
    pub id: KindId,
    pub name: Text,
    pub level: Level,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    /// An epic, or something a site put above it.
    Epic,
    Item,
    Subtask,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: PersonId,
    pub name: Text,
}

/// The epic of an item, or the item of a subtask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parent {
    pub id: ItemId,
    pub number: Text,
    pub title: Text,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Priority {
    pub name: Text,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lowest_level_is_a_subtask() {
        let item = |level| Item {
            id: ItemId::new("1"),
            number: Text::clean("LA-1"),
            title: Text::default(),
            kind: Kind {
                id: KindId::new("1"),
                name: Text::default(),
                level,
            },
            project: ProjectId::new("1"),
            status: StatusId::new("1"),
            person: None,
            parent: None,
            sprint: None,
            subtasks: vec![],
            priority: None,
            due: None,
            estimate: None,
            labels: vec![],
            blocked: false,
            comments: 0,
            updated: Timestamp::UNIX_EPOCH,
        };

        assert!(item(Level::Subtask).is_subtask());
        assert!(!item(Level::Item).is_subtask());
        assert!(!item(Level::Epic).is_subtask());
    }
}
