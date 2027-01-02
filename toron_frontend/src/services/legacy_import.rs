use crate::{
    models::{Contribution, Task, UserId},
    repositories::{
        ContributionRepository, ContributionRepositoryError, StoredContributionRepository,
        StoredTaskRepository, TaskRepository, TaskRepositoryError,
    },
    storage::{KeyValueStorage, ScopedStorage, StorageError},
};

/// Marks, in one user's storage, that the offer to import earlier data was answered.
const OFFER_ANSWERED_KEY: &str = "toron.import.v1";
/// Marks, in the unscoped storage, that a user took the data saved before accounts existed.
const UNSCOPED_CLAIMED_KEY: &str = "toron.import.claimed.v1";

/// The tasks and activity entries that earlier versions saved in the browser's storage and that
/// can be imported into the synchronized database.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LegacyData {
    pub tasks: Vec<Task>,
    pub contributions: Vec<Contribution>,
}

impl LegacyData {
    fn is_empty(&self) -> bool {
        self.tasks.is_empty() && self.contributions.is_empty()
    }

    /// Adds `other`'s records, keeping this data's version of a record present in both.
    fn merge(&mut self, other: LegacyData) {
        for task in other.tasks {
            if !self.tasks.iter().any(|known| known.id == task.id) {
                self.tasks.push(task);
            }
        }
        for contribution in other.contributions {
            if !self
                .contributions
                .iter()
                .any(|known| known.id == contribution.id)
            {
                self.contributions.push(contribution);
            }
        }
    }

    /// Drops deleted records and the entries of tasks that are not kept.
    fn without_deleted(mut self) -> Self {
        self.tasks.retain(|task| !task.is_deleted());
        let tasks = &self.tasks;
        self.contributions.retain(|contribution| {
            contribution.deleted_at.is_none()
                && tasks.iter().any(|task| task.id == contribution.task_id)
        });
        self
    }
}

fn task_error(error: TaskRepositoryError) -> StorageError {
    match error {
        TaskRepositoryError::Storage(error) => error,
        TaskRepositoryError::NotFound(_) => StorageError::Unavailable,
    }
}

fn contribution_error(error: ContributionRepositoryError) -> StorageError {
    match error {
        ContributionRepositoryError::Storage(error) => error,
        ContributionRepositoryError::NotFound(_) => StorageError::Unavailable,
    }
}

fn read_all<S: KeyValueStorage + Clone>(storage: &S) -> Result<LegacyData, StorageError> {
    Ok(LegacyData {
        tasks: StoredTaskRepository::new(storage.clone())
            .list()
            .map_err(task_error)?,
        contributions: StoredContributionRepository::new(storage.clone())
            .list()
            .map_err(contribution_error)?,
    })
}

/// Looks for data saved by the browser storage of earlier versions that `user` can still import:
/// what they saved under their own account, and what was saved before accounts existed (unless
/// another user already took it). Deleted records are left out.
///
/// Returns `None` when there is nothing to offer or the offer was already answered, and a
/// [`StorageError`] when the stored data cannot be read.
pub fn find_legacy_data<S: KeyValueStorage + Clone>(
    storage: &S,
    user: &UserId,
) -> Result<Option<LegacyData>, StorageError> {
    let scoped = ScopedStorage::new(storage.clone(), user);
    if scoped.get(OFFER_ANSWERED_KEY)?.is_some() {
        return Ok(None);
    }
    let mut data = read_all(&scoped)?;
    if storage.get(UNSCOPED_CLAIMED_KEY)?.is_none() {
        data.merge(read_all(storage)?);
    }
    let data = data.without_deleted();
    Ok((!data.is_empty()).then_some(data))
}

