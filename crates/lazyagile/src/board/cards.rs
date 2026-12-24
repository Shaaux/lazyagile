//! Which cards are in which column.

use std::collections::HashSet;

use rules::{Estimate, Item, ItemId};

use super::OpenBoard;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub item: ItemId,
    /// The item of a subtask, if that is in the same column.
    pub under: Option<ItemId>,
}

/// What a column adds up to. Subtasks aren't counted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Total {
    pub items: usize,
    /// Points or hours. Empty if the board has no estimates.
    pub estimate: Option<f64>,
}

impl OpenBoard {
    /// One list of cards per column, in order. A subtask follows its item if
    /// both are in the same column. Otherwise it stands below the other cards.
    pub fn cards(&self) -> Vec<Vec<Card>> {
        self.cards_with(self.subtasks)
    }

    fn cards_with(&self, subtasks: bool) -> Vec<Vec<Card>> {
        let items = self.items_on_board();
        let subtasks = if subtasks {
            self.subtasks_on_board(&items)
        } else {
            Vec::new()
        };
        (0..self.board.columns.len())
            .map(|column| self.cards_in(column, &items, &subtasks))
            .collect()
    }

    pub fn total(&self, column: usize) -> Total {
        let items = self.items_on_board();
        let here = items.iter().filter(|item| self.is_in(item, column));
        let estimate = here.clone().filter_map(|item| item.estimate).sum();
        Total {
            items: here.count(),
            estimate: (self.board.estimate != Estimate::None).then_some(estimate),
        }
    }

    /// How many cards are blocked and not done. Hiding the subtasks doesn't
    /// change that.
    pub fn blocked(&self) -> usize {
        let cards = self.cards_with(true);
        let shown = cards
            .iter()
            .flatten()
            .filter_map(|card| self.shown(&card.item));
        shown
            .filter(|item| item.blocked && !self.is_done(item))
            .count()
    }

    /// How many subtasks of an item are done, and how many it has.
    pub fn subtasks_done(&self, item: &Item) -> (usize, usize) {
        let done = item
            .subtasks
            .iter()
            .filter_map(|id| self.shown(id))
            .filter(|subtask| self.is_done(subtask))
            .count();
        (done, item.subtasks.len())
    }

    pub fn is_done(&self, item: &Item) -> bool {
        self.board
            .status(&item.status)
            .is_some_and(|status| status.group == rules::Group::Done)
    }

    fn items_on_board(&self) -> Vec<Item> {
        self.shown_order()
            .iter()
            .filter_map(|id| self.shown(id))
            .filter(|item| !item.is_subtask())
            .collect()
    }

    /// First those an item lists, in its own order. Then those whose item
    /// isn't on the board.
    fn subtasks_on_board(&self, items: &[Item]) -> Vec<Item> {
        let mut seen = HashSet::new();
        let listed = items.iter().flat_map(|item| item.subtasks.clone());
        listed
            .chain(self.shown_order())
            .filter(|id| seen.insert(id.clone()))
            .filter_map(|id| self.shown(&id))
            .filter(Item::is_subtask)
            .collect()
    }

    fn cards_in(&self, column: usize, items: &[Item], subtasks: &[Item]) -> Vec<Card> {
        let mut follow = Vec::new();
        for item in items.iter().filter(|item| self.is_in(item, column)) {
            follow.push(Card {
                item: item.id.clone(),
                under: None,
            });
            let own = subtasks
                .iter()
                .filter(|subtask| self.is_in(subtask, column) && belongs_to(subtask, item));
            follow.extend(own.map(|subtask| Card {
                item: subtask.id.clone(),
                under: Some(item.id.clone()),
            }));
        }
        let alone = subtasks
            .iter()
            .filter(|subtask| self.is_in(subtask, column))
            .filter(|subtask| !follow.iter().any(|card| card.item == subtask.id))
            .map(|subtask| Card {
                item: subtask.id.clone(),
                under: None,
            })
            .collect::<Vec<_>>();
        follow.extend(alone);
        follow
    }

    fn is_in(&self, item: &Item, column: usize) -> bool {
        self.board.column_of(&item.status) == Some(column)
    }
}

