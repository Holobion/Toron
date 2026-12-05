use crate::{
    models::{NewTask, Task, TaskDescription, TaskId, TaskStatus, TaskTitle},
    repositories::{MockTaskRepository, TaskRepositoryError},
    services::{SequentialIdGenerator, SystemClock, TaskService},
};
use dioxus::prelude::*;

type AppTaskService = TaskService<MockTaskRepository, SequentialIdGenerator, SystemClock>;

/// The single task state of the app: views read it and write through it, and every
/// view that read it re-renders after a change. It is `Copy`, so it can be moved into event handlers.
#[derive(Clone, Copy)]
pub struct TaskStore {
    service: Signal<AppTaskService>,
    last_error: Signal<Option<TaskRepositoryError>>,
}

impl TaskStore {
    fn new() -> Self {
        let service = TaskService::new(
            MockTaskRepository::with_seed_data(),
            SequentialIdGenerator::default(),
            SystemClock,
        );
        Self {
            service: Signal::new(service),
            last_error: Signal::new(None),
        }
    }

    /// Returns the tasks that are not deleted, or an empty list if they cannot be read (the error is then in [`Self::last_error`]).
    pub fn tasks(&self) -> Vec<Task> {
        match self.service.read().list() {
            Ok(tasks) => tasks,
            Err(error) => {
                let mut last_error = self.last_error;
                last_error.set(Some(error));
                Vec::new()
            }
        }
    }

    /// Returns the error of the latest failed action, if any.
    pub fn last_error(&self) -> Option<TaskRepositoryError> {
        self.last_error.read().clone()
    }

    /// Creates a `Todo` task with `title`.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn add_task(&self, title: TaskTitle) {
        let mut service = self.service;
        let mut last_error = self.last_error;
        let outcome = service.write().create(NewTask::titled(title));
        last_error.set(outcome.err());
    }

    /// Replaces the title and the description of the task `id`.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn edit_task(&self, id: &TaskId, title: TaskTitle, description: TaskDescription) {
        let mut service = self.service;
        let mut last_error = self.last_error;
        let outcome = service.write().edit(id, title, description);
        last_error.set(outcome.err());
    }

    /// Soft deletes the task `id`; it disappears from [`Self::tasks`].
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn delete_task(&self, id: &TaskId) {
        let mut service = self.service;
        let mut last_error = self.last_error;
        let outcome = service.write().delete(id);
        last_error.set(outcome.err());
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
        let mut service = self.service;
        let mut last_error = self.last_error;
        let outcome = (|| {
            let current = service
                .read()
                .list()?
                .into_iter()
                .find(|task| &task.id == id)
                .ok_or_else(|| TaskRepositoryError::NotFound(id.clone()))?;
            service.write().set_status(id, next(current.status))
        })();
        last_error.set(outcome.err());
    }
}

/// Creates the [`TaskStore`] and makes it available to every descendant of the calling component.
pub fn provide_task_store() -> TaskStore {
    use_context_provider(TaskStore::new)
}

/// Returns the [`TaskStore`] provided by an ancestor; it must have been created with [`provide_task_store`].
pub fn use_task_store() -> TaskStore {
    use_context::<TaskStore>()
}
