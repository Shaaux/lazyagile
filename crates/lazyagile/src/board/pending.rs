//! My own changes, from the key press until Jira shows them.

use std::time::Instant;

use rules::{Group, ItemId, Person, SprintId, StatusId, Text};

use super::OpenBoard;
use crate::change::{Answer, Change, Field, Side, Target};

/// Tells one change from another when its answer arrives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChangeId(u64);

#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    pub id: ChangeId,
    pub change: Change,
    pub before: Before,
    pub progress: Progress,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Progress {
    Waiting,
    Sending,
    /// Jira wants to know something first.
    Asking(Text, Vec<Field>),
    /// Stays on top until a check shows it, because Jira's search lags behind.
    Saved {
        at: Instant,
    },
    /// The answer got lost. The next check shows whether the change arrived.
    Unclear {
        since: Instant,
    },
}

/// What a change replaced. This shows later whether a lost change arrived.
#[derive(Clone, Debug, PartialEq)]
pub enum Before {
    Status(StatusId),
    Place { after: Option<ItemId> },
    Person(Option<Person>),
    Sprint(Option<SprintId>),
    OnBoard,
}

impl OpenBoard {
    pub fn pending(&self) -> &[Pending] {
        &self.pending
    }

    /// How many changes still have to reach Jira.
    pub fn unsaved(&self) -> usize {
        self.pending
            .iter()
            .filter(|pending| !matches!(pending.progress, Progress::Saved { .. }))
            .count()
    }

    /// Shows a change immediately. It is sent when it is its turn.
    pub fn change(&mut self, change: Change) -> ChangeId {
        let id = ChangeId(self.next_change);
        self.next_change += 1;
        let before = self.before(&change, &self.pending);
        self.pending.push(Pending {
            id,
            change,
            before,
            progress: Progress::Waiting,
        });
        self.follow();
        id
    }

    /// The changes whose turn it is. They count as being sent from now on.
    pub fn take_turn(&mut self) -> Vec<(ChangeId, Change)> {
        let mut turn = Vec::new();
        for index in 0..self.pending.len() {
            let (earlier, rest) = self.pending.split_at(index);
            let Some(pending) = rest.first() else {
                break;
            };
            let blocked = earlier
                .iter()
                .any(|first| !is_saved(first) && in_same_queue(&first.change, &pending.change));
            if pending.progress != Progress::Waiting || blocked {
                continue;
            }
            // By now it is known what the earlier changes became.
            let before = self.before(&pending.change, earlier);
            if let Some(pending) = self.pending.get_mut(index) {
                pending.before = before;
                pending.progress = Progress::Sending;
                turn.push((pending.id, pending.change.clone()));
            }
        }
        turn
    }

    /// Jira has the change. If it was a move, it says which status it became.
    pub fn sent(&mut self, id: ChangeId, status: Option<StatusId>, now: Instant) {
        let Some(pending) = self.find(id) else {
            return;
        };
        pending.progress = Progress::Saved { at: now };
        if let (Change::Move { to, .. }, Some(status)) = (&mut pending.change, status) {
            *to = Target::Status(status);
        }
        self.assign_if_started(id);
        self.follow();
    }

    /// Takes a change back, and the later ones for the same item too, because
    /// they were made on top of it. Assigning stays, because it belongs to a
    /// move that Jira has. Gives back what was taken back.
    pub fn take_back(&mut self, id: ChangeId) -> Vec<Change> {
        let Some(refused) = self.find(id).map(|pending| pending.change.clone()) else {
            return Vec::new();
        };
        let alone = matches!(refused, Change::AssignToMe { .. });
        let goes = |pending: &Pending| {
            pending.id == id
                || (!alone
                    && pending.change.item() == refused.item()
                    && !matches!(pending.change, Change::AssignToMe { .. })
                    && pending.progress == Progress::Waiting)
        };
        let (gone, stay) = self.pending.drain(..).partition(goes);
        self.pending = stay;
        self.follow();
        gone.into_iter().map(|pending| pending.change).collect()
    }

    /// Nobody knows whether Jira got the change.
    pub fn lost_answer(&mut self, id: ChangeId, now: Instant) {
        self.set(id, Progress::Unclear { since: now });
    }

