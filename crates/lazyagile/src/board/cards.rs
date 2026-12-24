use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use rules::{Estimate, Item, ItemId};

use super::OpenBoard;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub item: ItemId,
    pub parent_card: Option<ItemId>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Total {
    pub items: usize,
    pub estimate: Option<f64>,
}

impl OpenBoard {
    pub fn cards(&self) -> Vec<Vec<Card>> {
        let items = self.items_on_board();
        let subtasks = if self.subtasks_visible {
            self.subtasks_on_board(&items)
        } else {
            Vec::new()
        };
        let mut columns = vec![Vec::new(); self.board.columns.len()];
        let places: HashMap<_, _> = items
            .iter()
            .map(|item| (&item.id, self.column_of(item)))
            .collect();
        let mut below: HashMap<&ItemId, Vec<Card>> = HashMap::new();
        let mut apart = Vec::new();
        for subtask in &subtasks {
            let column = self.column_of(subtask);
            let parent = subtask.parent.as_ref().map(|parent| &parent.id);
            let beside = parent.filter(|parent| places.get(parent) == Some(&column));
            let card = Card {
                item: subtask.id.clone(),
                parent_card: beside.cloned(),
            };
            match beside {
                Some(parent) => below.entry(parent).or_default().push(card),
                None => apart.push((column, card)),
            }
        }
        let mut add = |column: Option<usize>, card| {
            if let Some(cards) = column.and_then(|column| columns.get_mut(column)) {
                cards.push(card);
            }
        };
        for item in &items {
            let column = self.column_of(item);
            let card = Card {
                item: item.id.clone(),
                parent_card: None,
            };
            add(column, card);
            for card in below.remove(&item.id).unwrap_or_default() {
                add(column, card);
            }
        }
        for (column, card) in apart {
            add(column, card);
        }
        columns
    }

    pub fn column_total(&self, column: usize) -> Total {
        let items = self.items_on_board();
        let here = items
            .iter()
            .filter(|item| self.column_of(item) == Some(column));
        let estimate = here.clone().filter_map(|item| item.estimate).sum();
        Total {
            items: here.count(),
            estimate: (self.board.estimate != Estimate::None).then_some(estimate),
        }
    }

    pub fn count_blocked(&self) -> usize {
        let items = self.items_on_board();
        let subtasks = self.subtasks_on_board(&items);
        let stuck = |item: &&Cow<'_, Item>| {
            item.blocked && !self.is_done(item) && self.column_of(item).is_some()
        };
        items.iter().chain(&subtasks).filter(stuck).count()
    }

    pub fn count_done_subtasks(&self, item: &Item) -> (usize, usize) {
        let done = item
            .subtasks
            .iter()
            .filter_map(|id| self.shown_item(id))
            .filter(|subtask| self.is_done(subtask))
            .count();
        (done, item.subtasks.len())
    }

    pub fn is_done(&self, item: &Item) -> bool {
        self.board
            .status(&item.status)
            .is_some_and(|status| status.group == rules::Group::Done)
    }

    fn items_on_board(&self) -> Vec<Cow<'_, Item>> {
        self.shown_order()
            .iter()
            .filter_map(|id| self.shown_item(id))
            .filter(|item| !item.is_subtask())
            .collect()
    }

    fn subtasks_on_board(&self, items: &[Cow<'_, Item>]) -> Vec<Cow<'_, Item>> {
        let order = self.shown_order();
        let mut seen = HashSet::new();
        let listed = items.iter().flat_map(|item| &item.subtasks);
        listed
            .chain(&order)
            .filter(|id| seen.insert(*id))
            .filter_map(|id| self.shown_item(id))
            .filter(|item| item.is_subtask())
            .collect()
    }

    fn column_of(&self, item: &Item) -> Option<usize> {
        self.board.column_of(&item.status)
    }
}

#[cfg(test)]
mod tests {
    use super::super::sample::{item, open, subtask};
    use super::*;

    fn columns(open: &OpenBoard) -> Vec<String> {
        let name = |card: &Card| {
            let mark = if card.parent_card.is_some() { "+" } else { "" };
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
        open.show_subtasks(false);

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
        assert_eq!(open.column_total(1), total);

        open.board.estimate = Estimate::None;
        assert_eq!(open.column_total(1).estimate, None);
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
        assert_eq!(open.count_blocked(), 2);

        open.show_subtasks(false);

        assert_eq!(open.count_blocked(), 2);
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

        assert_eq!(open.count_done_subtasks(&item), (2, 4));
    }
}
