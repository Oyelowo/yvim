//! Per-row damage tracking.

use std::ops::Range;

/// Per-row damage tracking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowDamage {
    None,
    Partial(Range<usize>),
    Full,
}

/// Damage tracker for the entire grid.
pub struct DamageTracker {
    rows: Vec<RowDamage>,
}

impl DamageTracker {
    pub fn new(height: usize) -> Self {
        Self {
            rows: vec![RowDamage::Full; height],
        }
    }

    pub fn mark_cell(&mut self, row: usize, col: usize) {
        if let Some(d) = self.rows.get_mut(row) {
            match d {
                RowDamage::None => *d = RowDamage::Partial(col..col + 1),
                RowDamage::Partial(r) => {
                    r.start = r.start.min(col);
                    r.end = r.end.max(col + 1);
                }
                RowDamage::Full => {}
            }
        }
    }

    pub fn mark_row(&mut self, row: usize) {
        if let Some(d) = self.rows.get_mut(row) {
            *d = RowDamage::Full;
        }
    }

    pub fn mark_range(&mut self, row: usize, cols: Range<usize>) {
        if let Some(d) = self.rows.get_mut(row) {
            if cols.is_empty() {
                return;
            }
            match d {
                RowDamage::None => *d = RowDamage::Partial(cols),
                RowDamage::Partial(r) => {
                    r.start = r.start.min(cols.start);
                    r.end = r.end.max(cols.end);
                }
                RowDamage::Full => {}
            }
        }
    }

    pub fn mark_all(&mut self) {
        for d in &mut self.rows {
            *d = RowDamage::Full;
        }
    }

    pub fn clear(&mut self) {
        for d in &mut self.rows {
            *d = RowDamage::None;
        }
    }

    pub fn damage(&self, row: usize) -> Option<&RowDamage> {
        self.rows.get(row)
    }