    /// Jira didn't take the change yet, so it is sent again later.
    pub fn wait_again(&mut self, id: ChangeId) {
        self.set(id, Progress::Waiting);
    }

    pub fn ask(&mut self, id: ChangeId, message: Text, fields: Vec<Field>) {
        self.set(id, Progress::Asking(message, fields));
    }

    /// Adds what I filled in, and lets the move go again.
    pub fn answer(&mut self, id: ChangeId, new: Vec<Answer>) {
        let Some(pending) = self.find(id) else {
            return;
        };
        if let Change::Move { answers, .. } = &mut pending.change {
            answers.retain(|old| !new.iter().any(|answer| answer.field.id == old.field.id));
            answers.extend(new);
        }
        pending.progress = Progress::Waiting;
    }

    /// When someone starts on something nobody has, it becomes theirs.
    pub(super) fn assign_if_started(&mut self, id: ChangeId) {
        let Some(pending) = self.pending.iter().find(|pending| pending.id == id) else {
            return;
        };
        let (Change::Move { item, .. }, Before::Status(before)) =
            (&pending.change, &pending.before)
        else {
            return;
        };
        let group = |id: &StatusId| self.board.status(id).map(|status| status.group);
        let Some(shown) = self.status_after(id) else {
            return;
        };
        let started =
            group(before) == Some(Group::ToDo) && group(&shown) == Some(Group::InProgress);
        let free = self.shown(item).is_some_and(|item| item.person.is_none());
        if started && free {
            let item = item.clone();
            self.change(Change::AssignToMe { item });
        }
    }

    /// The status a move led to, without the changes made after it.
    fn status_after(&self, id: ChangeId) -> Option<StatusId> {
        let position = self.pending.iter().position(|pending| pending.id == id)?;
        let done = self.pending.get(..=position)?;
        let moved = done.last()?.change.item();
        Some(self.item_with(moved, done)?.status.clone())
    }

    /// What this change replaces, after the ones that came earlier.
    fn before(&self, change: &Change, earlier: &[Pending]) -> Before {
        let Some(item) = self.item_with(change.item(), earlier) else {
            return Before::OnBoard;
        };
        match change {
            Change::Move {
                to: Target::Column(_) | Target::Status(_),
                ..
            } => Before::Status(item.status.clone()),
            Change::Move { .. } if self.board.sprints.is_some() => {
                Before::Sprint(item.sprint.clone())
            }
            Change::Move { .. } => Before::OnBoard,
            Change::Rank { item, .. } => Before::Place {
                after: neighbor(&self.order_with(earlier), item, Side::Before),
            },
            Change::AssignToMe { .. } => Before::Person(item.person.clone()),
        }
    }

    fn set(&mut self, id: ChangeId, progress: Progress) {
        if let Some(pending) = self.find(id) {
            pending.progress = progress;
        }
    }

    fn find(&mut self, id: ChangeId) -> Option<&mut Pending> {
        self.pending.iter_mut().find(|pending| pending.id == id)
    }
}

/// Changes to one item go one after another. So do all changes of place,
/// because each depends on the order before it.
fn in_same_queue(first: &Change, second: &Change) -> bool {
    let both_rank = matches!(first, Change::Rank { .. }) && matches!(second, Change::Rank { .. });
    both_rank || first.item() == second.item()
}

pub(super) fn is_saved(pending: &Pending) -> bool {
    matches!(pending.progress, Progress::Saved { .. })
}

/// The item directly before or after this one.
pub(super) fn neighbor(order: &[ItemId], item: &ItemId, side: Side) -> Option<ItemId> {
    let position = order.iter().position(|id| id == item)?;
    let beside = match side {
        Side::Before => position.checked_sub(1)?,
        Side::After => position + 1,
    };
    order.get(beside).cloned()
}

#[cfg(test)]
mod tests {
    use super::super::sample::{item, me, open, person};
    use super::*;
    use crate::change::{FieldKind, Value};
    use rules::FieldId;

    fn to_column(item: &str, column: usize) -> Change {
        Change::Move {
            item: ItemId::new(item),
            to: Target::Column(column),
            answers: vec![],
        }
    }

