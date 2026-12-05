use crate::models::Contribution;

use super::{ContributionRepository, ContributionRepositoryError};

/// An in-memory contribution repository used until browser storage and PowerSync exist.
#[derive(Clone, Debug, Default)]
pub struct MockContributionRepository {
    contributions: Vec<Contribution>,
}

impl MockContributionRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ContributionRepository for MockContributionRepository {
    fn list(&self) -> Result<Vec<Contribution>, ContributionRepositoryError> {
        Ok(self.contributions.clone())
    }

    fn insert(
        &mut self,
        contribution: Contribution,
    ) -> Result<Contribution, ContributionRepositoryError> {
        self.contributions.push(contribution.clone());
        Ok(contribution)
    }

    fn update(
        &mut self,
        contribution: Contribution,
    ) -> Result<Contribution, ContributionRepositoryError> {
        let stored = self
            .contributions
            .iter_mut()
            .find(|stored| stored.id == contribution.id)
            .ok_or_else(|| ContributionRepositoryError::NotFound(contribution.id.clone()))?;
        *stored = contribution.clone();
        Ok(contribution)
    }
}
