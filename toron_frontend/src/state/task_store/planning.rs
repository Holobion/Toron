//! Planning actions of the [`TaskStore`]: sorting captures, abandoning tasks, and undoing.

use super::TaskStore;
use crate::{
    models::{new_captures, LocalDate, Task, TaskId, TaskPriority, TaskSchedule},
    repositories::TaskRepositoryError,
    state::{StoreError, Undo, UndoableAction},
};
use dioxus::prelude::*;

impl TaskStore {
    /// Returns the day to plan now: today, or tomorrow in the evening.
    pub fn day_to_plan(&self) -> LocalDate {
        self.day_part.read().day_to_plan(self.today())
    }

    /// Returns the tasks captured since the captures were last sorted, oldest first.
    pub fn new_captures(&self) -> Vec<Task> {
        self.watch_changes();
        let last_triage = self.planning.read().last_triage();
        match last_triage {
            Ok(last_triage) => new_captures(&self.tasks(), last_triage),
            Err(error) => self.read_or_empty(Err(error)),
        }
    }

    /// Records, in the plan of `day`, that the current captures are sorted.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn finish_triage(&self, day: LocalDate) {
        let mut planning = self.planning;
        let outcome = planning.write().finish_triage(day);
        self.record(outcome);
    }

    /// Gives the task `id` the schedule `schedule`; a `Backlog` task becomes `Todo` with a date.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn plan_task(&self, id: &TaskId, schedule: TaskSchedule) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().plan(id, schedule);
        self.record(outcome);
    }

    /// Gives the task `id` the priority `priority`.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn prioritize_task(&self, id: &TaskId, priority: TaskPriority) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().prioritize(id, priority);
        self.record(outcome);
    }

    /// Abandons the task `id`; [`Self::undo`] brings it back.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn abandon_task(&self, id: &TaskId) {
        let mut tasks = self.tasks;
        self.change_undoably(UndoableAction::Abandoned, std::slice::from_ref(id), |id| {
            tasks.write().abandon(id)
        });
    }

    /// Resumes the abandoned task `id`, as it was.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn resume_task(&self, id: &TaskId) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().resume(id);
        self.record(outcome);
    }

    /// Returns the latest action that can still be undone.
    pub fn undoable(&self) -> Option<Undo> {
        self.undo.read().clone()
    }

    /// Forgets the action that could be undone.
    pub fn forget_undo(&self) {
        let mut undo = self.undo;
        if undo.peek().is_some() {
            undo.set(None);
        }
    }

    /// Gives the tasks of the latest undoable action the planning they had before it.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn undo(&self) {
        let Some(undo) = self.undoable() else {
            return;
        };
        let mut tasks = self.tasks;
        let outcome = undo
            .previous
            .iter()
            .try_for_each(|previous| tasks.write().restore_planning(previous).map(drop));
        self.forget_undo();
        self.record(outcome);
    }

    /// Applies `change` to every task of `ids`, and remembers how they were to undo `action`.
    fn change_undoably(
        &self,
        action: UndoableAction,
        ids: &[TaskId],
        mut change: impl FnMut(&TaskId) -> Result<Task, TaskRepositoryError>,
    ) {
        let outcome = (|| -> Result<(), StoreError> {
            let previous = self
                .tasks
                .peek()
                .list()?
                .into_iter()
                .filter(|task| ids.contains(&task.id))
                .collect();
            for id in ids {
                change(id)?;
            }
            let mut undo = self.undo;
            undo.set(Some(Undo { action, previous }));
            Ok(())
        })();
        self.record(outcome);
    }
}
