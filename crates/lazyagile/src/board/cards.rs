use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use rules::{Estimate, Item, ItemId};

use super::OpenBoard;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub item: ItemId,
    pub subtasks: Vec<ItemId>,
}

impl Card {
    pub fn items(&self) -> impl Iterator<Item = &ItemId> {
        std::iter::once(&self.item).chain(&self.subtasks)
    }
}

struct SubtaskPlaces<'a> {
    on_card_of: HashMap<ItemId, Vec<Cow<'a, Item>>>,
    on_own_card: Vec<Cow<'a, Item>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Total {
    pub items: usize,
    pub estimate: Option<f64>,
}

impl OpenBoard {
    pub fn cards(&self) -> Vec<Vec<Card>> {
        let mut columns = self.cards_with_subtasks();
        if !self.subtasks_visible {
            let is_subtask =
                |id: &ItemId| self.shown_item(id).is_some_and(|item| item.is_subtask());
            for cards in &mut columns {
                cards.retain(|card| !is_subtask(&card.item));
                for card in cards {
                    card.subtasks.clear();
                }
            }
        }
        columns
    }

    fn cards_with_subtasks(&self) -> Vec<Vec<Card>> {
        let items = self.items_on_board();
        let mut subtasks = self.subtask_places(&items);
        let mut columns = vec![Vec::new(); self.board.columns.len()];
        for item in items.iter().chain(&subtasks.on_own_card) {
            let mut on_card = subtasks.on_card_of.remove(&item.id).unwrap_or_default();
            if self.is_done(item) {
                on_card.retain(|subtask| !self.is_done(subtask));
            }
            let card = Card {
                item: item.id.clone(),
                subtasks: on_card.iter().map(|subtask| subtask.id.clone()).collect(),
            };
            let column = self.column_of(item);
            if let Some(cards) = column.and_then(|column| columns.get_mut(column)) {
                cards.push(card);
            }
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
        self.cards_with_subtasks()
            .iter()
            .flatten()
            .flat_map(Card::items)
            .filter_map(|id| self.shown_item(id))
            .filter(|item| item.blocked && !self.is_done(item))
            .count()
    }

    pub fn count_done_subtasks(&self, item: &Item) -> (usize, usize) {
        let is_part_of_item = |id: &&ItemId| match self.saved.get(*id) {
            Some(subtask) => {
                let parent = subtask.parent.as_ref();
                subtask.is_subtask() && parent.is_some_and(|parent| parent.id == item.id)
            }
            None => item.subtasks.contains(id),
        };
        let known = item.subtasks.iter().chain(&self.order);
        let subtasks: HashSet<_> = known.filter(is_part_of_item).collect();
        let shown = subtasks.iter().filter_map(|id| self.shown_item(id));
        let done = shown.filter(|subtask| self.is_done(subtask)).count();
        (done, subtasks.len())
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

    fn subtask_places(&self, items: &[Cow<'_, Item>]) -> SubtaskPlaces<'_> {
        let with_card = items.iter().filter(|item| self.column_of(item).is_some());
        let with_card: HashSet<_> = with_card.map(|item| &item.id).collect();
        let mut places = SubtaskPlaces {
            on_card_of: HashMap::new(),
            on_own_card: Vec::new(),
        };
        for subtask in self.subtasks_on_board(items) {
            let parent = subtask.parent.as_ref().map(|parent| parent.id.clone());
            match parent.filter(|parent| with_card.contains(parent)) {
                Some(parent) => places.on_card_of.entry(parent).or_default().push(subtask),
                None => places.on_own_card.push(subtask),
            }
        }
        places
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
            let subtasks: Vec<_> = card.subtasks.iter().map(ItemId::as_str).collect();
            match subtasks.as_slice() {
                [] => card.item.as_str().to_owned(),
                _ => format!("{}({})", card.item.as_str(), subtasks.join(" ")),
            }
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
    fn a_subtask_is_on_the_card_of_its_item_whatever_its_status_is() {
        let open = open(vec![
            with_subtasks("1", "doing", &["6", "5", "4", "7"]),
            item("2", "doing"),
            subtask("4", "1", "doing"),
            subtask("5", "1", "open"),
            subtask("6", "1", "done"),
            subtask("7", "1", "hidden"),
            subtask("8", "2", "open"),
        ]);

        assert_eq!(columns(&open), ["", "1(6 5 4 7) 2(8)", ""]);
    }

    #[test]
    fn an_item_that_is_done_lists_only_its_open_subtasks() {
        let open = open(vec![
            item("1", "done"),
            subtask("2", "1", "done"),
            subtask("3", "1", "doing"),
            subtask("4", "1", "canceled"),
        ]);

        assert_eq!(columns(&open), ["", "", "1(3)"]);
    }

    #[test]
    fn a_subtask_without_an_item_here_has_a_card_in_the_column_of_its_status() {
        let without_item = Item {
            parent: None,
            ..subtask("4", "", "done")
        };
        let mut open = open(vec![
            subtask("2", "elsewhere", "doing"),
            item("1", "doing"),
            with_subtasks("3", "hidden", &["5"]),
            without_item,
            subtask("6", "elsewhere", "hidden"),
        ]);
        open.items_loaded(&[ItemId::new("5")], vec![subtask("5", "3", "open")]);

        assert_eq!(columns(&open), ["5", "1 2", "4"]);
    }

    #[test]
    fn a_listed_subtask_shows_even_if_the_numbers_leave_it_out() {
        let mut open = open(vec![with_subtasks("1", "doing", &["2"])]);
        open.items_loaded(&[ItemId::new("2")], vec![subtask("2", "1", "done")]);

        assert_eq!(columns(&open), ["", "1(2)", ""]);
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
            blocked(subtask("6", "4", "open")),
            blocked(subtask("7", "4", "done")),
        ]);
        assert_eq!(open.count_blocked(), 3);

        open.show_subtasks(false);

        assert_eq!(open.count_blocked(), 3);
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

    #[test]
    fn counts_a_new_subtask_before_its_item_lists_it_and_not_one_that_left() {
        let open = open(vec![
            with_subtasks("1", "doing", &["2"]),
            subtask("2", "9", "done"),
            subtask("3", "1", "done"),
            subtask("4", "1", "doing"),
        ]);
        let item = open.shown(&ItemId::new("1")).unwrap();

        assert_eq!(open.count_done_subtasks(&item), (1, 2));
    }
}