    fn rank(item: &str, next_to: &str) -> Change {
        Change::Rank {
            item: ItemId::new(item),
            next_to: ItemId::new(next_to),
            side: Side::After,
        }
    }

    fn shown_status(open: &OpenBoard, id: &str) -> String {
        let item = open.shown(&ItemId::new(id)).unwrap();
        item.status.as_str().to_owned()
    }

    #[test]
    fn a_change_shows_immediately_and_the_cursor_goes_along() {
        let mut open = open(vec![item("1", "open"), item("2", "open")]);
        open.change(to_column("1", 1));

        assert_eq!(shown_status(&open, "1"), "doing");
        assert_eq!(
            open.saved(&ItemId::new("1")).unwrap().status.as_str(),
            "open"
        );
        assert_eq!(open.cursor().column, 1);
        assert_eq!(open.cursor().item, Some(ItemId::new("1")));
    }

    #[test]
    fn a_move_to_its_own_column_keeps_the_status() {
        let mut open = open(vec![item("1", "testing")]);
        open.change(to_column("1", 1));

        assert_eq!(shown_status(&open, "1"), "testing");
    }

    #[test]
    fn jira_decides_which_status_of_the_column_it_gets() {
        let mut open = open(vec![item("1", "done")]);
        let id = open.change(to_column("1", 1));
        open.sent(id, Some(StatusId::new("testing")), Instant::now());

        assert_eq!(shown_status(&open, "1"), "testing");
        assert_eq!(open.unsaved(), 0);
    }

    #[test]
    fn changes_to_one_item_go_one_after_another() {
        let mut open = open(vec![item("1", "open"), item("2", "open")]);
        let first = open.change(to_column("1", 1));
        let second = open.change(to_column("1", 2));
        let other = open.change(to_column("2", 1));
        let turn = |open: &mut OpenBoard| -> Vec<ChangeId> {
            open.take_turn().into_iter().map(|(id, _)| id).collect()
        };

        assert_eq!(turn(&mut open), [first, other]);
        assert_eq!(turn(&mut open), []);
        open.sent(first, None, Instant::now());
        // Starting on it also makes it mine, and that waits behind the second.
        assert_eq!(turn(&mut open), [second]);
    }

    #[test]
    fn all_changes_of_place_go_one_after_another() {
        let mut open = open(vec![
            item("1", "open"),
            item("2", "open"),
            item("3", "open"),
        ]);
        let first = open.change(rank("1", "2"));
        open.change(rank("3", "2"));

        let turn = open.take_turn();

        assert_eq!(turn, [(first, rank("1", "2"))]);
        assert_eq!(
            open.shown_order(),
            [ItemId::new("2"), ItemId::new("3"), ItemId::new("1")]
        );
    }

    #[test]
    fn a_change_of_place_does_not_hold_up_a_move_of_another_item() {
        let mut open = open(vec![item("1", "open"), item("2", "open")]);
        open.change(rank("1", "2"));
        open.change(to_column("2", 1));
        open.change(rank("2", "1"));

        assert_eq!(open.take_turn().len(), 2);
    }

    #[test]
    fn finds_the_item_beside_another() {
        let order = ["1", "2", "3"].map(ItemId::new);
        let beside = |id: &str, side| {
            neighbor(&order, &ItemId::new(id), side).map(|id| id.as_str().to_owned())
        };

        assert_eq!(beside("2", Side::Before).as_deref(), Some("1"));
        assert_eq!(beside("2", Side::After).as_deref(), Some("3"));
        assert_eq!(beside("1", Side::Before), None);
        assert_eq!(beside("3", Side::After), None);
        assert_eq!(beside("gone", Side::After), None);
    }

    #[test]
    fn a_refusal_takes_back_the_later_changes_to_that_item() {
        let mut open = open(vec![item("1", "open"), item("2", "open")]);
        let first = open.change(to_column("1", 1));
        open.change(to_column("1", 2));
        let other = open.change(to_column("2", 1));
        open.take_turn();

        let gone = open.take_back(first);

        assert_eq!(gone, [to_column("1", 1), to_column("1", 2)]);
        assert_eq!(shown_status(&open, "1"), "open");
        assert_eq!(open.pending().len(), 1);
        assert_eq!(open.pending()[0].id, other);
        assert_eq!(open.take_back(first), []);
    }

