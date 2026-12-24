use std::collections::HashMap;
use std::ops::Range;

use rules::{Board, BoardId};

use crate::jira::BoardName;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoardList {
    pub names: Option<Vec<BoardName>>,
    pub details: HashMap<BoardId, Board>,
    pub selected: usize,
}

impl BoardList {
    pub fn move_selection(&mut self, boards: isize) {
        let last = self.count().saturating_sub(1);
        self.selected = self.selected.saturating_add_signed(boards).min(last);
    }

    pub fn selected_board(&self) -> Option<&BoardName> {
        self.names.as_ref()?.get(self.selected)
    }

    pub fn visible(&self, room: usize) -> Range<usize> {
        let first = (self.selected + 1).saturating_sub(room);
        first..self.count().min(first + room)
    }

    pub fn visible_without_details(&self, room: usize) -> Vec<BoardId> {
        let names = self.names.as_deref().unwrap_or_default();
        let visible = names.get(self.visible(room)).unwrap_or_default();
        let ids = visible.iter().map(|board| &board.id);
        ids.filter(|id| !self.details.contains_key(id))
            .cloned()
            .collect()
    }

    fn count(&self) -> usize {
        self.names.as_ref().map_or(0, Vec::len)
    }
}

#[cfg(test)]
mod tests {
    use rules::Text;

    use super::*;
    use crate::board::sample::board;

    fn list(count: u32) -> BoardList {
        let name = |id: u32| BoardName {
            id: BoardId::new(id.to_string()),
            name: Text::clean("Board"),
        };
        BoardList {
            names: Some((0..count).map(name).collect()),
            ..BoardList::default()
        }
    }

    #[test]
    fn stays_inside_the_list() {
        let mut list = list(3);
        list.move_selection(-1);
        assert_eq!(list.selected, 0);
        list.move_selection(5);
        assert_eq!(list.selected_board().unwrap().id.as_str(), "2");

        let mut empty = BoardList::default();
        empty.move_selection(1);
        assert_eq!((empty.selected, empty.selected_board()), (0, None));
        assert_eq!(empty.visible(3), 0..0);
    }

    #[test]
    fn scrolls_with_the_selected_board() {
        let mut list = list(5);
        assert_eq!(list.visible(3), 0..3);
        list.move_selection(2);
        assert_eq!(list.visible(3), 0..3);
        list.move_selection(1);
        assert_eq!(list.visible(3), 1..4);
        assert_eq!(list.visible(9), 0..5);
    }

    #[test]
    fn asks_only_about_boards_on_screen() {
        let mut list = list(9);
        list.move_selection(3);
        list.details.insert(BoardId::new("2"), board());

        let ids = list.visible_without_details(3);

        assert_eq!(ids, [BoardId::new("1"), BoardId::new("3")]);
        assert_eq!(BoardList::default().visible_without_details(3), []);
    }
}
