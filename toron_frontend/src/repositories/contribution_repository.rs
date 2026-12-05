use crate::models::{Contribution, ContributionId};

/// Reason a contribution repository operation failed.
#[derive(Clone, Debug, PartialEq)]
pub enum ContributionRepositoryError {
    NotFound(ContributionId),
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
