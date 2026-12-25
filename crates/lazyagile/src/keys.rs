use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use rules::Rights;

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
    ShowBoards,
    ShowAccount,
    Enter,
    Yes,
    MoveCardLeft,
    MoveCardRight,
    MoveCardDown,
    MoveCardUp,
    ShowMoveMenu,
    MarkChoice,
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

    pub fn coming_in_release(self) -> Option<&'static str> {
        match self {
            Self::Board => None,
            Self::Backlog | Self::Epics | Self::Issues => Some("v0.3"),
            Self::Home => Some("v0.4"),
            Self::Dev => Some("v0.5"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Everywhere,
    Board,
    Reading,
    Boards,
    Text,
    Question,
    Card,
    Menu,
    Choices,
}

impl Place {
    pub const ALL: [Self; 9] = [
        Self::Board,
        Self::Everywhere,
        Self::Card,
        Self::Menu,
        Self::Choices,
        Self::Boards,
        Self::Text,
        Self::Question,
        Self::Reading,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Everywhere => "Everywhere",
            Self::Board => "On the board",
            Self::Reading => "In a list like this",
            Self::Boards => "In the list of boards",
            Self::Text => "While typing",
            Self::Question => "At a question",
            Self::Card => "On the card of an item",
            Self::Menu => "In the menu to move",
            Self::Choices => "In a list of choices",
        }
    }
}

#[derive(Debug)]
pub struct Entry {
    pub place: Place,
    pub keys: &'static [(&'static str, Action)],
    pub help: &'static str,
    pub short: Option<&'static str>,
    pub needs: Option<fn(&Rights) -> bool>,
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
        needs: None,
    }
}

pub const KEYS: &[Entry] = &[
    entry(
        Place::Board,
        &[("j", Action::Down), ("k", Action::Up)],
        "next card or subtask, previous one",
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
        &[("enter", Action::Enter)],
        "everything about this item",
        Some("open"),
    ),
    entry(
        Place::Board,
        &[("gg", Action::First), ("G", Action::Last)],
        "first card, last card",
        None,
    ),
    Entry {
        needs: Some(|rights| rights.move_items),
        ..entry(
            Place::Board,
            &[("H", Action::MoveCardLeft), ("L", Action::MoveCardRight)],
            "move the card to the next column",
            Some("move"),
        )
    },
    Entry {
        needs: Some(|rights| rights.order),
        ..entry(
            Place::Board,
            &[("J", Action::MoveCardDown), ("K", Action::MoveCardUp)],
            "move the card down or up",
            Some("order"),
        )
    },
    Entry {
        needs: Some(|rights| rights.move_items || rights.order),
        ..entry(
            Place::Board,
            &[("m", Action::ShowMoveMenu)],
            "move it to a status, sprint or backlog",
            Some("menu"),
        )
    },
    entry(
        Place::Board,
        &[("z", Action::FoldSubtasks)],
        "hide or show subtasks",
        Some("subtasks"),
    ),
    entry(
        Place::Card,
        &[("j", Action::Down), ("k", Action::Up)],
        "next subtask, previous subtask, or scroll",
        Some("subtask"),
    ),
    entry(
        Place::Card,
        &[("gg", Action::First), ("G", Action::Last)],
        "to the top, to the end",
        None,
    ),
    entry(
        Place::Card,
        &[("enter", Action::Enter)],
        "open the subtask",
        Some("open"),
    ),
    Entry {
        needs: Some(|rights| rights.move_items || rights.order),
        ..entry(
            Place::Card,
            &[("m", Action::ShowMoveMenu)],
            "move it to a status, sprint or backlog",
            Some("move"),
        )
    },
    entry(Place::Card, &[("q", Action::Back)], "back", Some("back")),
    entry(
        Place::Menu,
        &[("j", Action::Down), ("k", Action::Up)],
        "next place, previous place",
        Some("place"),
    ),
    entry(
        Place::Menu,
        &[("enter", Action::Enter)],
        "move it there",
        Some("move"),
    ),
    entry(
        Place::Choices,
        &[("j", Action::Down), ("k", Action::Up)],
        "next choice, previous choice",
        Some("choice"),
    ),
    entry(
        Place::Choices,
        &[("space", Action::MarkChoice)],
        "pick it, where you can pick several",
        Some("pick"),
    ),
    entry(
        Place::Choices,
        &[("enter", Action::Enter)],
        "go on",
        Some("go on"),
    ),
    entry(
        Place::Reading,
        &[("j", Action::Down), ("k", Action::Up)],
        "down, up",
        Some("down, up"),
    ),
    entry(
        Place::Reading,
        &[("gg", Action::First), ("G", Action::Last)],
        "to the top, to the end",
        None,
    ),
    entry(
        Place::Boards,
        &[("j", Action::Down), ("k", Action::Up)],
        "next board, previous board",
        Some("board"),
    ),
    entry(
        Place::Boards,
        &[("gg", Action::First), ("G", Action::Last)],
        "first board, last board",
        None,
    ),
    entry(
        Place::Boards,
        &[("enter", Action::Enter)],
        "open the board",
        Some("open"),
    ),
    entry(
        Place::Text,
        &[("enter", Action::Enter)],
        "go on",
        Some("go on"),
    ),
    entry(
        Place::Text,
        &[("esc", Action::Back)],
        "go back",
        Some("back"),
    ),
    entry(Place::Question, &[("y", Action::Yes)], "yes", Some("yes")),
    entry(Place::Question, &[("n", Action::Back)], "no", Some("no")),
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
        &[("S", Action::ShowBoards)],
        "pick another board",
        None,
    ),
    entry(
        Place::Everywhere,
        &[(",", Action::ShowAccount)],
        "my account, and who works on this board",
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
    FirstOfTwo,
    Nothing,
}

