use std::collections::HashMap;
use std::time::Instant;

use rules::{Group, ItemId, Person, SprintId, StatusId, Text};

use super::OpenBoard;
use crate::change::{Change, Field, FieldAnswer, FieldKind, Target};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChangeId(u64);

#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    pub id: ChangeId,
    pub change: Change,
    pub before: Before,
    pub progress: Progress,
    pub failures: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Progress {
    Waiting,
    Sending,
    Asking(Text, Vec<Field>),
    /// Stays on top until a check shows it, because Jira's search lags behind.
    Saved {
        at: Instant,
    },
    Unclear {
        since: Instant,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Before {
    Status(StatusId),
    Order(Vec<ItemId>),
    Person(Option<Person>),
    Sprint(Option<SprintId>),
    Unknown,
}

impl OpenBoard {
    pub fn pending(&self) -> &[Pending] {
        &self.pending
    }

    pub fn count_unsaved(&self) -> usize {
        self.pending
            .iter()
            .filter(|pending| !is_saved(pending))
            .count()
    }

    pub fn has_unsaved_change(&self, item: &ItemId) -> bool {
        self.pending
            .iter()
            .any(|pending| !is_saved(pending) && pending.change.item() == item)
    }

    pub fn numbers_of_changing_items(&self) -> HashMap<ItemId, Text> {
        let items = self.pending.iter().map(|pending| pending.change.item());
        items
            .filter_map(|id| Some((id.clone(), self.last_from_jira(id)?.number.clone())))
            .collect()
    }

    pub fn item_of_change(&self, id: ChangeId) -> Option<ItemId> {
        let pending = self.pending.iter().find(|pending| pending.id == id)?;
        Some(pending.change.item().clone())
    }

    pub fn add_change(&mut self, change: Change) -> ChangeId {
        let id = ChangeId(self.next_change);
        self.next_change += 1;
        let before = self.state_before(&change, &self.pending);
        self.pending.push(Pending {
            id,
            change,
            before,
            progress: Progress::Waiting,
            failures: 0,
        });
        self.keep_cursor_on_item();
        id
    }

    pub fn start_sending(&mut self) -> Vec<(ChangeId, Change)> {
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
            let before = self.state_before(&pending.change, earlier);
            if let Some(pending) = self.pending.get_mut(index) {
                pending.before = before;
                pending.progress = Progress::Sending;
                turn.push((pending.id, pending.change.clone()));
            }
        }
        turn
    }

    pub fn mark_saved(&mut self, id: ChangeId, status: Option<StatusId>, now: Instant) {
        let Some(pending) = self.find(id) else {
            return;
        };
        pending.progress = Progress::Saved { at: now };
        if let (Change::Move { to, .. }, Some(status)) = (&mut pending.change, status) {
            *to = Target::Status(status);
        }
        self.assign_to_me_if_started(id);
        self.keep_cursor_on_item();
    }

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
        self.keep_cursor_on_item();
        gone.into_iter().map(|pending| pending.change).collect()
    }

    pub fn mark_unclear(&mut self, id: ChangeId, now: Instant) {
        self.set(id, Progress::Unclear { since: now });
    }

    pub fn count_failure(&mut self, id: ChangeId) -> u32 {
        self.find(id).map_or(0, |pending| {
            pending.failures += 1;
            pending.failures
        })
    }

    pub fn send_again_later(&mut self, id: ChangeId) {
        self.set(id, Progress::Waiting);
    }

    pub fn ask_for_fields(&mut self, id: ChangeId, message: Text, fields: Vec<Field>) {
        self.set(id, Progress::Asking(message, fields));
    }

    pub fn add_answers(&mut self, id: ChangeId, new: Vec<FieldAnswer>) {
        let Some(pending) = self.find(id) else {
            return;
        };
        if let Change::Move { answers, .. } = &mut pending.change {
            answers.retain(|old| !new.iter().any(|answer| answer.field.id == old.field.id));
            answers.extend(new);
        }
        pending.progress = Progress::Waiting;
    }

    pub(super) fn assign_to_me_if_started(&mut self, id: ChangeId) {
        let Some(pending) = self.pending.iter().find(|pending| pending.id == id) else {
            return;
        };
        let (Change::Move { item, answers, .. }, Before::Status(before)) =
            (&pending.change, &pending.before)
        else {
            return;
        };
        if answers
            .iter()
            .any(|answer| answer.field.kind == FieldKind::Assignee)
        {
            return;
        }
        let group = |id: &StatusId| self.board.status(id).map(|status| status.group);
        let Some(shown) = self.status_after(id) else {
            return;
        };
        let started =
            group(before) == Some(Group::ToDo) && group(&shown) == Some(Group::InProgress);
        let free = self.shown(item).is_some_and(|item| item.person.is_none());
        if started && free {
            let item = item.clone();
            self.add_change(Change::AssignToMe { item });
        }
    }

    fn status_after(&self, id: ChangeId) -> Option<StatusId> {
        let position = self.pending.iter().position(|pending| pending.id == id)?;
        let done = self.pending.get(..=position)?;
        let moved = done.last()?.change.item();
        Some(self.item_after(moved, done)?.status.clone())
    }

    fn state_before(&self, change: &Change, earlier: &[Pending]) -> Before {
        let Some(item) = self.item_after(change.item(), earlier) else {
            return Before::Unknown;
        };
        match change {
            Change::Move {
                to: Target::Column(_) | Target::Status(_),
                ..
            } => Before::Status(item.status.clone()),
            Change::Move { .. } => Before::Sprint(item.sprint.clone()),
            Change::Rank { .. } => Before::Order(self.ranked_order(earlier)),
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

fn in_same_queue(first: &Change, second: &Change) -> bool {
    let both_rank = matches!(first, Change::Rank { .. }) && matches!(second, Change::Rank { .. });
    both_rank || first.item() == second.item()
}

fn is_saved(pending: &Pending) -> bool {
    matches!(pending.progress, Progress::Saved { .. })
}

#[cfg(test)]
mod tests {
    use super::super::sample::{item, me, open, person};
    use super::*;
    use crate::change::{FieldKind, Side, Value};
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
        open.add_change(to_column("1", 1));

        assert_eq!(shown_status(&open, "1"), "doing");
        assert_eq!(
            open.last_from_jira(&ItemId::new("1"))
                .unwrap()
                .status
                .as_str(),
            "open"
        );
        assert_eq!(open.cursor().column, 1);
        assert_eq!(open.cursor().item, Some(ItemId::new("1")));
    }

    #[test]
    fn a_move_to_its_own_column_keeps_the_status() {
        let mut open = open(vec![item("1", "testing")]);
        open.add_change(to_column("1", 1));

        assert_eq!(shown_status(&open, "1"), "testing");
    }

    #[test]
    fn jira_decides_which_status_of_the_column_it_gets() {
        let mut open = open(vec![item("1", "done")]);
        let id = open.add_change(to_column("1", 1));
        open.mark_saved(id, Some(StatusId::new("testing")), Instant::now());

        assert_eq!(shown_status(&open, "1"), "testing");
        assert_eq!(open.count_unsaved(), 0);
    }

    #[test]
    fn changes_to_one_item_go_one_after_another() {
        let mut open = open(vec![item("1", "open"), item("2", "open")]);
        let first = open.add_change(to_column("1", 1));
        let second = open.add_change(to_column("1", 2));
        let other = open.add_change(to_column("2", 1));
        let turn = |open: &mut OpenBoard| -> Vec<ChangeId> {
            open.start_sending().into_iter().map(|(id, _)| id).collect()
        };

        assert_eq!(turn(&mut open), [first, other]);
        assert_eq!(turn(&mut open), []);
        open.mark_saved(first, None, Instant::now());
        assert_eq!(turn(&mut open), [second]);
    }

    #[test]
    fn all_changes_of_place_go_one_after_another() {
        let mut open = open(vec![
            item("1", "open"),
            item("2", "open"),
            item("3", "open"),
        ]);
        let first = open.add_change(rank("1", "2"));
        open.add_change(rank("3", "2"));

        let turn = open.start_sending();

        assert_eq!(turn, [(first, rank("1", "2"))]);
        assert_eq!(
            open.shown_order(),
            [ItemId::new("2"), ItemId::new("3"), ItemId::new("1")]
        );
    }

    #[test]
    fn a_change_of_place_does_not_hold_up_a_move_of_another_item() {
        let mut open = open(vec![item("1", "open"), item("2", "open")]);
        open.add_change(rank("1", "2"));
        open.add_change(to_column("2", 1));
        open.add_change(rank("2", "1"));

        assert_eq!(open.start_sending().len(), 2);
    }

    #[test]
    fn a_refusal_takes_back_the_later_changes_to_that_item() {
        let mut open = open(vec![item("1", "open"), item("2", "open")]);
        let first = open.add_change(to_column("1", 1));
        open.add_change(to_column("1", 2));
        let other = open.add_change(to_column("2", 1));
        open.start_sending();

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
        let id = open.add_change(to_column("1", 1));
        let mut renamed = item("1", "open");
        renamed.title = Text::clean("A better title");
        open.items_loaded(&[ItemId::new("1")], vec![renamed.clone()]);

        open.take_back(id);

        assert_eq!(open.shown(&ItemId::new("1")), Some(renamed));
    }

    #[test]
    fn starting_on_something_nobody_has_makes_it_mine() {
        let mut open = open(vec![item("1", "open")]);
        let id = open.add_change(to_column("1", 1));
        assert_eq!(open.shown(&ItemId::new("1")).unwrap().person, None);

        open.mark_saved(id, Some(StatusId::new("doing")), Instant::now());

        assert_eq!(open.shown(&ItemId::new("1")).unwrap().person, Some(me()));
        assert_eq!(open.count_unsaved(), 1);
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
            let id = open.add_change(to_column("1", column));
            open.mark_saved(id, None, Instant::now());
            assert_eq!(open.count_unsaved(), 0);
            assert_eq!(open.shown(&ItemId::new("1")).unwrap().person, person);
        }
    }

    #[test]
    fn refusing_to_assign_leaves_a_later_move() {
        let mut open = open(vec![item("1", "open")]);
        let assign = open.add_change(Change::AssignToMe {
            item: ItemId::new("1"),
        });
        open.add_change(to_column("1", 2));

        open.take_back(assign);

        assert_eq!(shown_status(&open, "1"), "done");
        assert_eq!(open.shown(&ItemId::new("1")).unwrap().person, None);
    }

    #[test]
    fn a_refused_second_move_leaves_the_item_mine() {
        let mut open = open(vec![item("1", "open")]);
        let first = open.add_change(to_column("1", 1));
        let second = open.add_change(to_column("1", 2));
        open.start_sending();
        open.mark_saved(first, Some(StatusId::new("doing")), Instant::now());
        open.start_sending();

        open.take_back(second);

        let shown = open.shown(&ItemId::new("1")).unwrap();
        assert_eq!((shown.status.as_str(), shown.person), ("doing", Some(me())));
        assert_eq!(open.count_unsaved(), 1);
    }

    #[test]
    fn answers_go_along_when_the_move_is_sent_again() {
        let field = |id: &str| Field {
            id: FieldId::new(id),
            name: Text::clean(id),
            kind: FieldKind::Line,
            sent_with_move: true,
        };
        let answer = |id: &str, text: &str| FieldAnswer {
            field: field(id),
            value: Value::Text(text.into()),
        };
        let mut open = open(vec![item("1", "open")]);
        let id = open.add_change(to_column("1", 1));
        open.start_sending();
        open.ask_for_fields(id, Text::clean("Say why"), vec![field("why")]);
        let asking = Progress::Asking(Text::clean("Say why"), vec![field("why")]);
        assert_eq!(open.pending()[0].progress, asking);
        assert_eq!(open.start_sending(), []);

        open.add_answers(id, vec![answer("why", "no"), answer("when", "now")]);
        open.add_answers(id, vec![answer("why", "yes")]);

        let expected = Change::Move {
            item: ItemId::new("1"),
            to: Target::Column(1),
            answers: vec![answer("when", "now"), answer("why", "yes")],
        };
        assert_eq!(open.start_sending(), [(id, expected)]);
    }

    #[test]
    fn a_change_that_jira_did_not_take_yet_goes_again() {
        let mut open = open(vec![item("1", "open")]);
        let id = open.add_change(to_column("1", 1));
        open.start_sending();

        open.send_again_later(id);

        assert_eq!(open.start_sending().len(), 1);
    }

    use rules::Item;

    #[test]
    fn who_was_filled_in_for_the_move_keeps_the_item() {
        let assignee = FieldAnswer {
            field: Field {
                id: FieldId::new("assignee"),
                name: Text::clean("Assignee"),
                kind: FieldKind::Assignee,
                sent_with_move: true,
            },
            value: Value::Chosen(vec!["mira".into()]),
        };
        let mut open = open(vec![item("1", "open")]);
        let id = open.add_change(Change::Move {
            item: ItemId::new("1"),
            to: Target::Column(1),
            answers: vec![assignee],
        });
        open.start_sending();

        open.mark_saved(id, None, Instant::now());

        assert_eq!(open.pending().len(), 1);
    }
}
