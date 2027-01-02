use crate::{
    models::{Contribution, ContributionContent, SyncStatus, TaskId},
    repositories::{ContributionRepository, ContributionRepositoryError},
};

use super::{Clock, IdGenerator};

/// Activity log use cases. Identifiers and timestamps come from the injected generator and clock.
pub struct ContributionService<R, I, C> {
    repository: R,
    ids: I,
    clock: C,
}

impl<R, I, C> ContributionService<R, I, C>
where
    R: ContributionRepository,
    I: IdGenerator,
    C: Clock,
{
    pub fn new(repository: R, ids: I, clock: C) -> Self {
        Self {
            repository,
            ids,
            clock,
        }
    }

    /// Returns the entries of every task that are not deleted, in no particular order.
    pub fn list(&self) -> Result<Vec<Contribution>, ContributionRepositoryError> {
        let mut entries = self.repository.list()?;
        entries.retain(|entry| !entry.is_deleted());
        Ok(entries)
    }

    /// Returns the entries of the task `task_id` that are not deleted, oldest first.
    pub fn list_for_task(
        &self,
        task_id: &TaskId,
    ) -> Result<Vec<Contribution>, ContributionRepositoryError> {
        let mut entries: Vec<Contribution> = self
            .list()?
            .into_iter()
            .filter(|entry| &entry.task_id == task_id)
            .collect();
        entries.sort_by_key(|entry| entry.created_at);
        Ok(entries)
    }

    /// Adds an entry with `content` to the log of the task `task_id`.
    pub fn add(
        &mut self,
        task_id: &TaskId,
        content: ContributionContent,
    ) -> Result<Contribution, ContributionRepositoryError> {
        let now = self.clock.now();
        self.repository.insert(Contribution {
            id: self.ids.next_contribution_id(),
            task_id: task_id.clone(),
            content,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            sync_status: SyncStatus::Pending,
        })
    }

    /// Soft deletes every entry of the task `task_id`.
    pub fn delete_for_task(&mut self, task_id: &TaskId) -> Result<(), ContributionRepositoryError> {
        for mut entry in self.list_for_task(task_id)? {
            let now = self.clock.now();
            entry.deleted_at = Some(now);
            entry.updated_at = now;
            entry.sync_status = SyncStatus::Pending;
            self.repository.update(entry)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        repositories::MockContributionRepository,
        services::{SequentialIdGenerator, StepClock},
    };

    fn service() -> ContributionService<MockContributionRepository, SequentialIdGenerator, StepClock>
    {
        ContributionService::new(
            MockContributionRepository::new(),
            SequentialIdGenerator::default(),
            StepClock::starting_at(10),
        )
    }

    fn task(raw: &str) -> TaskId {
        TaskId::parse(raw).expect("valid id")
    }

    fn content(raw: &str) -> ContributionContent {
        ContributionContent::parse(raw).expect("valid content")
    }

    #[test]
    fn adds_entries_and_lists_them_oldest_first_for_their_task() {
        let mut service = service();
        service.add(&task("a"), content("premier")).expect("added");
        service
            .add(&task("b"), content("autre tâche"))
            .expect("added");
        service.add(&task("a"), content("second")).expect("added");

        let entries = service.list_for_task(&task("a")).expect("listed");

        let texts: Vec<&str> = entries.iter().map(|entry| entry.content.as_str()).collect();
        assert_eq!(texts, ["premier", "second"]);
        assert!(entries[0].created_at < entries[1].created_at);
        assert_eq!(entries[0].sync_status, SyncStatus::Pending);
    }

    #[test]
    fn deleting_a_task_log_hides_only_its_entries() {
        let mut service = service();
        service.add(&task("a"), content("premier")).expect("added");
        service.add(&task("b"), content("autre")).expect("added");

        service.delete_for_task(&task("a")).expect("deleted");

        assert!(service
            .list_for_task(&task("a"))
            .expect("listed")
            .is_empty());
        assert_eq!(service.list_for_task(&task("b")).expect("listed").len(), 1);
        assert_eq!(service.list().expect("listed").len(), 1);
    }
}
