use super::{DatabaseError, SqlStatement};
use serde::de::DeserializeOwned;

/// Port to the local SQLite database kept in sync by PowerSync: the browser implementation
/// calls the PowerSync web SDK, tests use a plain SQLite database.
#[allow(
    async_fn_in_trait,
    reason = "single-threaded; implementations are not Send"
)]
pub trait LocalDatabase {
    /// Runs `statements` in one transaction: all of them are applied, or none.
    ///
    /// Returns a [`DatabaseError`] when the database is unavailable or refuses a statement.
    async fn execute_batch(&self, statements: &[SqlStatement]) -> Result<(), DatabaseError>;

    /// Runs `query` and returns its rows as a JSON array of objects, keyed by column name.
    ///
    /// Returns a [`DatabaseError`] when the database is unavailable or refuses the query.
    async fn query_json(&self, query: &SqlStatement) -> Result<String, DatabaseError>;

    #[cfg(test)]
    /// Runs `query` and parses each row into `R`.
    ///
    /// Returns [`DatabaseError::InvalidRows`] when a row does not have the shape of `R`.
    async fn query<R: DeserializeOwned>(
        &self,
        query: &SqlStatement,
    ) -> Result<Vec<R>, DatabaseError> {
        let json = self.query_json(query).await?;
        serde_json::from_str(&json).map_err(|_| DatabaseError::InvalidRows)
    }
}
