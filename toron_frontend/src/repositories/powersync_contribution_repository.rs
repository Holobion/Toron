use super::{
    loaded_rows::LoadedRows,
    sql_contribution::{
        insert_contribution, update_contribution, ContributionRow, CONTRIBUTIONS_QUERY,
    },
    ContributionRepository, ContributionRepositoryError,
};
use crate::{
    models::{Contribution, UserId},
    sync::{DatabaseError, LocalDatabase, Snapshot, SqlStatement, WriteQueue, CONTRIBUTIONS_TABLE},
};

/// A contribution repository on the local PowerSync database, built like
/// [`super::PowerSyncTaskRepository`].
#[derive(Clone, Debug)]
pub struct PowerSyncContributionRepository {
    owner: UserId,
    snapshot: Snapshot<Contribution>,
    writes: WriteQueue,
}

impl PowerSyncContributionRepository {
    /// Builds the repository of `owner`'s contributions on `snapshot` and `writes`.
    pub fn new(owner: UserId, snapshot: Snapshot<Contribution>, writes: WriteQueue) -> Self {
        Self {
            owner,
            snapshot,
            writes,
        }
    }
}

/// Returns the query reading every contribution, for the watch query that refreshes the snapshot.
pub fn contributions_query() -> SqlStatement {
    SqlStatement::new(CONTRIBUTIONS_QUERY, Vec::new())
}

/// Parses the JSON rows of [`contributions_query`], leaving out (and reporting) invalid rows.
///
/// Returns [`DatabaseError::InvalidRows`] when the JSON is not an array of contribution rows.
pub fn contributions_from_json(json: &str) -> Result<LoadedRows<Contribution>, DatabaseError> {
    let rows: Vec<ContributionRow> =
        serde_json::from_str(json).map_err(|_| DatabaseError::InvalidRows)?;
    Ok(LoadedRows::validate(CONTRIBUTIONS_TABLE, rows))
}

/// Reads every contribution from `database`.
///
/// Returns a [`DatabaseError`] when the query fails.
pub async fn load_contributions(
    database: &impl LocalDatabase,
) -> Result<LoadedRows<Contribution>, DatabaseError> {
    contributions_from_json(&database.query_json(&contributions_query()).await?)
}

impl ContributionRepository for PowerSyncContributionRepository {
    fn list(&self) -> Result<Vec<Contribution>, ContributionRepositoryError> {
        Ok(self.snapshot.rows())
    }

    fn insert(
        &mut self,
        contribution: Contribution,
    ) -> Result<Contribution, ContributionRepositoryError> {
        self.writes
            .enqueue(vec![insert_contribution(&self.owner, &contribution)])?;
        self.snapshot.push(contribution.clone());
        Ok(contribution)
    }

    fn update(
        &mut self,
        contribution: Contribution,
    ) -> Result<Contribution, ContributionRepositoryError> {
        if !self
            .snapshot
            .contains(|stored| stored.id == contribution.id)
        {
            return Err(ContributionRepositoryError::NotFound(contribution.id));
        }
        self.writes
            .enqueue(vec![update_contribution(&contribution)])?;
        self.snapshot
            .replace_matching(contribution.clone(), |stored| stored.id == contribution.id);
        Ok(contribution)
    }
}
