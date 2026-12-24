use std::{fmt, mem};

#[derive(Clone, Default, PartialEq, Eq)]
pub struct TextField {
    before: String,
    after: String,
}

impl TextField {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            before: text.into(),
            after: String::new(),
        }
    }

    pub fn from_parts(before: String, after: String) -> Self {
        Self { before, after }
    }

    pub fn text(&self) -> String {
        format!("{}{}", self.before, self.after)
    }

    pub fn parts(&self) -> (&str, &str) {
        (&self.before, &self.after)
    }

    pub fn insert(&mut self, text: &str) {
        let line = text.trim_end_matches(['\r', '\n']).replace("\r\n", " ");
        let clean = line.replace(['\r', '\n', '\t'], " ");
        self.before
            .extend(clean.chars().filter(|char| !char.is_control()));
    }

    pub fn press(&mut self, key: &str) -> bool {
        match key {
            "left" => {
                if let Some(char) = self.before.pop() {
                    self.after.insert(0, char);
                }
            }
            "right" => {
                if !self.after.is_empty() {
                    self.before.push(self.after.remove(0));
                }
            }
            "home" => self.after.insert_str(0, &mem::take(&mut self.before)),
            "end" => self.before.push_str(&mem::take(&mut self.after)),
            "backspace" => {
                self.before.pop();
            }
            "delete" => {
                if !self.after.is_empty() {
                    self.after.remove(0);
                }
            }
            _ => return false,
        }
        true
    }
}

/// It can hold a token, so it never shows its text.
impl fmt::Debug for TextField {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("TextField(hidden)")
    }
}

#[derive(Clone)]
pub struct PastedText(pub String);

/// People paste their token.
impl fmt::Debug for PastedText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PastedText(hidden)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(text: &str, keys: &[&str]) -> (String, String) {
        let mut field = TextField::new(text);
        for key in keys {
            assert!(field.press(key), "{key}");
        }
        let (before, after) = field.parts();
        (before.into(), after.into())
    }

    fn parts(before: &str, after: &str) -> (String, String) {
        (before.into(), after.into())
    }

    #[test]
    fn every_editing_key() {
        assert_eq!(after("名前b", &["left"]), parts("名前", "b"));
        assert_eq!(after("名前b", &["left", "left"]), parts("名", "前b"));
        assert_eq!(after("ab", &["left", "right"]), parts("ab", ""));
        assert_eq!(after("ab", &["home"]), parts("", "ab"));
        assert_eq!(after("ab", &["left", "home"]), parts("", "ab"));
        assert_eq!(after("abc", &["left", "left", "end"]), parts("abc", ""));
        assert_eq!(after("名前", &["backspace"]), parts("名", ""));
        assert_eq!(after("名前", &["home", "delete"]), parts("", "前"));
    }

    #[test]
    fn keys_at_the_ends_do_nothing() {
        assert_eq!(after("a", &["right", "delete"]), parts("a", ""));
        assert_eq!(after("a", &["home", "left", "backspace"]), parts("", "a"));
    }

    #[test]
    fn other_keys_are_not_for_editing() {
        assert!(!TextField::default().press("enter"));
    }

    #[test]
    fn types_where_the_cursor_is() {
        let mut field = TextField::new("ac");
        field.press("left");
        field.insert("b");

        assert_eq!(field.text(), "abc");
        assert_eq!(field.parts(), ("ab", "c"));
    }

    #[test]
    fn pasted_text_stays_on_one_line() {
        let mut field = TextField::default();
        field.insert("one\r\ntwo\nthree\tfour\u{1b}\n");

        assert_eq!(field.text(), "one two three four");
    }

    #[test]
    fn printing_it_shows_no_text() {
        assert_eq!(format!("{:?}", TextField::new("a")), "TextField(hidden)");
        let pasted = PastedText("a".into());
        assert_eq!(format!("{pasted:?}"), "PastedText(hidden)");
    }
}
