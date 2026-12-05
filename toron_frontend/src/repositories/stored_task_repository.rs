use super::{
    json_records::{read_records, write_records},
    stored_task::StoredTask,
    TaskRepository, TaskRepositoryError,
};
use crate::{
    models::Task,
    storage::{KeyValueStorage, StorageError},
};

const TASKS_KEY: &str = "toron.tasks.v1";

/// A task repository that keeps every task in a [`KeyValueStorage`] as JSON,
/// validating each record again when it is read.
#[derive(Clone, Debug)]
pub struct StoredTaskRepository<S> {
    storage: S,
}

impl<S: KeyValueStorage> StoredTaskRepository<S> {
    pub fn new(storage: S) -> Self {
        Self { storage }
    }

    /// Stores `tasks` when nothing has ever been stored, so a first launch has sample data
    /// without bringing deleted samples back later.
    ///
    /// Returns a storage error when the storage cannot be read or written.
    pub fn seed_if_empty(&mut self, tasks: &[Task]) -> Result<(), TaskRepositoryError> {
        if self.storage.get(TASKS_KEY)?.is_none() {
            self.save(tasks)?;
        }
        Ok(())
    }

    fn save(&mut self, tasks: &[Task]) -> Result<(), TaskRepositoryError> {
        let records: Vec<StoredTask> = tasks.iter().map(StoredTask::from).collect();
        write_records(&mut self.storage, TASKS_KEY, &records)?;
        Ok(())
    }
}

impl<S: KeyValueStorage> TaskRepository for StoredTaskRepository<S> {
    fn list(&self) -> Result<Vec<Task>, TaskRepositoryError> {
        let records: Vec<StoredTask> = read_records(&self.storage, TASKS_KEY)?;
        records
            .into_iter()
            .map(|record| {
                Task::try_from(record).map_err(|_| {
                    TaskRepositoryError::Storage(StorageError::Corrupted {
                        key: TASKS_KEY.to_owned(),
                    })
                })
            })
            .collect()
    }

    fn insert(&mut self, task: Task) -> Result<Task, TaskRepositoryError> {
        let mut tasks = self.list()?;
        tasks.push(task.clone());
        self.save(&tasks)?;
        Ok(task)
    }

    fn update(&mut self, task: Task) -> Result<Task, TaskRepositoryError> {
        let mut tasks = self.list()?;
        let stored = tasks
            .iter_mut()
            .find(|stored| stored.id == task.id)
            .ok_or_else(|| TaskRepositoryError::NotFound(task.id.clone()))?;
        *stored = task.clone();
        self.save(&tasks)?;
        Ok(task)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        models::{SyncStatus, TaskDescription, TaskId, TaskStatus, TaskTitle, Timestamp},
        storage::InMemoryStorage,
    };

    fn task(id: &str, title: &str) -> Task {
        Task {
            id: TaskId::parse(id).expect("id"),
            title: TaskTitle::parse(title).expect("title"),
            description: TaskDescription::parse("détail").expect("description"),
            status: TaskStatus::Doing,
            created_at: Timestamp::from_millis(5),
            updated_at: Timestamp::from_millis(6),
            deleted_at: Some(Timestamp::from_millis(7)),
            sync_status: SyncStatus::Pending,
        }
    }

    #[test]
    fn tasks_survive_a_new_repository_on_the_same_storage() {
        let mut first = StoredTaskRepository::new(InMemoryStorage::default());
        first.insert(task("a", "Un")).expect("inserted");
        first.insert(task("b", "Deux")).expect("inserted");
        let mut updated = task("a", "Un modifié");
        updated.status = TaskStatus::Done;
        first.update(updated.clone()).expect("updated");

        let second = StoredTaskRepository::new(first.storage.clone());

        let tasks = second.list().expect("listed");
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[0], updated);
    }

    #[test]
    fn seeds_only_an_empty_storage() {
        let mut repository = StoredTaskRepository::new(InMemoryStorage::default());
        repository
            .seed_if_empty(&[task("seed", "Exemple")])
            .expect("seeded");
        repository
            .seed_if_empty(&[task("other", "Autre")])
            .expect("not seeded again");

        let tasks = repository.list().expect("listed");
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].id.as_str(), "seed");
    }

    #[test]
    fn reports_unreadable_json_instead_of_trusting_it() {
        let mut storage = InMemoryStorage::default();
        storage.set(TASKS_KEY, "{not json").expect("set");

        let result = StoredTaskRepository::new(storage).list();

        assert_eq!(
            result,
            Err(TaskRepositoryError::Storage(StorageError::Corrupted {
                key: TASKS_KEY.to_owned()
            }))
        );
    }

    #[test]
    fn reports_records_that_break_a_domain_rule() {
        let mut storage = InMemoryStorage::default();
        let record = r#"[{"id":"a","title":"   ","description":"","status":"todo","created_at":1,"updated_at":1,"deleted_at":null,"sync_status":"synced"}]"#;
        storage.set(TASKS_KEY, record).expect("set");

        let result = StoredTaskRepository::new(storage).list();

        assert!(matches!(
            result,
            Err(TaskRepositoryError::Storage(StorageError::Corrupted { .. }))
        ));
    }

    #[test]
    fn updating_an_unknown_task_is_not_found() {
        let mut repository = StoredTaskRepository::new(InMemoryStorage::default());
        let unknown = task("x", "Inconnue");
        assert_eq!(
            repository.update(unknown.clone()),
            Err(TaskRepositoryError::NotFound(unknown.id))
        );
    }
}
