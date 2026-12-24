use std::collections::HashMap;

use jiff::Timestamp;
use rules::{Item, ItemId};

use super::{State, Window};
use crate::jira::Details;
use crate::screen;

#[derive(Clone, Debug, PartialEq)]
pub struct ItemCard {
    pub item: Item,
    pub details: Option<Details>,
    pub subtasks: HashMap<ItemId, Item>,
    pub selected_subtask: Option<ItemId>,
    pub top: usize,
    version_read: Option<Timestamp>,
}

impl ItemCard {
    pub fn new(item: Item) -> Self {
        Self {
            item,
            details: None,
            subtasks: HashMap::new(),
            selected_subtask: None,
            top: 0,
            version_read: None,
        }
    }

    pub fn position_of_selected(&self, subtasks: &[ItemId]) -> Option<usize> {
        let selected = self.selected_subtask.as_ref()?;
        subtasks.iter().position(|id| id == selected)
    }

    pub fn scroll(&mut self, lines: isize) {
        self.top = self.top.saturating_add_signed(lines);
    }
}

impl State {
    pub fn item_in_front(&self) -> Option<Item> {
        if let Some(Window::Card(card)) = self.windows.last() {
            return Some(self.item_on(card));
        }
        let open = self.board.as_ref()?;
        open.shown(open.cursor().item.as_ref()?)
    }

    pub fn item_on(&self, card: &ItemCard) -> Item {
        let open = self.board.as_ref();
        let shown = open.and_then(|open| open.shown(&card.item.id));
        shown.unwrap_or_else(|| card.item.clone())
    }

    pub fn subtask_on(&self, card: &ItemCard, id: &ItemId) -> Option<Item> {
        let open = self.board.as_ref();
        let shown = open.and_then(|open| open.shown(id));
        shown.or_else(|| card.subtasks.get(id).cloned())
    }

    pub fn needs_details(&self, card: &ItemCard) -> bool {
        card.version_read
            .is_none_or(|read| read < self.version_from_jira(&card.item))
    }

    fn version_from_jira(&self, item: &Item) -> Timestamp {
        let open = self.board.as_ref();
        let known = open.and_then(|open| open.last_from_jira(&item.id));
        known.unwrap_or(item).updated
    }
}

pub fn open_item_under_cursor(state: &mut State) {
    match state.item_in_front() {
        Some(item) => open_card(state, item),
        None => state.message = Some("There is no card here".into()),
    }
}

fn open_card(state: &mut State, item: Item) {
    let card = Box::new(ItemCard::new(item));
    state.windows.push(Window::Card(card));
}

pub fn open_selected_subtask(state: &mut State) {
    let Some(Window::Card(card)) = state.windows.last() else {
        return;
    };
    let subtask = card.selected_subtask.as_ref();
    let problem = match subtask.map(|id| state.subtask_on(card, id)) {
        Some(Some(item)) => return open_card(state, item),
        Some(None) => "This subtask is still loading",
        None => "Select a subtask first, with j",
    };
    state.message = Some(problem.into());
}

pub fn select_next_subtask_or_scroll(state: &mut State, rows: isize) {
    let Some(Window::Card(card)) = state.windows.last() else {
        return;
    };
    let subtasks = state.item_on(card).subtasks;
    let selected = card.position_of_selected(&subtasks);
    let row = screen::layout_of_card(state, card).first_subtask + selected.unwrap_or(0);
    let next = match selected {
        _ if row < card.top => None,
        None if rows.is_positive() => Some(0),
        None => None,
        Some(selected) => selected.checked_add_signed(rows),
    };
    let next = next.and_then(|index| subtasks.get(index)).cloned();
    if let Some(Window::Card(card)) = state.windows.last_mut() {
        if next.is_none() {
            card.scroll(rows);
            return;
        }
        card.selected_subtask = next;
    }
    scroll_to_selected_subtask(state);
}

fn scroll_to_selected_subtask(state: &mut State) {
    let Some(Window::Card(card)) = state.windows.last() else {
        return;
    };
    let layout = screen::layout_of_card(state, card);
    if let (Some(Window::Card(card)), Some(row)) = (state.windows.last_mut(), layout.selected_row) {
        let lowest_top = (row + 1).saturating_sub(layout.room);
        card.top = card.top.max(lowest_top).min(row);
    }
}

pub fn refresh_cards(state: &mut State) {
    for index in 0..state.windows.len() {
        let Some(Window::Card(card)) = state.windows.get(index) else {
            continue;
        };
        let item = state.item_on(card);
        let last_top = screen::layout_of_card(state, card).last_top;
        let subtasks = item.subtasks.iter();
        let subtasks = subtasks.filter_map(|id| Some((id.clone(), state.subtask_on(card, id)?)));
        let subtasks = subtasks.collect();
        if let Some(Window::Card(card)) = state.windows.get_mut(index) {
            card.item = item;
            card.subtasks = subtasks;
            card.top = card.top.min(last_top);
        }
    }
}

pub fn details_arrived(state: &mut State, details: &Details) {
    let item = &details.item;
    if let Some(open) = &mut state.board
        && open.last_from_jira(&item.id).is_some()
    {
        open.items_loaded(&[], vec![item.clone()]);
    }
    for window in &mut state.windows {
        if let Window::Card(card) = window
            && card.item.id == item.id
        {
            card.item = item.clone();
            card.details = Some(details.clone());
            card.version_read = Some(item.updated);
        }
    }
}

pub fn close_card_of_gone_item(state: &mut State, gone: &ItemId) {
    let is_gone = |window: &Window| match window {
        Window::Card(card) => card.item.id == *gone,
        Window::Keys { .. }
        | Window::Account { .. }
        | Window::Boards(_)
        | Window::SignIn(_)
        | Window::Move(_)
        | Window::Form(_)
        | Window::KeepInFile(_) => false,
    };
    state.windows.retain(|window| !is_gone(window));
    state.message = Some("This item is gone from Jira, or you may not see it any more".into());
}
