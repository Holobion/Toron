use super::{
    json_records::{read_records, write_records},
    stored_contribution::StoredContribution,
    ContributionRepository, ContributionRepositoryError,
};
use crate::{
    models::Contribution,
    storage::{KeyValueStorage, StorageError},
};

#[allow(
    dead_code,
    reason = "used by the import of the browser storage data (story 4.6)"
)]
const CONTRIBUTIONS_KEY: &str = "toron.contributions.v1";

/// A contribution repository that keeps every entry in a [`KeyValueStorage`] as JSON,
/// validating each record again when it is read.
#[derive(Clone, Debug)]
#[allow(
    dead_code,
    reason = "used by the import of the browser storage data (story 4.6)"
)]
pub struct StoredContributionRepository<S> {
    storage: S,
}

#[allow(
    dead_code,
    reason = "used by the import of the browser storage data (story 4.6)"
)]
impl<S: KeyValueStorage> StoredContributionRepository<S> {
    pub fn new(storage: S) -> Self {
        Self { storage }
    }

    fn save(&mut self, contributions: &[Contribution]) -> Result<(), ContributionRepositoryError> {
        let records: Vec<StoredContribution> =
            contributions.iter().map(StoredContribution::from).collect();
        write_records(&mut self.storage, CONTRIBUTIONS_KEY, &records)?;
        Ok(())
    }
}

impl<S: KeyValueStorage> ContributionRepository for StoredContributionRepository<S> {
    fn list(&self) -> Result<Vec<Contribution>, ContributionRepositoryError> {
        let records: Vec<StoredContribution> = read_records(&self.storage, CONTRIBUTIONS_KEY)?;
        records
            .into_iter()
            .map(|record| {
                Contribution::try_from(record).map_err(|_| {
                    ContributionRepositoryError::Storage(StorageError::Corrupted {
                        key: CONTRIBUTIONS_KEY.to_owned(),
                    })
                })
            })
            .collect()
    }

    fn insert(
        &mut self,
        contribution: Contribution,
    ) -> Result<Contribution, ContributionRepositoryError> {
        let mut contributions = self.list()?;
        contributions.push(contribution.clone());
        self.save(&contributions)?;
        Ok(contribution)
    }

    fn update(
        &mut self,
        contribution: Contribution,
    ) -> Result<Contribution, ContributionRepositoryError> {
        let mut contributions = self.list()?;
        let stored = contributions
            .iter_mut()
            .find(|stored| stored.id == contribution.id)
            .ok_or_else(|| ContributionRepositoryError::NotFound(contribution.id.clone()))?;
        *stored = contribution.clone();
        self.save(&contributions)?;
        Ok(contribution)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        models::{ContributionContent, ContributionId, SyncStatus, TaskId, Timestamp},
        storage::InMemoryStorage,
    };

    fn contribution(id: &str, text: &str) -> Contribution {
        Contribution {
            id: ContributionId::parse(id).expect("id"),
            task_id: TaskId::parse("task").expect("task id"),
            content: ContributionContent::parse(text).expect("content"),
            created_at: Timestamp::from_millis(3),
            updated_at: Timestamp::from_millis(3),
            deleted_at: None,
            sync_status: SyncStatus::Pending,
        }
    }

    #[test]
    fn entries_survive_a_new_repository_on_the_same_storage() {
        let mut first = StoredContributionRepository::new(InMemoryStorage::default());
        let entry = contribution("c-1", "avancé");
        first.insert(entry.clone()).expect("inserted");

        let second = StoredContributionRepository::new(first.storage.clone());

        assert_eq!(second.list().expect("listed"), vec![entry]);
    }

    #[test]
    fn reports_corrupted_entries() {
        let mut storage = InMemoryStorage::default();
        storage.set(CONTRIBUTIONS_KEY, "[1, 2]").expect("set");

        assert!(matches!(
            StoredContributionRepository::new(storage).list(),
            Err(ContributionRepositoryError::Storage(
                StorageError::Corrupted { .. }
            ))
        ));
    }
}
