use rules::ItemId;

use super::{Card, OpenBoard};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cursor {
    pub item: Option<ItemId>,
    pub column: usize,
    pub position: usize,
}

impl OpenBoard {
    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }

    pub fn move_cursor_down(&mut self, cards: isize) {
        let position = self.cursor.position.saturating_add_signed(cards);
        self.go(self.cursor.column, position);
    }

    pub fn move_cursor_right(&mut self, columns: isize) {
        let last = self.board.columns.len().saturating_sub(1);
        let column = self.cursor.column.saturating_add_signed(columns).min(last);
        self.go(column, self.cursor.position);
    }

    pub fn move_cursor_to_first(&mut self) {
        self.go(self.cursor.column, 0);
    }

    pub fn move_cursor_to_last(&mut self) {
        self.go(self.cursor.column, usize::MAX);
    }

    pub(super) fn keep_cursor_on_item(&mut self) {
        let item = self.cursor.item.as_ref();
        let place = item.and_then(|item| {
            let its_item = || self.shown_item(item)?.parent.clone();
            self.place_of(item)
                .or_else(|| self.place_of(&its_item()?.id))
        });
        let (column, position) = place.unwrap_or((self.cursor.column, self.cursor.position));
        self.go(column, position);
    }

    fn place_of(&self, item: &ItemId) -> Option<(usize, usize)> {
        let cards = self.cards();
        cards.iter().enumerate().find_map(|(column, cards)| {
            let mut items = cards.iter().flat_map(Card::items);
            Some((column, items.position(|id| id == item)?))
        })
    }

    fn go(&mut self, column: usize, position: usize) {
        let cards = self.cards();
        let cards = cards.get(column).map_or_default(Vec::as_slice);
        let items: Vec<_> = cards.iter().flat_map(Card::items).collect();
        let position = position.min(items.len().saturating_sub(1));
        self.cursor = Cursor {
            item: items.get(position).map(|item| (*item).clone()),
            column,
            position,
        };
    }

    pub fn shows_subtasks(&self) -> bool {
        self.subtasks_visible
    }

    pub fn show_subtasks(&mut self, show: bool) {
        self.subtasks_visible = show;
        self.keep_cursor_on_item();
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

        open.move_cursor_down(1);
        assert_eq!(at(&open), ("2", 0, 1));
        open.move_cursor_down(5);
        assert_eq!(at(&open), ("3", 0, 2));
        open.move_cursor_down(-9);
        assert_eq!(at(&open), ("1", 0, 0));
        open.move_cursor_to_last();
        assert_eq!(at(&open), ("3", 0, 2));
        open.move_cursor_to_first();
        assert_eq!(at(&open), ("1", 0, 0));
    }

    #[test]
    fn moves_between_columns_also_empty_ones() {
        let mut open = open(vec![
            item("1", "open"),
            item("2", "open"),
            item("3", "done"),
        ]);
        open.move_cursor_down(1);

        open.move_cursor_right(1);
        assert_eq!(at(&open), ("none", 1, 0));
        open.move_cursor_right(1);
        assert_eq!(at(&open), ("3", 2, 0));
        open.move_cursor_right(1);
        assert_eq!(at(&open), ("3", 2, 0));
        open.move_cursor_right(-9);
        assert_eq!(at(&open), ("1", 0, 0));
    }

    #[test]
    fn follows_the_item_to_another_place_and_column() {
        let mut open = open(vec![item("1", "open"), item("2", "open")]);
        open.move_cursor_down(1);

        open.order_loaded(vec![ItemId::new("2"), ItemId::new("1")]);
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
        open.move_cursor_down(1);

        open.order_loaded(vec![ItemId::new("1"), ItemId::new("3")]);
        assert_eq!(at(&open), ("3", 0, 1));

        open.order_loaded(vec![ItemId::new("1")]);
        assert_eq!(at(&open), ("1", 0, 0));
    }

    #[test]
    fn goes_through_the_subtasks_of_a_card_to_the_next_card() {
        let mut open = open(vec![
            item("1", "open"),
            item("2", "open"),
            subtask("3", "1", "done"),
            subtask("4", "1", "open"),
        ]);

        for expected in [("3", 0, 1), ("4", 0, 2), ("2", 0, 3)] {
            open.move_cursor_down(1);
            assert_eq!(at(&open), expected);
        }
    }

    #[test]
    fn a_subtask_that_leaves_the_card_hands_the_cursor_to_its_item() {
        let on_the_second = || {
            let mut open = open(vec![
                item("1", "done"),
                item("2", "done"),
                subtask("3", "2", "doing"),
                subtask("4", "2", "doing"),
            ]);
            open.move_cursor_right(2);
            open.move_cursor_down(3);
            assert_eq!(at(&open), ("4", 2, 3));
            open
        };

        let mut hidden = on_the_second();
        hidden.show_subtasks(false);
        assert_eq!(at(&hidden), ("2", 2, 1));
        assert!(!hidden.shows_subtasks());

        let mut done = on_the_second();
        done.items_loaded(&[ItemId::new("4")], vec![subtask("4", "2", "done")]);
        assert_eq!(at(&done), ("2", 2, 1));
    }
}
