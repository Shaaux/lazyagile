use jiff::civil::Date;
use ratatui::style::Style;
use ratatui::text::Span;

pub fn width(text: &str) -> usize {
    Span::raw(text).width()
}

pub fn cut(text: &str, cells: usize) -> String {
    if width(text) <= cells {
        return text.to_owned();
    }
    if cells == 0 {
        return String::new();
    }
    let mut start = fitting_start(text, cells - 1);
    start.truncate(start.trim_end().len());
    start.push('…');
    start
}

pub fn wrap(text: &str, cells: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() {
            if width(&line) + 1 + width(word) <= cells {
                line.push(' ');
                line.push_str(word);
                continue;
            }
            lines.push(std::mem::take(&mut line));
        }
        let mut pieces = break_by_width(word, cells);
        line = pieces.pop().unwrap_or_default();
        lines.append(&mut pieces);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

pub fn break_by_width(text: &str, cells: usize) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut piece = String::new();
    for letter in Span::raw(text).styled_graphemes(Style::new()) {
        if !piece.is_empty() && width(&piece) + width(letter.symbol) > cells {
            pieces.push(std::mem::take(&mut piece));
        }
        piece.push_str(letter.symbol);
    }
    pieces.push(piece);
    pieces
}

fn fitting_start(text: &str, cells: usize) -> String {
    let mut used = 0;
    let text = Span::raw(text);
    text.styled_graphemes(Style::new())
        .map(|letter| letter.symbol)
        .take_while(|letter| {
            used += width(letter);
            used <= cells
        })
        .collect()
}

pub fn trimmed_number(value: f64) -> String {
    // Adding zero turns -0 into 0.
    ((value * 100.0).round() / 100.0 + 0.0).to_string()
}

pub fn day_name(date: Date, today: Date) -> String {
    if date == today {
        "today".into()
    } else if Some(date) == today.tomorrow().ok() {
        "tomorrow".into()
    } else if date.year() == today.year() {
        date.strftime("%-d %b").to_string()
    } else {
        date.strftime("%-d %b %Y").to_string()
    }
}

pub fn days_between(from: Date, to: Date) -> i32 {
    from.until(to).map_or(0, |span| span.get_days())
}

/// Keeps the digits, because without the last ones it would be another item.
pub fn shorten_item_number(number: &str, cells: usize) -> String {
    let (project, digits) = number.split_at(number.rfind('-').unwrap_or(0));
    format!(
        "{}{digits}",
        cut(project, cells.saturating_sub(width(digits)))
    )
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn a_long_number_keeps_its_digits() {
        assert_eq!(shorten_item_number("LA-142", 6), "LA-142");
        assert_eq!(shorten_item_number("PLATFORM-142", 12), "PLATFORM-142");
        assert_eq!(shorten_item_number("PLATFORM-142", 11), "PLATFO…-142");
        assert_eq!(shorten_item_number("142", 3), "142");
    }

    #[test]
    fn cuts_text_that_is_too_long() {
        assert_eq!(cut("Add teammates", 13), "Add teammates");
        assert_eq!(cut("Add teammates", 12), "Add teammat…");
        assert_eq!(cut("Add teammates", 5), "Add…");
        assert_eq!(cut("Add", 1), "…");
        assert_eq!(cut("Add", 0), "");
    }

    #[test]
    fn a_letter_of_two_cells_is_never_halved() {
        assert_eq!(width("名前"), 4);
        assert_eq!(cut("名前名前", 4), "名…");
        assert_eq!(wrap("名前名前", 5), ["名前", "名前"]);
        assert_eq!(wrap("名前", 1), ["名", "前"]);
    }

    #[test]
    fn breaks_lines_between_words() {
        assert_eq!(
            wrap("Accept an  invite from a link", 13),
            ["Accept an", "invite from a", "link"]
        );
        assert_eq!(wrap("a verylongword b", 6), ["a", "verylo", "ngword", "b"]);
        assert_eq!(wrap(" ", 6), Vec::<String>::new());
    }

    #[test]
    fn numbers_have_no_needless_zeros() {
        assert_eq!(
            [3.0, 0.5, 2.25, 1.0 / 3.0, -0.0].map(trimmed_number),
            ["3", "0.5", "2.25", "0.33", "0"]
        );
    }

    #[test]
    fn names_a_day_the_short_way() {
        let today = date(2026, 12, 30);
        let name = |date| day_name(date, today);

        assert_eq!(name(today), "today");
        assert_eq!(name(date(2026, 12, 31)), "tomorrow");
        assert_eq!(name(date(2026, 12, 3)), "3 Dec");
        assert_eq!(name(date(2027, 1, 4)), "4 Jan 2027");
        assert_eq!(days_between(today, date(2027, 1, 4)), 5);
        assert_eq!(days_between(today, date(2026, 11, 30)), -30);
    }
}
