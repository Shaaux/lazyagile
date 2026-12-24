//! A small board for tests: To do, Doing (with two statuses) and Done.

use std::time::Instant;

use jiff::Timestamp;
use rules::{
    Board, BoardId, Column, Estimate, Group, Item, ItemId, Kind, KindId, Level, Parent, Person,
    PersonId, ProjectId, Sprint, SprintId, Sprints, Status, StatusId, Text,
};

use super::OpenBoard;

pub fn me() -> Person {
    person("me", "Shaaux")
}

pub fn person(id: &str, name: &str) -> Person {
    Person {
        id: PersonId::new(id),
        name: Text::clean(name),
    }
}

pub fn status(id: &str, name: &str, group: Group) -> Status {
    Status {
        id: StatusId::new(id),
        name: Text::clean(name),
        group,
    }
}

pub fn column(name: &str, statuses: Vec<Status>) -> Column {
    Column {
        name: Text::clean(name),
        statuses,
    }
}

pub fn sprint(id: &str, name: &str) -> Sprint {
    Sprint {
        id: SprintId::new(id),
        name: Text::clean(name),
        goal: Text::clean("Anyone can join from a link"),
        start: Some("2026-12-14T08:00:00Z".parse().unwrap()),
        end: Some("2026-12-28T08:00:00Z".parse().unwrap()),
    }
}

pub fn board() -> Board {
    Board {
        id: BoardId::new("7"),
        name: Text::clean("Platform"),
        columns: vec![
            column("To do", vec![status("open", "Open", Group::ToDo)]),
            column(
                "Doing",
                vec![
                    status("doing", "In progress", Group::InProgress),
                    status("testing", "Testing", Group::InProgress),
                ],
            ),
            column("Done", vec![status("done", "Done", Group::Done)]),
        ],
        estimate: Estimate::Points(rules::FieldId::new("points")),
        flag: None,
        sprint_field: Some(rules::FieldId::new("sprint")),
        filter_jql: None,
        sprints: Some(Sprints {
            running: vec![sprint("14", "Sprint 14")],
            planned: vec![sprint("15", "Sprint 15")],
        }),
        backlog: true,
        ranked: true,
    }
}

pub fn item(id: &str, status: &str) -> Item {
    Item {
        id: ItemId::new(id),
        number: Text::clean(&format!("LA-{id}")),
        title: Text::clean(&format!("Item {id}")),
        kind: Kind {
            id: KindId::new("story"),
            name: Text::clean("Story"),
            level: Level::Item,
        },
        project: ProjectId::new("LA"),
        status: StatusId::new(status),
        person: None,
        parent: None,
        sprint: Some(SprintId::new("14")),
        subtasks: vec![],
        priority: None,
        due: None,
        estimate: None,
        labels: vec![],
        blocked: false,
        comments: 0,
        updated: Timestamp::UNIX_EPOCH,
    }
}

pub fn subtask(id: &str, parent: &str, status: &str) -> Item {
    Item {
        kind: Kind {
            id: KindId::new("subtask"),
            name: Text::clean("Subtask"),
            level: Level::Subtask,
        },
        parent: Some(Parent {
            id: ItemId::new(parent),
            number: Text::clean(&format!("LA-{parent}")),
            title: Text::clean(&format!("Item {parent}")),
        }),
        ..item(id, status)
    }
}

/// The board with these items loaded, in this order.
pub fn open(items: Vec<Item>) -> OpenBoard {
    open_at(Instant::now(), items)
}

/// The same, loaded at this moment.
pub fn open_at(now: Instant, items: Vec<Item>) -> OpenBoard {
    let mut open = OpenBoard::new(board(), me(), now);
    let order: Vec<_> = items.iter().map(|item| item.id.clone()).collect();
    open.numbers_loaded(order.clone());
    open.items_loaded(&order, items);
    open
}
