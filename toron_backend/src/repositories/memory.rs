use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, MutexGuard, PoisonError},
};

use async_trait::async_trait;

use super::{
    AccountRepository, ContributionRepository, DatabaseProbe, NewAccount, RepositoryError,
    StoredAccount, TaskRepository, UserRepository, WriteOutcome,
};
use crate::domain::{Contribution, ContributionId, EmailAddress, Task, TaskId, Timestamp, UserId};

/// In-memory implementation of every repository, with the same guards as the PostgreSQL one.
/// Used by tests that do not need a database.
#[derive(Debug, Default)]
pub struct MemoryStore {
    users: Mutex<HashSet<UserId>>,
    accounts: Mutex<HashMap<EmailAddress, StoredAccount>>,
    tasks: Mutex<HashMap<TaskId, Task>>,
    contributions: Mutex<HashMap<ContributionId, Contribution>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn outcome(applied: bool) -> WriteOutcome {
    if applied {
        WriteOutcome::Applied
    } else {
        WriteOutcome::Skipped
    }
}

impl MemoryStore {
    /// Returns whether the user `id` exists.
    pub fn has_user(&self, id: UserId) -> bool {
        lock(&self.users).contains(&id)
    }
}

#[async_trait]
impl UserRepository for MemoryStore {
    async fn ensure_exists(&self, id: UserId, _now: Timestamp) -> Result<(), RepositoryError> {
        lock(&self.users).insert(id);
        Ok(())
    }
}

#[async_trait]
impl AccountRepository for MemoryStore {
    async fn create(&self, account: &NewAccount) -> Result<WriteOutcome, RepositoryError> {
        let mut accounts = lock(&self.accounts);
        if accounts.contains_key(&account.email) {
            return Ok(WriteOutcome::Skipped);
        }
        lock(&self.users).insert(account.user_id);
        accounts.insert(
            account.email.clone(),
            StoredAccount {
                user_id: account.user_id,
                password: account.password.clone(),
            },
        );
        Ok(WriteOutcome::Applied)
    }

    async fn find_by_email(
        &self,
        email: &EmailAddress,
    ) -> Result<Option<StoredAccount>, RepositoryError> {
        Ok(lock(&self.accounts).get(email).cloned())
    }
}

#[async_trait]
impl TaskRepository for MemoryStore {
    async fn find(&self, id: TaskId) -> Result<Option<Task>, RepositoryError> {
        Ok(lock(&self.tasks).get(&id).cloned())
    }

    async fn upsert(&self, task: &Task) -> Result<WriteOutcome, RepositoryError> {
        let mut tasks = lock(&self.tasks);
        let replaceable = tasks
            .get(&task.id)
            .is_none_or(|stored| !stored.is_deleted() && stored.owner_id == task.owner_id);
        if replaceable {
            tasks.insert(task.id, task.clone());
        }
        Ok(outcome(replaceable))
    }

    async fn update(&self, task: &Task) -> Result<WriteOutcome, RepositoryError> {
        let mut tasks = lock(&self.tasks);
        let stored = tasks
            .get_mut(&task.id)
            .filter(|stored| !stored.is_deleted() && stored.owner_id == task.owner_id);
        Ok(outcome(
            stored.map(|stored| *stored = task.clone()).is_some(),
        ))
    }

    async fn soft_delete(
        &self,
        id: TaskId,
        owner: UserId,
        at: Timestamp,
    ) -> Result<WriteOutcome, RepositoryError> {
        let mut tasks = lock(&self.tasks);
        let Some(task) = tasks
            .get_mut(&id)
            .filter(|task| !task.is_deleted() && task.owner_id == owner)
        else {
            return Ok(WriteOutcome::Skipped);
        };
        task.deleted_at = Some(at);
        task.updated_at = task.updated_at.max(at);
        for contribution in lock(&self.contributions)
            .values_mut()
            .filter(|contribution| contribution.task_id == id && !contribution.is_deleted())
        {
            contribution.deleted_at = Some(at);
            contribution.updated_at = contribution.updated_at.max(at);
        }
        Ok(WriteOutcome::Applied)
    }
}

#[async_trait]
impl ContributionRepository for MemoryStore {
    async fn find(&self, id: ContributionId) -> Result<Option<Contribution>, RepositoryError> {
        Ok(lock(&self.contributions).get(&id).cloned())
    }

    async fn upsert(&self, contribution: &Contribution) -> Result<WriteOutcome, RepositoryError> {
        let mut contributions = lock(&self.contributions);
        let replaceable = contributions.get(&contribution.id).is_none_or(|stored| {
            !stored.is_deleted()
                && stored.owner_id == contribution.owner_id
                && stored.task_id == contribution.task_id
        });
        if replaceable {
            contributions.insert(contribution.id, contribution.clone());
        }
        Ok(outcome(replaceable))
    }

    async fn update(&self, contribution: &Contribution) -> Result<WriteOutcome, RepositoryError> {
        let mut contributions = lock(&self.contributions);
        let stored = contributions
            .get_mut(&contribution.id)
            .filter(|stored| !stored.is_deleted() && stored.owner_id == contribution.owner_id);
        Ok(outcome(
            stored
                .map(|stored| *stored = contribution.clone())
                .is_some(),
        ))
    }

    async fn soft_delete(
        &self,
        id: ContributionId,
        owner: UserId,
        at: Timestamp,
    ) -> Result<WriteOutcome, RepositoryError> {
        let mut contributions = lock(&self.contributions);
        let Some(contribution) = contributions
            .get_mut(&id)
            .filter(|contribution| !contribution.is_deleted() && contribution.owner_id == owner)
        else {
            return Ok(WriteOutcome::Skipped);
        };
        contribution.deleted_at = Some(at);
        contribution.updated_at = contribution.updated_at.max(at);
        Ok(WriteOutcome::Applied)
    }
}

#[async_trait]
impl DatabaseProbe for MemoryStore {
    async fn ping(&self) -> Result<(), RepositoryError> {
        Ok(())
    }
}
