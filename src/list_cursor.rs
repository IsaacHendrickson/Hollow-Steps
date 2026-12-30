//! The selected row and scroll position of a list too long for its panel, shared by the Charms
//! section (`charm_menu`) and the hub shop (`shop_menu`).
//!
//! The list's length is passed in each time, so a list that changes under the cursor (a charm
//! gained, a reload) never leaves it out of range.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListCursor {
    selected: usize,
    first: usize,
}

impl ListCursor {
    /// The selected row of a list of `count`; `None` for an empty list.
    pub fn selected(&self, count: usize) -> Option<usize> {
        count.checked_sub(1).map(|last| self.selected.min(last))
    }

    /// The first row shown when `visible` rows fit: the last scroll position, moved only as far
    /// as it takes to keep the selected row on screen.
    pub fn first(&self, count: usize, visible: usize) -> usize {
        let Some(selected) = self.selected(count) else {
            return 0;
        };
        let visible = visible.clamp(1, count);
        let first = self.first.min(count - visible);
        if selected < first {
            selected
        } else if selected >= first + visible {
            selected + 1 - visible
        } else {
            first
        }
    }

    /// Moves `steps` rows, wrapping at both ends, and scrolls to follow. Returns whether the
    /// selection changed.
    pub fn step(&mut self, count: usize, steps: i32, visible: usize) -> bool {
        let Some(selected) = self.selected(count) else {
            return false;
        };
        let moved = (selected as i64 + i64::from(steps)).rem_euclid(count as i64) as usize;
        self.first = self.first(count, visible);
        let changed = self.move_to(moved);
        self.first = self.first(count, visible);
        changed
    }

    /// Selects row `index` without scrolling. Returns whether the selection changed; a row the
    /// list does not have, or the one already selected, changes nothing.
    pub fn select(&mut self, index: usize, count: usize) -> bool {
        index < count && self.selected(count) != Some(index) && self.move_to(index)
    }

    fn move_to(&mut self, index: usize) -> bool {
        let changed = self.selected != index;
        self.selected = index;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_wraps_and_scrolls_to_keep_the_row_in_view() {
        let mut cursor = ListCursor::default();
        assert!(cursor.step(5, -1, 2));
        assert_eq!((cursor.selected(5), cursor.first(5, 2)), (Some(4), 3));
        assert!(cursor.step(5, 1, 2));
        assert_eq!((cursor.selected(5), cursor.first(5, 2)), (Some(0), 0));
    }

    #[test]
    fn an_empty_list_has_no_selection_and_nothing_moves() {
        let mut cursor = ListCursor::default();
        assert!(!cursor.step(0, 1, 3));
        assert!(!cursor.select(0, 0));
        assert_eq!((cursor.selected(0), cursor.first(0, 3)), (None, 0));
    }

    #[test]
    fn a_list_that_shrinks_keeps_the_cursor_inside_it() {
        let mut cursor = ListCursor::default();
        assert!(cursor.select(4, 5));
        assert_eq!(cursor.selected(2), Some(1));
        assert!(
            !cursor.select(1, 2),
            "row 1 is already the one shown selected"
        );
        assert!(!cursor.select(2, 2), "there is no row 2");
    }
}
