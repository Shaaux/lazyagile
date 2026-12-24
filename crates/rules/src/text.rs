use std::fmt;

/// Text that someone else wrote. It can only be made by removing everything
/// that could control the terminal, so uncleaned text doesn't compile.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Text(String);

impl Text {
    /// Keeps the text on one line and removes control characters.
    pub fn clean(raw: &str) -> Self {
        let kept = raw.chars().filter_map(|char| match char {
            '\n' | '\t' | '\u{2028}' | '\u{2029}' => Some(' '),
            _ if char.is_control() || changes_direction(char) => None,
            _ => Some(char),
        });
        Self(kept.collect())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for Text {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(&self.0)
    }
}

/// These make the rest of a line read from the other side, so a text could
/// look like something else than it is.
fn changes_direction(char: char) -> bool {
    matches!(char, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_what_controls_the_terminal() {
        let red = Text::clean("\u{1b}[31mred\u{7}\u{9b}2J\u{7f}");

        assert_eq!(red.as_str(), "[31mred2J");
    }

    #[test]
    fn stays_on_one_line() {
        assert_eq!(
            Text::clean("a\r\nb\tc\u{2028}d\u{2029}e").as_str(),
            "a b c d e"
        );
    }

    #[test]
    fn cannot_be_turned_around() {
        assert_eq!(
            Text::clean("a\u{202a}b\u{202e}c\u{2066}d\u{2069}e").as_str(),
            "abcde"
        );
    }

    #[test]
    fn keeps_every_other_letter_and_emoji() {
        let family = "Zoë 日本 👨\u{200d}👩\u{200d}👧";

        assert_eq!(Text::clean(family).as_str(), family);
    }

    #[test]
    fn knows_when_nothing_is_left() {
        assert!(Text::clean("\u{1b}").is_empty());
        assert!(!Text::clean("a").is_empty());
    }

    #[test]
    fn is_shown_as_it_is() {
        assert_eq!(format!("{:>4}|", Text::clean("ab")), "  ab|");
    }
}