fn belongs_to(subtask: &Item, item: &Item) -> bool {
    subtask
        .parent
        .as_ref()
        .is_some_and(|parent| parent.id == item.id)
}

#[cfg(test)]
mod tests {
    use super::super::sample::{item, open, subtask};
    use super::*;

    /// The numbers in each column. A subtask below its own item has a `+`.
    fn columns(open: &OpenBoard) -> Vec<String> {
        let name = |card: &Card| {
            let mark = if card.under.is_some() { "+" } else { "" };
            format!("{mark}{}", card.item.as_str())
        };
        open.cards()
            .iter()
            .map(|cards| cards.iter().map(name).collect::<Vec<_>>().join(" "))
            .collect()
    }

    fn with_subtasks(id: &str, status: &str, subtasks: &[&str]) -> Item {
        Item {
            subtasks: subtasks.iter().map(|id| ItemId::new(*id)).collect(),
            ..item(id, status)
        }
    }

    #[test]
    fn an_item_is_in_the_column_of_its_status() {
        let open = open(vec![
            item("1", "testing"),
            item("2", "open"),
            item("3", "doing"),
            item("4", "hidden"),
        ]);

        assert_eq!(columns(&open), ["2", "1 3", ""]);
    }

    #[test]
    fn a_subtask_follows_its_item_or_stands_below_the_others() {
        let open = open(vec![
            with_subtasks("1", "doing", &["5", "4", "6"]),
            item("2", "doing"),
            item("3", "done"),
            subtask("4", "1", "doing"),
            subtask("5", "1", "testing"),
            subtask("6", "1", "done"),
            subtask("7", "elsewhere", "doing"),
        ]);

        assert_eq!(columns(&open), ["", "1 +5 +4 2 7", "3 6"]);
    }

    #[test]
    fn a_listed_subtask_shows_even_if_the_numbers_leave_it_out() {
        let mut open = open(vec![with_subtasks("1", "doing", &["2"])]);
        open.items_loaded(&[ItemId::new("2")], vec![subtask("2", "1", "done")]);

        assert_eq!(columns(&open), ["", "1", "2"]);
    }

    #[test]
    fn subtasks_can_be_hidden() {
        let mut open = open(vec![
            with_subtasks("1", "doing", &["2"]),
            subtask("2", "1", "doing"),
            subtask("3", "elsewhere", "done"),
        ]);
        open.subtasks = false;

        assert_eq!(columns(&open), ["", "1", ""]);
    }

    #[test]
    fn a_total_leaves_out_subtasks() {
        let estimated = |mut item: Item, estimate| {
            item.estimate = Some(estimate);
            item
        };
        let mut open = open(vec![
            estimated(item("1", "doing"), 3.0),
            estimated(item("2", "testing"), 0.5),
            item("3", "doing"),
            estimated(subtask("4", "1", "doing"), 8.0),
        ]);

        let total = Total {
            items: 3,
            estimate: Some(3.5),
        };
        assert_eq!(open.total(1), total);

        open.board.estimate = Estimate::None;
        assert_eq!(open.total(1).estimate, None);
    }

    #[test]
    fn counts_what_is_blocked_also_when_subtasks_are_hidden() {
        let blocked = |item| Item {
            blocked: true,
            ..item
        };
        let mut open = open(vec![
            blocked(item("1", "open")),
            blocked(subtask("2", "3", "doing")),
            item("3", "doing"),
            blocked(item("4", "done")),
            blocked(item("5", "hidden")),
        ]);
        assert_eq!(open.blocked(), 2);

        open.show_subtasks(false);

        assert_eq!(open.blocked(), 2);
    }

    #[test]
    fn counts_the_subtasks_that_are_done() {
        let open = open(vec![
            with_subtasks("1", "doing", &["2", "3", "4", "5"]),
            subtask("2", "1", "done"),
            subtask("3", "1", "doing"),
            subtask("4", "1", "done"),
        ]);
        let item = open.shown(&ItemId::new("1")).unwrap();

        assert_eq!(open.subtasks_done(&item), (2, 4));
    }
}
