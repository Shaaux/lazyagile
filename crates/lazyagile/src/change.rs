use rules::{FieldId, ItemId, SprintId, StatusId, Text};

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Move {
        item: ItemId,
        to: Target,
        answers: Vec<FieldAnswer>,
    },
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub id: FieldId,
    pub name: Text,
    pub kind: FieldKind,
    pub sent_with_move: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Line,
    Paragraph,
    Number,
    Date,
    OneOf(Vec<Choice>),
    SeveralOf(Vec<Choice>),
    Person,
    Assignee,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub name: Text,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldAnswer {
    pub field: Field,
    pub value: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Number(f64),
    Chosen(Vec<String>),
}