/// Records that `user` answered the offer, so it is not made again. When `imported` is true the
/// data saved before accounts existed is also marked as taken, so no other user is offered it.
///
/// Returns a [`StorageError`] when the marks cannot be written.
pub fn answer_offer<S: KeyValueStorage + Clone>(
    storage: &S,
    user: &UserId,
    imported: bool,
) -> Result<(), StorageError> {
    let mut scoped = ScopedStorage::new(storage.clone(), user);
    scoped.set(OFFER_ANSWERED_KEY, "answered")?;
    if imported {
        let mut unscoped = storage.clone();
        unscoped.set(UNSCOPED_CLAIMED_KEY, "claimed")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        models::{
            ContributionContent, ContributionId, SyncStatus, TaskDescription, TaskId, TaskPriority,
            TaskSchedule, TaskStatus, TaskTitle, Timestamp,
        },
        storage::InMemoryStorage,
    };

    const ADA: &str = "11111111-1111-4111-8111-111111111111";
    const GRACE: &str = "22222222-2222-4222-8222-222222222222";

    fn user(id: &str) -> UserId {
        UserId::parse(id).expect("user id")
    }

    fn task(id: &str, deleted: bool) -> Task {
        Task {
            id: TaskId::parse(id).expect("id"),
            title: TaskTitle::parse("Titre").expect("title"),
            description: TaskDescription::default(),
            status: TaskStatus::Todo,
            schedule: TaskSchedule::default(),
            priority: TaskPriority::default(),
            abandoned_at: None,
            carried_from: None,
            triaged_at: None,
            to_deepen_since: None,
            created_at: Timestamp::from_millis(1),
            updated_at: Timestamp::from_millis(1),
            deleted_at: deleted.then(|| Timestamp::from_millis(2)),
            sync_status: SyncStatus::Pending,
        }
    }

    fn contribution(id: &str, task_id: &str) -> Contribution {
        Contribution {
            id: ContributionId::parse(id).expect("id"),
            task_id: TaskId::parse(task_id).expect("task id"),
            content: ContributionContent::parse("Entrée").expect("content"),
            created_at: Timestamp::from_millis(1),
            updated_at: Timestamp::from_millis(1),
            deleted_at: None,
            sync_status: SyncStatus::Pending,
        }
    }

    fn save<S: KeyValueStorage + Clone>(storage: &S, tasks: &[Task], entries: &[Contribution]) {
        let mut task_repository = StoredTaskRepository::new(storage.clone());
        for task in tasks {
            task_repository.insert(task.clone()).expect("task saved");
        }
        let mut entry_repository = StoredContributionRepository::new(storage.clone());
        for entry in entries {
            entry_repository.insert(entry.clone()).expect("entry saved");
        }
    }

    #[test]
    fn offers_nothing_on_an_empty_browser() {
        let storage = InMemoryStorage::default();
        assert_eq!(find_legacy_data(&storage, &user(ADA)), Ok(None));
    }

    #[test]
    fn offers_the_data_saved_before_accounts_existed() {
        let storage = InMemoryStorage::default();
        save(
            &storage,
            &[task("a", false), task("gone", true)],
            &[contribution("e1", "a"), contribution("e2", "gone")],
        );

        let offer = find_legacy_data(&storage, &user(ADA))
            .expect("read")
            .expect("an offer");

        assert_eq!(offer.tasks, vec![task("a", false)]);
        assert_eq!(offer.contributions, vec![contribution("e1", "a")]);
    }

    #[test]
    fn offers_the_data_saved_under_the_users_own_account_too() {
        let storage = InMemoryStorage::default();
        save(&storage, &[task("a", false)], &[]);
        save(
            &ScopedStorage::new(storage.clone(), &user(ADA)),
            &[task("b", false), task("a", false)],
            &[],
        );

        let offer = find_legacy_data(&storage, &user(ADA))
            .expect("read")
            .expect("an offer");

        assert_eq!(offer.tasks.len(), 2, "task `a` is not offered twice");
        let grace = find_legacy_data(&storage, &user(GRACE))
            .expect("read")
            .expect("an offer");
        assert_eq!(grace.tasks, vec![task("a", false)], "only the unscoped one");
    }

    #[test]
    fn does_not_offer_again_once_answered() {
        let storage = InMemoryStorage::default();
        save(&storage, &[task("a", false)], &[]);

        answer_offer(&storage, &user(ADA), false).expect("answered");

        assert_eq!(find_legacy_data(&storage, &user(ADA)), Ok(None));
        assert!(
            find_legacy_data(&storage, &user(GRACE))
                .expect("read")
                .is_some(),
            "declining does not take the data from other users"
        );
    }

    #[test]
    fn data_saved_before_accounts_is_taken_by_the_first_user_who_imports_it() {
        let storage = InMemoryStorage::default();
        save(&storage, &[task("a", false)], &[]);

        answer_offer(&storage, &user(ADA), true).expect("answered");

        assert_eq!(find_legacy_data(&storage, &user(GRACE)), Ok(None));
    }

    #[test]
    fn reports_unreadable_data() {
        let mut storage = InMemoryStorage::default();
        storage.set("toron.tasks.v1", "{broken").expect("set");

        assert!(matches!(
            find_legacy_data(&storage, &user(ADA)),
            Err(StorageError::Corrupted { .. })
        ));
    }
}
