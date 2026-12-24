//! What a board is and which rules apply to it.
//!
//! Nothing here knows about the screen, the network or the clock, so all of it
//! can be tested alone.

mod board;
mod id;
mod item;
mod text;
mod workflow;

pub use board::{Board, Column, Estimate, Group, Rights, Sprint, Sprints, Status};
pub use id::{BoardId, FieldId, ItemId, KindId, PersonId, ProjectId, SprintId, StatusId};
pub use item::{Item, Kind, Level, Parent, Person, Priority};
pub use text::Text;
pub use workflow::{Workflow, first_stop};
