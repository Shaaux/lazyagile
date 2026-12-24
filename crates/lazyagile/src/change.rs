//! What I can change about an item, and what Jira may want to know first.

use rules::{FieldId, ItemId, SprintId, StatusId, Text};

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Move {
        item: ItemId,
        to: Target,
        /// What I filled in, because Jira requires it for this move.
        answers: Vec<Answer>,
    },
    /// A new place in the order of the board.
    Rank {
        item: ItemId,
        next_to: ItemId,
        side: Side,
    },
    AssignToMe {
        item: ItemId,
    },
}

impl Change {
    pub fn item(&self) -> &ItemId {
        match self {
            Self::Move { item, .. } | Self::Rank { item, .. } | Self::AssignToMe { item } => item,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Any status of this column, the first one that Jira allows.
    Column(usize),
    Status(StatusId),
    Sprint(SprintId),
    Backlog,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Before,
    After,
}

/// Something Jira wants to know before it moves an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub id: FieldId,
    pub name: Text,
    pub kind: FieldKind,
    /// Whether it is sent with the move. If not, it is saved on the item first.
    pub on_move: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Line,
    /// Longer text, which Jira keeps with its layout.
    Paragraph,
    Number,
    Date,
    OneOf(Vec<Choice>),
    SeveralOf(Vec<Choice>),
    Person,
    /// Something we can't ask for. It has to be filled in in Jira.
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub name: Text,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub field: Field,
    pub value: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Number(f64),
    /// The ids of the choices, or of the person.
    Chosen(Vec<String>),
}
