use super::StoreError;
use crate::{
    models::{
        Contribution, ContributionContent, NewTask, Task, TaskDescription, TaskFilter, TaskId,
        TaskStatus, TaskTitle, UserId,
    },
    repositories::{StoredContributionRepository, StoredTaskRepository, TaskRepositoryError},
    services::{ContributionService, SystemClock, TaskService, UuidGenerator},
    storage::{default_storage, AppStorage, ScopedStorage},
};
use dioxus::prelude::*;

type UserStorage = ScopedStorage<AppStorage>;
type AppTaskService = TaskService<StoredTaskRepository<UserStorage>, UuidGenerator, SystemClock>;
type AppContributionService =
    ContributionService<StoredContributionRepository<UserStorage>, UuidGenerator, SystemClock>;

/// The task state of the signed-in user: views read it and write through it, and every
/// view that read it re-renders after a change. It is `Copy`, so it can be moved into event handlers.
#[derive(Clone, Copy)]
pub struct TaskStore {
    tasks: Signal<AppTaskService>,
    contributions: Signal<AppContributionService>,
    filter: Signal<TaskFilter>,
    last_error: Signal<Option<StoreError>>,
}

impl TaskStore {
    fn for_user(user: &UserId) -> Self {
        let storage = || ScopedStorage::new(default_storage(), user);
        let tasks = TaskService::new(
            StoredTaskRepository::new(storage()),
            UuidGenerator,
            SystemClock,
        );
        let contributions = ContributionService::new(
            StoredContributionRepository::new(storage()),
            UuidGenerator,
            SystemClock,
        );
        Self {
            tasks: Signal::new(tasks),
            contributions: Signal::new(contributions),
            filter: Signal::new(TaskFilter::default()),
            last_error: Signal::new(None),
        }
    }

    /// Returns the tasks that are not deleted, or an empty list if they cannot be read (the error is then in [`Self::last_error`]).
    pub fn tasks(&self) -> Vec<Task> {
        let outcome = self.tasks.read().list();
        self.read_or_empty(outcome)
    }

    /// Returns the activity log of the task `id`, oldest entry first, or an empty list if it cannot be read.
    pub fn contributions_for(&self, id: &TaskId) -> Vec<Contribution> {
        let outcome = self.contributions.read().list_for_task(id);
        self.read_or_empty(outcome)
    }

    /// Returns the filter of the home list; it is kept while navigating between pages.
    pub fn filter(&self) -> TaskFilter {
        *self.filter.read()
    }

    /// Chooses which tasks the home list shows.
    pub fn set_filter(&self, filter: TaskFilter) {
        let mut current = self.filter;
        current.set(filter);
    }

    /// Returns the error of the latest failed action, if any.
    pub fn last_error(&self) -> Option<StoreError> {
        self.last_error.read().clone()
    }

    /// Creates a `Backlog` task with `title` and switches the home list to the backlog, so the new task is visible.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn add_task(&self, title: TaskTitle) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().create(NewTask::titled(title));
        if outcome.is_ok() {
            self.set_filter(TaskFilter::Backlog);
        }
        self.record(outcome);
    }

    /// Replaces the title and the description of the task `id`.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn edit_task(&self, id: &TaskId, title: TaskTitle, description: TaskDescription) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().edit(id, title, description);
        self.record(outcome);
    }

    /// Soft deletes the task `id` and its activity log; they disappear from the store's reads.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn delete_task(&self, id: &TaskId) {
        let mut tasks = self.tasks;
        let mut contributions = self.contributions;
        let outcome: Result<(), StoreError> = (|| {
            tasks.write().delete(id)?;
            contributions.write().delete_for_task(id)?;
            Ok(())
        })();
        self.record(outcome);
    }

    /// Adds an entry with `content` to the activity log of the task `id`.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn add_contribution(&self, id: &TaskId, content: ContributionContent) {
        let mut contributions = self.contributions;
        let outcome = contributions.write().add(id, content);
        self.record(outcome);
    }

    /// Marks the task `id` as done, or back to `Todo` if it already was done.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn toggle_done(&self, id: &TaskId) {
        self.change_status(id, TaskStatus::toggled_done);
    }

    /// Moves the task `id` to its next status (`Todo` → `Doing` → `Done`, then back to `Todo`).
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn advance(&self, id: &TaskId) {
        self.change_status(id, TaskStatus::next_step);
    }

    fn change_status(&self, id: &TaskId, next: fn(TaskStatus) -> TaskStatus) {
        let mut tasks = self.tasks;
        let outcome = (|| {
            let current = tasks
                .read()
                .list()?
                .into_iter()
                .find(|task| &task.id == id)
                .ok_or_else(|| TaskRepositoryError::NotFound(id.clone()))?;
            tasks.write().set_status(id, next(current.status))
        })();
        self.record(outcome);
    }

    fn record<T, E: Into<StoreError>>(&self, outcome: Result<T, E>) {
        let mut last_error = self.last_error;
        last_error.set(outcome.err().map(Into::into));
    }

    fn read_or_empty<T, E: Into<StoreError>>(&self, outcome: Result<Vec<T>, E>) -> Vec<T> {
        match outcome {
            Ok(items) => items,
            Err(error) => {
                let mut last_error = self.last_error;
                last_error.set(Some(error.into()));
                Vec::new()
            }
        }
    }
}

/// Creates the [`TaskStore`] of `user`, on local storage scoped to that user, and makes it
/// available to every descendant of the calling component.
pub fn provide_task_store(user: &UserId) -> TaskStore {
    let user = user.clone();
    use_context_provider(move || TaskStore::for_user(&user))
}

/// Returns the [`TaskStore`] provided by an ancestor; it must have been created with [`provide_task_store`].
pub fn use_task_store() -> TaskStore {
    use_context::<TaskStore>()
}
