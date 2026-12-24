//! Colors and icons. Screens ask for a role, so every color is chosen here.

use ratatui::buffer::Cell;
use ratatui::style::{Color, Modifier, Style};
use rules::{Group, Kind, Level};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Text,
    Quiet,
    Focus,
    InProgress,
    Review,
    Done,
    Blocked,
}

impl Role {
    pub const ALL: [Self; 7] = [
        Self::Text,
        Self::Quiet,
        Self::Focus,
        Self::InProgress,
        Self::Review,
        Self::Done,
        Self::Blocked,
    ];

    /// One of the 16 colors that the terminal's theme decides about.
    pub fn color(self) -> Color {
        match self {
            Self::Text => Color::Reset,
            Self::Quiet => Color::DarkGray,
            Self::Focus => Color::Magenta,
            Self::InProgress => Color::Blue,
            Self::Review => Color::Yellow,
            Self::Done => Color::Green,
            Self::Blocked => Color::Red,
        }
    }

    pub fn style(self) -> Style {
        Style::new().fg(self.color())
    }

    pub fn bold(self) -> Style {
        self.style().add_modifier(Modifier::BOLD)
    }

    /// A label with this color behind it.
    pub fn label(self) -> Style {
        Style::new()
            .fg(Color::Black)
            .bg(self.color())
            .add_modifier(Modifier::BOLD)
    }

    pub fn of_group(group: Group) -> Self {
        match group {
            Group::ToDo => Self::Text,
            Group::InProgress => Self::InProgress,
            Group::Done => Self::Done,
        }
    }
}

/// Behind what the cursor is on.
pub const UNDER_CURSOR: Color = Color::Black;

/// Shows that the cursor is on this. The terminal's own text color can be
/// black as well, so text without a color gets one.
pub fn highlight(cell: &mut Cell) {
    if cell.bg == Color::Reset {
        cell.bg = UNDER_CURSOR;
        if cell.fg == Color::Reset {
            cell.fg = Color::White;
        }
    }
}

/// Icons from Nerd Fonts. Each stands beside a word or a number.
pub mod icon {
    pub const APP: &str = "\u{f070e}";
    pub const BLOCKED: &str = "\u{f073a}";
    pub const COMMENTS: &str = "\u{f0182}";
    pub const DONE: &str = "\u{f05e0}";
    pub const DUE: &str = "\u{f00ed}";
    pub const SUBTASKS: &str = "\u{f0132}";
    pub const HIGHEST: &str = "\u{f013f}";
    pub const HIGH: &str = "\u{f0143}";
    pub const LOW: &str = "\u{f0140}";
    pub const LOWEST: &str = "\u{f013c}";
    pub const OTHER_PRIORITY: &str = "\u{f01fc}";
    pub(super) const SUBTASK: &str = "\u{f060d}";
    pub(super) const EPIC: &str = "\u{f140b}";
    pub(super) const STORY: &str = "\u{f00c0}";
    pub(super) const BUG: &str = "\u{f00e4}";
    pub(super) const OTHER_KIND: &str = "\u{f0134}";
}

/// A site can make its own types, which all get the same icon.
pub fn kind_icon(kind: &Kind) -> (&'static str, Role) {
    match kind.level {
        Level::Subtask => (icon::SUBTASK, Role::Focus),
        Level::Epic => (icon::EPIC, Role::Focus),
        Level::Item => match kind.name.as_str().to_lowercase().as_str() {
            "story" => (icon::STORY, Role::InProgress),
            "bug" => (icon::BUG, Role::Blocked),
            _ => (icon::OTHER_KIND, Role::Review),
        },
    }
}

/// Jira's own names for priorities. Medium is the usual one, so it gets no
/// mark. A site can also have names of its own.
pub fn priority_icon(name: &str) -> Option<(&'static str, Role)> {
    match name.to_lowercase().as_str() {
        "medium" | "" => None,
        "highest" => Some((icon::HIGHEST, Role::Blocked)),
        "high" => Some((icon::HIGH, Role::Blocked)),
        "low" => Some((icon::LOW, Role::InProgress)),
        "lowest" => Some((icon::LOWEST, Role::InProgress)),
        _ => Some((icon::OTHER_PRIORITY, Role::Review)),
    }
}

#[cfg(test)]
mod tests {
    use rules::{KindId, Text};

    use super::*;

    #[test]
    fn uses_only_the_colors_of_the_terminal() {
        for role in Role::ALL {
            let own = matches!(role.color(), Color::Rgb(..) | Color::Indexed(_));
            assert!(!own, "{role:?}");
        }
    }

    #[test]
    fn a_type_of_the_site_itself_gets_an_icon_too() {
        let icon_of = |name: &str, level| {
            let kind = Kind {
                id: KindId::new("1"),
                name: Text::clean(name),
                level,
            };
            kind_icon(&kind).0
        };

        assert_eq!(icon_of("Story", Level::Item), icon::STORY);
        assert_eq!(icon_of("BUG", Level::Item), icon::BUG);
        assert_eq!(icon_of("Spike", Level::Item), icon::OTHER_KIND);
        assert_eq!(icon_of("Story", Level::Subtask), icon::SUBTASK);
        assert_eq!(icon_of("Story", Level::Epic), icon::EPIC);
    }

    #[test]
    fn only_an_unusual_priority_gets_a_mark() {
        let marks = ["Highest", "high", "Low", "Lowest", "Urgent"]
            .map(|name| priority_icon(name).map(|(icon, _)| icon));

        assert_eq!(
            marks,
            [
                icon::HIGHEST,
                icon::HIGH,
                icon::LOW,
                icon::LOWEST,
                icon::OTHER_PRIORITY
            ]
            .map(Some)
        );
        assert_eq!(priority_icon("Medium"), None);
        assert_eq!(priority_icon(""), None);
    }
}
