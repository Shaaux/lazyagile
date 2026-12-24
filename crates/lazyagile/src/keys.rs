//! Every key, in one list. It decides what a key does, what the bottom line
//! shows and what `?` lists.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Go(Tab),
    NextTab,
    PreviousTab,
    ShowKeys,
    Back,
    Quit,
    Down,
    Up,
    Left,
    Right,
    First,
    Last,
    FoldSubtasks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Home,
    Board,
    Backlog,
    Epics,
    Issues,
    Dev,
}

impl Tab {
    pub const ALL: [Self; 6] = [
        Self::Home,
        Self::Board,
        Self::Backlog,
        Self::Epics,
        Self::Issues,
        Self::Dev,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Board => "Board",
            Self::Backlog => "Backlog",
            Self::Epics => "Epics",
            Self::Issues => "Issues",
            Self::Dev => "Dev",
        }
    }

    /// The release that brings this tab, if it isn't there yet.
    pub fn comes_in(self) -> Option<&'static str> {
        match self {
            Self::Board => None,
            Self::Backlog | Self::Epics | Self::Issues => Some("v0.3"),
            Self::Home => Some("v0.4"),
            Self::Dev => Some("v0.5"),
        }
    }
}

/// Where a key works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// In every place, unless that place uses the key itself.
    Everywhere,
    Board,
    /// The list of all keys.
    Keys,
}

impl Place {
    pub fn name(self) -> &'static str {
        match self {
            Self::Everywhere => "Everywhere",
            Self::Board => "On the board",
            Self::Keys => "In this list",
        }
    }
}

/// Keys that belong together, such as down and up.
#[derive(Debug)]
pub struct Entry {
    pub place: Place,
    pub keys: &'static [(&'static str, Action)],
    pub help: &'static str,
    /// What the bottom line says, if it shows these keys.
    pub short: Option<&'static str>,
}

const fn entry(
    place: Place,
    keys: &'static [(&'static str, Action)],
    help: &'static str,
    short: Option<&'static str>,
) -> Entry {
    Entry {
        place,
        keys,
        help,
        short,
    }
}