pub fn find(typed: &str, place: Place) -> Found {
    let keys = |group| {
        KEYS.iter()
            .filter(move |entry| entry.place == group)
            .flat_map(|entry| entry.keys)
            .filter(move |(_, action)| works_in(place, *action))
    };
    let found = keys(place)
        .chain(keys(Place::Everywhere))
        .find(|(key, _)| *key == typed);
    if let Some((_, action)) = found {
        return Found::Action(*action);
    }
    let begins = keys(place)
        .chain(keys(Place::Everywhere))
        .any(|(key, _)| is_two_key_sequence(key) && key.starts_with(typed));
    if begins {
        Found::FirstOfTwo
    } else {
        Found::Nothing
    }
}

fn works_in(place: Place, action: Action) -> bool {
    match place {
        Place::Question => matches!(action, Action::Yes | Action::Back | Action::Quit),
        Place::Menu | Place::Choices => !matches!(
            action,
            Action::Go(_)
                | Action::NextTab
                | Action::PreviousTab
                | Action::ShowBoards
                | Action::ShowAccount
        ),
        Place::Card
        | Place::Everywhere
        | Place::Board
        | Place::Reading
        | Place::Boards
        | Place::Text => true,
    }
}

fn is_two_key_sequence(key: &str) -> bool {
    key.chars().count() == 2
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "crossterm names the other keys the same on every system"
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
        KeyCode::Backspace => "backspace".into(),
        KeyCode::Delete => "delete".into(),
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
        for place in Place::ALL {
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
        assert_eq!(find("z", Place::Reading), Found::Nothing);
    }

    #[test]
    fn waits_for_the_second_key() {
        assert_eq!(find("g", Place::Board), Found::FirstOfTwo);
        assert_eq!(find("g", Place::Reading), Found::FirstOfTwo);
        assert_eq!(find("gx", Place::Board), Found::Nothing);
        assert_eq!(find("e", Place::Board), Found::Nothing);
        assert_eq!(find("x", Place::Board), Found::Nothing);
    }

    #[test]
    fn a_repeated_first_key_always_does_something() {
        for place in [Place::Board, Place::Reading, Place::Boards] {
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
            (KeyCode::Backspace, "backspace"),
            (KeyCode::Delete, "delete"),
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
            .filter(|tab| tab.coming_in_release().is_some())
            .map(Tab::name)
            .collect();

        assert_eq!(missing, ["Home", "Backlog", "Epics", "Issues", "Dev"]);
    }
}
