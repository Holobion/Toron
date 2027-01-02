use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, MutexGuard, PoisonError},
};

use async_trait::async_trait;
use uuid::Uuid;

use super::{
    AccountRepository, ContributionRepository, DailyPlanRepository, DatabaseProbe, NewAccount,
    NewRefreshToken, RefreshTokenRepository, ReminderRepository, RepositoryError, StoredAccount,
    StoredRefreshToken, TaskRepository, UserRepository, WriteOutcome,
};
use crate::{
    auth::RefreshTokenDigest,
    domain::{
        Contribution, ContributionId, DailyPlan, DailyPlanChanges, DailyPlanId, EmailAddress,
        Reminder, ReminderId, Task, TaskId, Timestamp, UserId,
    },
};

/// In-memory implementation of every repository, with the same guards as the PostgreSQL one.
/// Used by tests that do not need a database.
#[derive(Debug, Default)]
pub struct MemoryStore {
    users: Mutex<HashSet<UserId>>,
    accounts: Mutex<HashMap<EmailAddress, StoredAccount>>,
    tasks: Mutex<HashMap<TaskId, Task>>,
    contributions: Mutex<HashMap<ContributionId, Contribution>>,
    daily_plans: Mutex<HashMap<DailyPlanId, DailyPlan>>,
    reminders: Mutex<HashMap<ReminderId, Reminder>>,
    refresh_tokens: Mutex<HashMap<RefreshTokenDigest, StoredRefreshToken>>,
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
    /// Returns how many shown reminders are stored, for any owner.
    pub fn reminder_count(&self) -> usize {
        lock(&self.reminders).len()
    }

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
impl DailyPlanRepository for MemoryStore {
    async fn merge(&self, plan: DailyPlan) -> Result<Option<DailyPlan>, RepositoryError> {
        let mut plans = lock(&self.daily_plans);
        let merged = match plans.get(&plan.id) {
            Some(stored) if stored.owner_id != plan.owner_id => return Ok(None),
            Some(stored) => plan.merged_with(stored),
            None => plan,
        };
        plans.insert(merged.id, merged.clone());
        Ok(Some(merged))
    }

    async fn change(
        &self,
        owner: UserId,
        id: DailyPlanId,
        changes: &DailyPlanChanges,
        updated_at: Timestamp,
    ) -> Result<Option<DailyPlan>, RepositoryError> {
        let mut plans = lock(&self.daily_plans);
        let stored = plans.get(&id).filter(|plan| plan.owner_id == owner);
        let Some(stored) = stored.cloned() else {
            return Ok(None);
        };
        let changed = stored.with_changes(changes, updated_at);
        plans.insert(id, changed.clone());
        Ok(Some(changed))
    }
}

#[async_trait]
impl ReminderRepository for MemoryStore {
    async fn record(&self, reminder: &Reminder) -> Result<WriteOutcome, RepositoryError> {
        let mut reminders = lock(&self.reminders);
        let stored = reminders
            .entry(reminder.id)
            .or_insert_with(|| reminder.clone());
        let is_owned = stored.owner_id == reminder.owner_id;
        if is_owned {
            stored.shown_at = stored.shown_at.min(reminder.shown_at);
        }
        Ok(outcome(is_owned))
    }

    async fn forget_before(&self, owner: UserId, limit: Timestamp) -> Result<(), RepositoryError> {
        lock(&self.reminders)
            .retain(|_, reminder| reminder.owner_id != owner || reminder.shown_at >= limit);
        Ok(())
    }
}

#[async_trait]
impl DatabaseProbe for MemoryStore {
    async fn ping(&self) -> Result<(), RepositoryError> {
        Ok(())
    }
}

#[async_trait]
impl RefreshTokenRepository for MemoryStore {
    async fn insert(&self, token: &NewRefreshToken) -> Result<(), RepositoryError> {
        lock(&self.refresh_tokens).insert(
            token.digest,
            StoredRefreshToken {
                id: token.id,
                family_id: token.family_id,
                user_id: token.user_id,
                expires_at: token.expires_at,
                rotated_at: None,
                revoked_at: None,
            },
        );
        Ok(())
    }

    async fn find(
        &self,
        digest: &RefreshTokenDigest,
    ) -> Result<Option<StoredRefreshToken>, RepositoryError> {
        Ok(lock(&self.refresh_tokens).get(digest).cloned())
    }

    async fn mark_rotated(&self, id: Uuid, at: Timestamp) -> Result<bool, RepositoryError> {
        let mut tokens = lock(&self.refresh_tokens);
        let token = tokens.values_mut().find(|token| {
            token.id == id && token.rotated_at.is_none() && token.revoked_at.is_none()
        });
        Ok(token.map(|token| token.rotated_at = Some(at)).is_some())
    }

    async fn purge_expired(&self, now: Timestamp) -> Result<(), RepositoryError> {
        lock(&self.refresh_tokens).retain(|_, token| token.expires_at >= now);
        Ok(())
    }

    async fn revoke_family(&self, family_id: Uuid, at: Timestamp) -> Result<(), RepositoryError> {
        lock(&self.refresh_tokens)
            .values_mut()
            .filter(|token| token.family_id == family_id && token.revoked_at.is_none())
            .for_each(|token| token.revoked_at = Some(at));
        Ok(())
    }
}
