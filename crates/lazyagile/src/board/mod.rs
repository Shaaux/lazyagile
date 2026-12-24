//! The board that is open: what Jira last sent, with my own changes on top.

mod cards;
mod check;
mod cursor;
mod pending;
#[cfg(test)]
pub(crate) mod sample;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

pub use cards::{Card, Total};
pub use check::Checked;
pub use cursor::Cursor;
pub use pending::{Before, ChangeId, Pending, Progress};

use rules::{Board, Item, ItemId, Person, ProjectId, Rights};

use crate::change::{Change, Side, Target};

/// What still has to arrive before the whole board is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loading {
    /// Nobody knows yet what is on the board.
    Numbers,
    /// This many items.
    Items(usize),
    Done,
}

#[derive(Debug)]
pub struct OpenBoard {
    pub board: Board,
    pub me: Person,
    pub rights: HashMap<ProjectId, Rights>,
    /// Whether subtasks have their own cards.
    subtasks: bool,
    numbers_known: bool,
    order: Vec<ItemId>,
    saved: HashMap<ItemId, Item>,
    pending: Vec<Pending>,
    cursor: Cursor,
    next_change: u64,
    /// When the newest check or load that was used had started.
    current_since: Instant,
}

impl OpenBoard {
    pub fn new(board: Board, me: Person, now: Instant) -> Self {
        Self {
            board,
            me,
            rights: HashMap::new(),
            subtasks: true,
            numbers_known: false,
            order: Vec::new(),
            saved: HashMap::new(),
            pending: Vec::new(),
            cursor: Cursor::default(),
            next_change: 0,
            current_since: now,
        }
    }

    pub fn current_since(&self) -> Instant {
        self.current_since
    }

    /// An item as I should see it, my unsaved changes included.
    pub fn shown(&self, id: &ItemId) -> Option<Item> {
        self.item(id).map(Cow::into_owned)
    }

    /// The same, but only copied if I changed it. A board can have thousands.
    fn item(&self, id: &ItemId) -> Option<Cow<'_, Item>> {
        self.item_with(id, &self.pending)
    }

    /// An item with only these changes.
    fn item_with(&self, id: &ItemId, pending: &[Pending]) -> Option<Cow<'_, Item>> {
        let mut item = Cow::Borrowed(self.saved.get(id)?);
        for pending in pending.iter().filter(|other| other.change.item() == id) {
            self.apply(&pending.change, item.to_mut());
        }
        Some(item)
    }

    /// The order of the board as I should see it.
    pub fn shown_order(&self) -> Vec<ItemId> {
        self.order_with(&self.pending)
    }

    fn order_with(&self, pending: &[Pending]) -> Vec<ItemId> {
        let away: HashSet<_> = pending
            .iter()
            .filter_map(|pending| match &pending.change {
                Change::Move { item, to, .. } if self.leads_away(to) => Some(item),
                _ => None,
            })
            .collect();
        let parent_is_away = |id: &ItemId| {
            let subtask = self.saved.get(id).filter(|item| item.is_subtask());
            let parent = subtask.and_then(|item| item.parent.as_ref());
            parent.is_some_and(|parent| away.contains(&parent.id))
        };
        let mut order = self.ranked_order(pending);
        order.retain(|id| !away.contains(id) && !parent_is_away(id));
        order
    }

    fn ranked_order(&self, pending: &[Pending]) -> Vec<ItemId> {
        let mut order = self.order.clone();
        for pending in pending {
            if let Change::Rank {
                item,
                next_to,
                side,
            } = &pending.change
            {
                place(&mut order, item, next_to, *side);
            }
        }
        order
    }

    /// What Jira last said about an item.
    pub fn saved(&self, id: &ItemId) -> Option<&Item> {
        self.saved.get(id)
    }

    /// Takes the numbers of everything on the board, before the items arrive.
    pub fn numbers_loaded(&mut self, order: Vec<ItemId>) {
        self.numbers_known = true;
        self.order = order;
        self.follow();
    }

    pub fn loading(&self) -> Loading {
        match self.missing().len() {
            _ if !self.numbers_known => Loading::Numbers,
            0 => Loading::Done,
            items => Loading::Items(items),
        }
    }

    /// Takes the items that were asked for. An item that didn't come was
    /// deleted in the meantime.
    pub fn items_loaded(&mut self, asked: &[ItemId], items: Vec<Item>) {
        let arrived: HashSet<_> = items.iter().map(|item| item.id.clone()).collect();
        for item in items {
            self.save(item);
        }
        let gone = asked.iter().filter(|id| !arrived.contains(id));
        self.remove(&gone.cloned().collect());
        self.follow();
    }

    /// Forgets items that don't exist any more.
    fn remove(&mut self, gone: &HashSet<ItemId>) {
        if gone.is_empty() {
            return;
        }
        self.order.retain(|id| !gone.contains(id));
        self.saved.retain(|id, _| !gone.contains(id));
        for item in self.saved.values_mut() {
            item.subtasks.retain(|id| !gone.contains(id));
        }
    }

    /// The items that belong on the board but didn't arrive yet.
    pub fn missing(&self) -> Vec<ItemId> {
        let subtasks = self
            .order
            .iter()
            .filter_map(|id| self.saved.get(id))
            .flat_map(|item| &item.subtasks);
        let mut seen = HashSet::new();
        self.order
            .iter()
            .chain(subtasks)
            .filter(|id| !self.saved.contains_key(id) && seen.insert(*id))
            .cloned()
            .collect()
    }

    /// Everything that is on the board, also what is still loading.
    pub fn known(&self) -> HashSet<ItemId> {
        self.order
            .iter()
            .chain(self.saved.keys())
            .cloned()
            .chain(self.missing())
            .collect()
    }

    /// Keeps the newest version of an item. Answers can arrive in the wrong
    /// order, so an older one is ignored.
    fn save(&mut self, item: Item) {
        let newer = self
            .saved
            .get(&item.id)
            .is_none_or(|known| known.updated <= item.updated);
        if newer {
            self.saved.insert(item.id.clone(), item);
        }
    }

    fn apply(&self, change: &Change, item: &mut Item) {
        match change {
            Change::Move {
                to: Target::Column(column),
                ..
            } => {
                // Which status it gets is up to Jira. Until then, the first.
                let there = self.board.column_of(&item.status) == Some(*column);
                let first = self
                    .board
                    .columns
                    .get(*column)
                    .and_then(|column| column.statuses.first());
                if let (false, Some(status)) = (there, first) {
                    item.status = status.id.clone();
                }
            }
            Change::Move {
                to: Target::Status(status),
                ..
            } => item.status = status.clone(),
            Change::AssignToMe { .. } => item.person = Some(self.me.clone()),
            Change::Move {
                to: Target::Sprint(_) | Target::Backlog,
                ..
            }
            | Change::Rank { .. } => {}
        }
    }

    fn leads_away(&self, to: &Target) -> bool {
        match to {
            Target::Column(_) | Target::Status(_) => false,
            Target::Sprint(sprint) => {
                self.board.running_sprint().map(|running| &running.id) != Some(sprint)
            }
            Target::Backlog => true,
        }
    }
}

