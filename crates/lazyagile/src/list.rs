pub fn move_selection(selected: &mut usize, rows: isize, count: usize) {
    let last = count.saturating_sub(1);
    *selected = selected.saturating_add_signed(rows).min(last);
}

pub fn first_visible(selected: usize, room: usize) -> usize {
    (selected + 1).saturating_sub(room)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_selection_stays_inside_its_list() {
        for (from, rows, count, expected) in
            [(0, 1, 3, 1), (1, 9, 3, 2), (1, -9, 3, 0), (0, 1, 0, 0)]
        {
            let mut selected = from;
            move_selection(&mut selected, rows, count);
            assert_eq!(selected, expected, "{from} {rows} {count}");
        }
    }

    #[test]
    fn scrolls_only_as_far_as_the_selection_needs() {
        assert_eq!(
            [0, 2, 3, 9].map(|selected| first_visible(selected, 3)),
            [0, 0, 1, 7]
        );
    }
}
