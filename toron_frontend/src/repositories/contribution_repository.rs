use crate::{
    models::{Contribution, ContributionId},
    storage::StorageError,
};

/// Reason a contribution repository operation failed.
#[derive(Clone, Debug, PartialEq)]
pub enum ContributionRepositoryError {
    NotFound(ContributionId),
    Storage(StorageError),
}

impl From<StorageError> for ContributionRepositoryError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

/// Persistence port for contributions. Implementations store them exactly as given, deleted ones included.
pub trait ContributionRepository {
    /// Returns every stored contribution, soft-deleted ones included.
    fn list(&self) -> Result<Vec<Contribution>, ContributionRepositoryError>;

    /// Stores a new contribution.
    fn insert(
        &mut self,
        contribution: Contribution,
    ) -> Result<Contribution, ContributionRepositoryError>;

    /// Replaces the stored contribution that has the same id.
    ///
    /// Returns [`ContributionRepositoryError::NotFound`] when no stored contribution has that id.
    fn update(
        &mut self,
        contribution: Contribution,
    ) -> Result<Contribution, ContributionRepositoryError>;
}