/// Puts an item directly before or after another one.
fn place(order: &mut Vec<ItemId>, item: &ItemId, next_to: &ItemId, side: Side) {
    if item == next_to || !order.contains(item) || !order.contains(next_to) {
        return;
    }
    order.retain(|id| id != item);
    let neighbor = order.iter().position(|id| id == next_to).unwrap_or(0);
    let position = match side {
        Side::Before => neighbor,
        Side::After => neighbor + 1,
    };
    order.insert(position, item.clone());
}

#[cfg(test)]
mod tests {
    use super::sample::{board, item, open, subtask};
    use super::*;

    fn ids(ids: &[&str]) -> Vec<ItemId> {
        ids.iter().map(|id| ItemId::new(*id)).collect()
    }

    #[test]
    fn asks_for_what_did_not_arrive_and_for_listed_subtasks() {
        let mut open = OpenBoard::new(board(), sample::me(), Instant::now());
        open.numbers_loaded(ids(&["1", "2"]));
        assert_eq!(open.missing(), ids(&["1", "2"]));

        let mut first = item("1", "open");
        first.subtasks = ids(&["3"]);
        open.items_loaded(&ids(&["1"]), vec![first]);

        assert_eq!(open.missing(), ids(&["2", "3"]));
        assert_eq!(open.known(), HashSet::from_iter(ids(&["1", "2", "3"])));
    }

    #[test]
    fn an_item_that_was_deleted_while_loading_is_not_asked_for_again() {
        let mut open = OpenBoard::new(board(), sample::me(), Instant::now());
        open.numbers_loaded(ids(&["1", "2"]));
        let mut first = item("1", "open");
        first.subtasks = ids(&["3", "4"]);
        open.items_loaded(&ids(&["1", "2"]), vec![first]);
        assert_eq!(open.missing(), ids(&["3", "4"]));
        open.items_loaded(&ids(&["3", "4"]), vec![subtask("4", "1", "open")]);

        assert_eq!(open.missing(), []);
        assert_eq!(open.shown_order(), ids(&["1"]));
    }

    #[test]
    fn an_older_answer_does_not_replace_a_newer_one() {
        let mut open = open(vec![item("1", "open")]);
        let mut newer = item("1", "doing");
        newer.updated = "2026-12-24T12:00:00Z".parse().unwrap();
        let mut older = item("1", "done");
        older.updated = "2026-12-24T11:59:59Z".parse().unwrap();

        open.items_loaded(&ids(&["1"]), vec![newer.clone()]);
        open.items_loaded(&ids(&["1"]), vec![older]);

        assert_eq!(open.shown(&ItemId::new("1")), Some(newer));
    }

    #[test]
    fn a_subtask_leaves_the_board_with_its_item() {
        let mut open = open(vec![item("1", "open"), subtask("2", "1", "doing")]);

        open.change(Change::Move {
            item: ItemId::new("1"),
            to: Target::Backlog,
            answers: vec![],
        });

        assert_eq!(open.shown_order(), []);
    }

    #[test]
    fn places_an_item_beside_another() {
        let cases = [
            ("1", "3", Side::After, ["2", "3", "1"]),
            ("1", "3", Side::Before, ["2", "1", "3"]),
            ("3", "1", Side::Before, ["3", "1", "2"]),
            ("1", "1", Side::After, ["1", "2", "3"]),
            ("1", "gone", Side::After, ["1", "2", "3"]),
        ];
        for (item, next_to, side, expected) in cases {
            let mut order = ids(&["1", "2", "3"]);
            place(&mut order, &ItemId::new(item), &ItemId::new(next_to), side);
            assert_eq!(order, ids(&expected), "{item} {side:?} {next_to}");
        }
    }
}