    #[test]
    fn a_refusal_keeps_what_a_colleague_changed() {
        let mut open = open(vec![item("1", "open")]);
        let id = open.change(to_column("1", 1));
        let mut renamed = item("1", "open");
        renamed.title = Text::clean("A better title");
        open.items_loaded(&[ItemId::new("1")], vec![renamed.clone()]);

        open.take_back(id);

        assert_eq!(open.shown(&ItemId::new("1")), Some(renamed));
    }

    #[test]
    fn starting_on_something_nobody_has_makes_it_mine() {
        let mut open = open(vec![item("1", "open")]);
        let id = open.change(to_column("1", 1));
        assert_eq!(open.shown(&ItemId::new("1")).unwrap().person, None);

        open.sent(id, Some(StatusId::new("doing")), Instant::now());

        assert_eq!(open.shown(&ItemId::new("1")).unwrap().person, Some(me()));
        assert_eq!(open.unsaved(), 1);
    }

    #[test]
    fn other_moves_assign_nobody() {
        let taken = Item {
            person: Some(person("sam", "Sam")),
            ..item("1", "open")
        };
        let cases = [
            (taken, 1),
            (item("1", "open"), 2),
            (item("1", "done"), 1),
            (item("1", "doing"), 1),
        ];
        for (item, column) in cases {
            let person = item.person.clone();
            let mut open = open(vec![item]);
            let id = open.change(to_column("1", column));
            open.sent(id, None, Instant::now());
            assert_eq!(open.unsaved(), 0);
            assert_eq!(open.shown(&ItemId::new("1")).unwrap().person, person);
        }
    }

    #[test]
    fn refusing_to_assign_leaves_a_later_move() {
        let mut open = open(vec![item("1", "open")]);
        let assign = open.change(Change::AssignToMe {
            item: ItemId::new("1"),
        });
        open.change(to_column("1", 2));

        open.take_back(assign);

        assert_eq!(shown_status(&open, "1"), "done");
        assert_eq!(open.shown(&ItemId::new("1")).unwrap().person, None);
    }

    #[test]
    fn a_refused_second_move_leaves_the_item_mine() {
        let mut open = open(vec![item("1", "open")]);
        let first = open.change(to_column("1", 1));
        let second = open.change(to_column("1", 2));
        open.take_turn();
        open.sent(first, Some(StatusId::new("doing")), Instant::now());
        open.take_turn();

        open.take_back(second);

        let shown = open.shown(&ItemId::new("1")).unwrap();
        assert_eq!((shown.status.as_str(), shown.person), ("doing", Some(me())));
        assert_eq!(open.unsaved(), 1);
    }

    #[test]
    fn answers_go_along_when_the_move_is_sent_again() {
        let field = |id: &str| Field {
            id: FieldId::new(id),
            name: Text::clean(id),
            kind: FieldKind::Line,
            on_move: true,
        };
        let answer = |id: &str, text: &str| Answer {
            field: field(id),
            value: Value::Text(text.into()),
        };
        let mut open = open(vec![item("1", "open")]);
        let id = open.change(to_column("1", 1));
        open.take_turn();
        open.ask(id, Text::clean("Say why"), vec![field("why")]);
        let asking = Progress::Asking(Text::clean("Say why"), vec![field("why")]);
        assert_eq!(open.pending()[0].progress, asking);
        assert_eq!(open.take_turn(), []);

        open.answer(id, vec![answer("why", "no"), answer("when", "now")]);
        open.answer(id, vec![answer("why", "yes")]);

        let expected = Change::Move {
            item: ItemId::new("1"),
            to: Target::Column(1),
            answers: vec![answer("when", "now"), answer("why", "yes")],
        };
        assert_eq!(open.take_turn(), [(id, expected)]);
    }

    #[test]
    fn a_change_that_jira_did_not_take_yet_goes_again() {
        let mut open = open(vec![item("1", "open")]);
        let id = open.change(to_column("1", 1));
        open.take_turn();

        open.wait_again(id);

        assert_eq!(open.take_turn().len(), 1);
    }

    use rules::Item;
}
