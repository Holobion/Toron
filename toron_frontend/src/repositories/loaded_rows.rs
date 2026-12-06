use crate::storage::StorageError;

/// The valid rows read from a local table, and the error describing the rows that were not
/// valid (they are left out instead of being trusted).
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedRows<T> {
    pub rows: Vec<T>,
    pub error: Option<StorageError>,
}

impl<T> LoadedRows<T> {
    /// Converts every raw row of `table` into a domain value, leaving out the invalid ones.
    pub fn validate<R>(table: &str, raw_rows: Vec<R>) -> Self
    where
        T: TryFrom<R>,
    {
        let total = raw_rows.len();
        let rows: Vec<T> = raw_rows
            .into_iter()
            .filter_map(|row| T::try_from(row).ok())
            .collect();
        let error = (rows.len() < total).then(|| StorageError::Corrupted {
            key: table.to_owned(),
        });
        Self { rows, error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_valid_rows_and_reports_the_others() {
        let loaded: LoadedRows<u8> = LoadedRows::validate("numbers", vec![1_i32, 300, 2]);
        assert_eq!(loaded.rows, vec![1, 2]);
        assert_eq!(
            loaded.error,
            Some(StorageError::Corrupted {
                key: "numbers".to_owned()
            })
        );
        let clean: LoadedRows<u8> = LoadedRows::validate("numbers", vec![3_i32]);
        assert_eq!(clean.error, None);
    }
}
