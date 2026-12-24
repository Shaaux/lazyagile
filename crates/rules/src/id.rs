//! The ids that Jira or our server gives to things. Each is its own type, so
//! that the id of a sprint can't be used for a board.

/// Makes an id type around the text the service uses.
macro_rules! id {
    ($($(#[$doc:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            pub fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    )+};
}

id! {
    /// Stays the same if the item gets another number.
    ItemId,
    BoardId,
    SprintId,
    StatusId,
    ProjectId,
    KindId,
    PersonId,
    FieldId,
}