pub const KEYS: &[Entry] = &[
    entry(
        Place::Board,
        &[("j", Action::Down), ("k", Action::Up)],
        "next card, previous card",
        Some("card"),
    ),
    entry(
        Place::Board,
        &[("h", Action::Left), ("l", Action::Right)],
        "column to the left, to the right",
        Some("column"),
    ),
    entry(
        Place::Board,
        &[("gg", Action::First), ("G", Action::Last)],
        "first card, last card",
        None,
    ),
    entry(
        Place::Board,
        &[("z", Action::FoldSubtasks)],
        "hide or show subtasks",
        Some("subtasks"),
    ),
    entry(
        Place::Keys,
        &[("j", Action::Down), ("k", Action::Up)],
        "down, up",
        Some("down, up"),
    ),
    entry(
        Place::Keys,
        &[("gg", Action::First), ("G", Action::Last)],
        "to the top, to the end",
        None,
    ),
    entry(
        Place::Everywhere,
        &[
            ("1", Action::Go(Tab::Home)),
            ("2", Action::Go(Tab::Board)),
            ("3", Action::Go(Tab::Backlog)),
            ("4", Action::Go(Tab::Epics)),
            ("5", Action::Go(Tab::Issues)),
            ("6", Action::Go(Tab::Dev)),
        ],
        "go to a tab",
        None,
    ),
    entry(
        Place::Everywhere,
        &[("gt", Action::NextTab), ("gT", Action::PreviousTab)],
        "next tab, previous tab",
        None,
    ),
    entry(
        Place::Everywhere,
        &[("q", Action::Back), ("esc", Action::Back)],
        "back",
        None,
    ),
    entry(
        Place::Everywhere,
        &[("ctrl-c", Action::Quit)],
        "leave Lazyagile",
        None,
    ),
    entry(
        Place::Everywhere,
        &[("?", Action::ShowKeys)],
        "all keys",
        Some("all keys"),
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Action(Action),
    /// The first key of two.
    Begin,
    Nothing,
}

/// Looks up what was typed. The place itself comes first.
pub fn find(typed: &str, place: Place) -> Found {
    let keys = |place| {
        KEYS.iter()
            .filter(move |entry| entry.place == place)
            .flat_map(|entry| entry.keys)
    };
    let found = keys(place)
        .chain(keys(Place::Everywhere))
        .find(|(key, _)| *key == typed);
    if let Some((_, action)) = found {
        return Found::Action(*action);
    }
    let begins = keys(place)
        .chain(keys(Place::Everywhere))
        .any(|(key, _)| is_two_keys(key) && key.starts_with(typed));
    if begins { Found::Begin } else { Found::Nothing }
}

/// `gg` is two keys, and `esc` or `ctrl-c` is one.
fn is_two_keys(key: &str) -> bool {
    key.chars().count() == 2
}

/// What a key is called, also if we don't use it. Nothing if it was let go,
/// or if it only changes other keys.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "most keys only need the name that crossterm gives them"
)]
pub fn name(event: &KeyEvent) -> Option<String> {
    if event.kind == KeyEventKind::Release {
        return None;
    }
    let name = match event.code {
        KeyCode::Char(char) if event.modifiers.contains(KeyModifiers::CONTROL) => {
            format!("ctrl-{}", char.to_lowercase())
        }
        KeyCode::Char(' ') => "space".into(),
        KeyCode::Char(char) => char.to_string(),
        KeyCode::Enter => "enter".into(),
        KeyCode::Null
        | KeyCode::CapsLock
        | KeyCode::ScrollLock
        | KeyCode::NumLock
        | KeyCode::Modifier(_) => return None,
        other => other.to_string().to_lowercase(),
    };
    Some(name)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use ratatui::crossterm::event::ModifierKeyCode;

    use super::*;

    #[test]
    fn no_key_is_used_twice_in_one_place() {
        for place in [Place::Everywhere, Place::Board, Place::Keys] {
            let keys: Vec<_> = KEYS
                .iter()
                .filter(|entry| entry.place == place)
                .flat_map(|entry| entry.keys)
                .map(|(key, _)| key)
                .collect();
            let different: HashSet<_> = keys.iter().collect();
            assert_eq!(keys.len(), different.len(), "{place:?}");
        }
    }

    #[test]
    fn finds_every_key_where_it_works() {
        for entry in KEYS {
            for (key, action) in entry.keys {
                assert_eq!(find(key, entry.place), Found::Action(*action), "{key}");
            }
        }
        assert_eq!(find("q", Place::Board), Found::Action(Action::Back));
        assert_eq!(find("z", Place::Keys), Found::Nothing);
    }

    #[test]
    fn waits_for_the_second_key() {
        assert_eq!(find("g", Place::Board), Found::Begin);
        assert_eq!(find("g", Place::Keys), Found::Begin);
        assert_eq!(find("gx", Place::Board), Found::Nothing);
        assert_eq!(find("e", Place::Board), Found::Nothing);
        assert_eq!(find("x", Place::Board), Found::Nothing);
    }

    /// Otherwise a second `g` would only start waiting again.
    #[test]
    fn a_repeated_first_key_always_does_something() {
        for place in [Place::Board, Place::Keys] {
            assert_eq!(find("gg", place), Found::Action(Action::First));
        }
    }

    #[test]
    fn names_the_keys_we_use() {
        let named = |code, modifiers| name(&KeyEvent::new(code, modifiers));
        let none = KeyModifiers::NONE;

        assert_eq!(named(KeyCode::Char('j'), none).as_deref(), Some("j"));
        assert_eq!(
            named(KeyCode::Char('G'), KeyModifiers::SHIFT).as_deref(),
            Some("G")
        );
        assert_eq!(
            named(KeyCode::Char('C'), KeyModifiers::CONTROL).as_deref(),
            Some("ctrl-c")
        );
        assert_eq!(named(KeyCode::Enter, none).as_deref(), Some("enter"));
        assert_eq!(named(KeyCode::Esc, none).as_deref(), Some("esc"));
        for (code, name) in [
            (KeyCode::Down, "down"),
            (KeyCode::Tab, "tab"),
            (KeyCode::F(1), "f1"),
            (KeyCode::Char(' '), "space"),
        ] {
            assert_eq!(named(code, none).as_deref(), Some(name));
        }
        assert_eq!(named(KeyCode::CapsLock, none), None);
        let shift = KeyCode::Modifier(ModifierKeyCode::LeftShift);
        assert_eq!(named(shift, KeyModifiers::SHIFT), None);
        let mut released = KeyEvent::new(KeyCode::Char('j'), none);
        released.kind = KeyEventKind::Release;
        assert_eq!(name(&released), None);
    }

    #[test]
    fn only_a_tab_that_is_missing_names_a_release() {
        let missing: Vec<_> = Tab::ALL
            .into_iter()
            .filter(|tab| tab.comes_in().is_some())
            .map(Tab::name)
            .collect();

        assert_eq!(missing, ["Home", "Backlog", "Epics", "Issues", "Dev"]);
    }
}
