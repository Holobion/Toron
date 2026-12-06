use std::{cell::RefCell, rc::Rc};

/// The latest known rows of a local table, shared by a repository (which reads and changes it
/// right away) and the watch query that replaces it whenever the database changes.
#[derive(Debug)]
pub struct Snapshot<T>(Rc<RefCell<Vec<T>>>);

impl<T> Clone for Snapshot<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T> Default for Snapshot<T> {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Vec::new())))
    }
}

impl<T: Clone> Snapshot<T> {
    /// Returns a copy of the rows.
    pub fn rows(&self) -> Vec<T> {
        self.0.borrow().clone()
    }

    /// Replaces every row.
    pub fn replace(&self, rows: Vec<T>) {
        *self.0.borrow_mut() = rows;
    }

    /// Adds a row at the end.
    pub fn push(&self, row: T) {
        self.0.borrow_mut().push(row);
    }

    /// Replaces the first row matching `is_same` with `row`, and returns whether one matched.
    pub fn replace_matching(&self, row: T, is_same: impl Fn(&T) -> bool) -> bool {
        let mut rows = self.0.borrow_mut();
        match rows.iter_mut().find(|stored| is_same(stored)) {
            Some(stored) => {
                *stored = row;
                true
            }
            None => false,
        }
    }

    /// Returns whether a row matches `is_same`.
    pub fn contains(&self, is_same: impl Fn(&T) -> bool) -> bool {
        self.0.borrow().iter().any(is_same)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clones_share_the_same_rows() {
        let snapshot = Snapshot::default();
        let reader = snapshot.clone();
        snapshot.push(1);
        snapshot.push(2);
        assert!(reader.replace_matching(20, |row| *row == 2));
        assert!(!reader.replace_matching(30, |row| *row == 3));
        assert_eq!(snapshot.rows(), vec![1, 20]);
        assert!(snapshot.contains(|row| *row == 1));
        reader.replace(vec![5]);
        assert_eq!(snapshot.rows(), vec![5]);
    }
}