    pub fn iter_damaged(&self) -> impl Iterator<Item = (usize, &RowDamage)> {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, d)| !matches!(d, RowDamage::None))
    }

    pub fn resize(&mut self, height: usize) {
        self.rows.resize(height, RowDamage::Full);
        self.mark_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_initializes_all_rows_as_full() {
        let dt = DamageTracker::new(5);
        for row in 0..5 {
            assert!(matches!(dt.damage(row), Some(RowDamage::Full)));
        }
    }

    #[test]
    fn mark_cell_creates_partial_damage() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_cell(2, 3);
        assert!(matches!(dt.damage(2), Some(RowDamage::Partial(r)) if r.start == 3 && r.end == 4));
    }

    #[test]
    fn mark_cell_expands_existing_partial_range() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_cell(2, 5);
        dt.mark_cell(2, 3);
        dt.mark_cell(2, 7);
        assert!(matches!(dt.damage(2), Some(RowDamage::Partial(r)) if r.start == 3 && r.end == 8));
    }

    #[test]
    fn mark_cell_does_not_shrink_full_range() {
        let mut dt = DamageTracker::new(5);
        dt.mark_cell(2, 3);
        assert!(matches!(dt.damage(2), Some(RowDamage::Full)));
    }

    #[test]
    fn mark_row_sets_full_damage() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_row(1);
        assert!(matches!(dt.damage(0), Some(RowDamage::None)));
        assert!(matches!(dt.damage(1), Some(RowDamage::Full)));
    }

    #[test]
    fn mark_range_creates_partial_damage() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_range(2, 2..6);
        assert!(matches!(dt.damage(2), Some(RowDamage::Partial(r)) if r.start == 2 && r.end == 6));
    }

    #[test]
    fn mark_range_expands_existing_partial() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_cell(2, 3);
        dt.mark_range(2, 1..9);
        assert!(matches!(dt.damage(2), Some(RowDamage::Partial(r)) if r.start == 1 && r.end == 9));
    }

    #[test]
    fn mark_all_sets_full_for_all_rows() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_all();
        for row in 0..5 {
            assert!(matches!(dt.damage(row), Some(RowDamage::Full)));
        }
    }

    #[test]
    fn clear_resets_all_rows() {
        let mut dt = DamageTracker::new(5);
        dt.mark_row(1);
        dt.mark_cell(2, 3);
        dt.clear();
        for row in 0..5 {
            assert!(matches!(dt.damage(row), Some(RowDamage::None)));
        }
    }

    #[test]
    fn damage_out_of_bounds_returns_none() {
        let dt = DamageTracker::new(5);
        assert_eq!(dt.damage(5), None);
    }

    #[test]
    fn iter_damaged_returns_only_damaged_rows() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_cell(1, 2);
        dt.mark_row(3);
        let damaged: Vec<_> = dt.iter_damaged().collect();
        assert_eq!(damaged.len(), 2);
        assert_eq!(damaged[0].0, 1);
        assert!(matches!(damaged[0].1, RowDamage::Partial(_)));
        assert_eq!(damaged[1].0, 3);
        assert!(matches!(damaged[1].1, RowDamage::Full));
    }

    #[test]
    fn resize_larger_marks_new_rows_full() {
        let mut dt = DamageTracker::new(3);
        dt.clear();
        dt.resize(5);
        for row in 0..5 {
            assert!(matches!(dt.damage(row), Some(RowDamage::Full)));
        }
    }

    #[test]
    fn resize_smaller_truncates_rows() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_row(4);
        dt.resize(3);
        assert_eq!(dt.damage(4), None);
        assert!(matches!(dt.damage(2), Some(RowDamage::Full)));
    }

    #[test]
    fn mark_cell_row_out_of_bounds_is_ignored() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_cell(5, 0);
        assert_eq!(dt.damage(5), None);
    }

    #[test]
    fn mark_cell_in_bounds_marks_damage_even_with_large_col() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_cell(0, 100);
        assert!(
            matches!(dt.damage(0), Some(RowDamage::Partial(r)) if r.start == 100 && r.end == 101)
        );
    }

    #[test]
    fn mark_row_out_of_bounds_is_ignored() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_row(5);
        for row in 0..5 {
            assert!(matches!(dt.damage(row), Some(RowDamage::None)));
        }
    }

    #[test]
    fn mark_range_out_of_bounds_is_ignored() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_range(5, 0..3);
        for row in 0..5 {
            assert!(matches!(dt.damage(row), Some(RowDamage::None)));
        }
    }

    #[test]
    fn mark_range_empty_is_noop() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_range(2, 3..3);
        assert!(matches!(dt.damage(2), Some(RowDamage::None)));
    }

    #[test]
    fn resize_to_zero_clears_tracker() {
        let mut dt = DamageTracker::new(5);
        dt.mark_all();
        dt.resize(0);
        assert_eq!(dt.damage(0), None);
        assert_eq!(dt.iter_damaged().count(), 0);
    }

    #[test]
    fn iter_damaged_empty_when_all_none() {
        let dt = DamageTracker::new(5);
        let mut cleared = dt;
        cleared.clear();
        assert_eq!(cleared.iter_damaged().count(), 0);
    }

    #[test]
    fn mark_cell_after_full_stays_full() {
        let mut dt = DamageTracker::new(5);
        dt.mark_row(2);
        dt.mark_cell(2, 0);
        assert!(matches!(dt.damage(2), Some(RowDamage::Full)));
    }

    #[test]
    fn mark_range_after_full_stays_full() {
        let mut dt = DamageTracker::new(5);
        dt.mark_row(2);
        dt.mark_range(2, 0..1);
        assert!(matches!(dt.damage(2), Some(RowDamage::Full)));
    }

    quickcheck::quickcheck! {
        fn mark_cell_expands_range_monotonically(height: u8, row: u8, cols: Vec<u8>) -> bool {
            let height = (height % 20).max(1) as usize;
            let row = (row as usize) % height;
            let mut dt = DamageTracker::new(height);
            dt.clear();
            let mut min = None;
            let mut max = None;
            for col in cols {
                let col = col as usize;
                dt.mark_cell(row, col);
                min = Some(min.map_or(col, |m: usize| m.min(col)));
                max = Some(max.map_or(col.saturating_add(1), |m: usize| m.max(col.saturating_add(1))));
            }
            match (min, max) {
                (Some(start), Some(end)) => {
                    matches!(dt.damage(row), Some(RowDamage::Partial(r)) if r.start == start && r.end == end)
                }
                _ => matches!(dt.damage(row), Some(RowDamage::None)),
            }
        }

        fn resize_height_marks_all(height: u8, new_height: u8) -> bool {
            let height = (height % 20) as usize;
            let new_height = (new_height % 20) as usize;
            let mut dt = DamageTracker::new(height);
            dt.clear();
            dt.resize(new_height);
            if new_height == 0 {
                dt.damage(0).is_none()
            } else {
                (0..new_height).all(|row| matches!(dt.damage(row), Some(RowDamage::Full)))
            }
        }
    }
}
