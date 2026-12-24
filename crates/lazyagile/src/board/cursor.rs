//! The cursor stays on an item, not on a place.

use rules::ItemId;

use super::OpenBoard;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cursor {
    pub item: Option<ItemId>,
    pub column: usize,
    /// Where the item was, for when it disappears.
    pub position: usize,
}

impl OpenBoard {
    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }

    /// Goes some cards down, or up.
    pub fn step(&mut self, cards: isize) {
        let position = self.cursor.position.saturating_add_signed(cards);
        self.go(self.cursor.column, position);
    }

    /// Goes some columns to the right, or left.
    pub fn step_aside(&mut self, columns: isize) {
        let last = self.board.columns.len().saturating_sub(1);
        let column = self.cursor.column.saturating_add_signed(columns).min(last);
        self.go(column, self.cursor.position);
    }

    pub fn go_to_first(&mut self) {
        self.go(self.cursor.column, 0);
    }

    pub fn go_to_last(&mut self) {
        self.go(self.cursor.column, usize::MAX);
    }

    /// Finds the item again after something on the board changed. If it is
    /// gone, the cursor goes to the item that took its place, or the last one.
    pub(super) fn follow(&mut self) {
        let cards = self.cards();
        let item = self.cursor.item.as_ref();
        let found = cards.iter().enumerate().find_map(|(column, cards)| {
            let position = cards.iter().position(|card| Some(&card.item) == item)?;
            Some((column, position))
        });
        if let Some((column, position)) = found {
            self.cursor.column = column;
            self.cursor.position = position;
        } else {
            self.go(self.cursor.column, self.cursor.position);
        }
    }

    fn go(&mut self, column: usize, position: usize) {
        let cards = self.cards();
        let here = cards.get(column).map_or_default(Vec::as_slice);
        let position = position.min(here.len().saturating_sub(1));
        self.cursor = Cursor {
            item: here.get(position).map(|card| card.item.clone()),
            column,
            position,
        };
    }

    pub fn shows_subtasks(&self) -> bool {
        self.subtasks
    }

    pub fn show_subtasks(&mut self, show: bool) {
        self.subtasks = show;
        self.follow();
    }
}

#[cfg(test)]
mod tests {
    use super::super::sample::{item, open, subtask};
    use super::*;

    fn at(open: &OpenBoard) -> (&str, usize, usize) {
        let cursor = open.cursor();
        let item = cursor.item.as_ref().map_or("none", ItemId::as_str);
        (item, cursor.column, cursor.position)
    }

    #[test]
    fn starts_on_the_first_card() {
        assert_eq!(at(&open(vec![item("1", "open")])), ("1", 0, 0));
    }

    #[test]
    fn moves_within_the_column_and_stops_at_its_ends() {
        let mut open = open(vec![
            item("1", "open"),
            item("2", "open"),
            item("3", "open"),
        ]);

        open.step(1);
        assert_eq!(at(&open), ("2", 0, 1));
        open.step(5);
        assert_eq!(at(&open), ("3", 0, 2));
        open.step(-9);
        assert_eq!(at(&open), ("1", 0, 0));
        open.go_to_last();
        assert_eq!(at(&open), ("3", 0, 2));
        open.go_to_first();
        assert_eq!(at(&open), ("1", 0, 0));
    }

    #[test]
    fn moves_between_columns_also_empty_ones() {
        let mut open = open(vec![
            item("1", "open"),
            item("2", "open"),
            item("3", "done"),
        ]);
        open.step(1);

        open.step_aside(1);
        assert_eq!(at(&open), ("none", 1, 0));
        open.step_aside(1);
        assert_eq!(at(&open), ("3", 2, 0));
        open.step_aside(1);
        assert_eq!(at(&open), ("3", 2, 0));
        open.step_aside(-9);
        assert_eq!(at(&open), ("1", 0, 0));
    }

    #[test]
    fn follows_the_item_to_another_place_and_column() {
        let mut open = open(vec![item("1", "open"), item("2", "open")]);
        open.step(1);

        open.numbers_loaded(vec![ItemId::new("2"), ItemId::new("1")]);
        assert_eq!(at(&open), ("2", 0, 0));

        open.items_loaded(&[ItemId::new("2")], vec![item("2", "done")]);
        assert_eq!(at(&open), ("2", 2, 0));
    }

    #[test]
    fn goes_to_the_item_that_took_the_place() {
        let mut open = open(vec![
            item("1", "open"),
            item("2", "open"),
            item("3", "open"),
        ]);
        open.step(1);

        open.numbers_loaded(vec![ItemId::new("1"), ItemId::new("3")]);
        assert_eq!(at(&open), ("3", 0, 1));

        open.numbers_loaded(vec![ItemId::new("1")]);
        assert_eq!(at(&open), ("1", 0, 0));
    }

    #[test]
    fn leaves_a_subtask_that_gets_hidden() {
        let mut open = open(vec![item("1", "open"), subtask("2", "1", "open")]);
        open.step(1);
        assert_eq!(at(&open).0, "2");

        open.show_subtasks(false);

        assert_eq!(at(&open), ("1", 0, 0));
        assert!(!open.shows_subtasks());
    }
}
