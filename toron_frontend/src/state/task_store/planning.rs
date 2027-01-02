//! Planning actions of the [`TaskStore`]: sorting captures, deciding on unfinished tasks, and undoing.

use super::TaskStore;
use crate::{
    models::{
        leftovers, new_captures, DailyPlan, LocalDate, Task, TaskId, TaskPriority, TaskSchedule,
        TaskStatus,
    },
    repositories::TaskRepositoryError,
    services::local_now,
    state::{StoreError, Undo, UndoableAction},
};
use dioxus::prelude::*;

impl TaskStore {
    /// Returns the day to plan now: today, or tomorrow in the evening.
    pub fn day_to_plan(&self) -> LocalDate {
        self.day_part.read().day_to_plan(self.today())
    }

    /// Returns the plan of `day`, or `None` when nothing was settled for it yet.
    pub fn daily_plan(&self, day: LocalDate) -> Option<DailyPlan> {
        self.watch_changes();
        let outcome = self.planning.read().plan_of(day);
        self.read_or_empty(outcome.map(Vec::from_iter)).pop()
    }

    /// Returns the day the user should be invited to plan now, or `None` when it is already
    /// planned or there is nothing to plan.
    pub fn day_waiting_for_a_plan(&self) -> Option<LocalDate> {
        let day = self.day_to_plan();
        let is_planned = self.daily_plan(day).is_some_and(|plan| plan.is_completed());
        let is_waiting = self.is_loaded() && !is_planned && self.tasks().iter().any(Task::is_open);
        is_waiting.then_some(day)
    }

    /// Returns the captured tasks still to be sorted, oldest first.
    pub fn new_captures(&self) -> Vec<Task> {
        new_captures(self.tasks())
    }

    /// Returns the unfinished tasks of the days before `day` to decide on, earliest day first. Those
    /// still among [`Self::new_captures`] are left out: they are sorted there.
    pub fn leftovers(&self, day: LocalDate) -> Vec<Task> {
        let captures = self.new_captures();
        let mut tasks = self.tasks();
        tasks.retain(|task| captures.iter().all(|capture| capture.id != task.id));
        leftovers(tasks, day, local_now())
    }

    /// Records that the captured tasks `ids` are sorted.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn finish_triage(&self, ids: &[TaskId]) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().finish_triage(ids);
        self.record(outcome);
    }

    /// Makes the task `id` the most important one of `day`.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn choose_top_task(&self, day: LocalDate, id: &TaskId) {
        let mut planning = self.planning;
        let outcome = planning.write().choose_top_task(day, id);
        self.record(outcome);
    }

    /// Finishes the planning of `day`, with `top_task` as its most important task.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn complete_planning(&self, day: LocalDate, top_task: Option<TaskId>) {
        let mut planning = self.planning;
        let outcome = planning.write().complete(day, top_task);
        self.record(outcome);
    }

    /// Adds the task `id` to the tasks of `day`; [`Self::undo`] puts it back.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn pick_task(&self, id: &TaskId, day: LocalDate) {
        self.move_tasks(UndoableAction::Picked, std::slice::from_ref(id), day);
    }

    /// Gives the task `id` the schedule `schedule`; a `Backlog` task becomes `Todo` with a date.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn plan_task(&self, id: &TaskId, schedule: TaskSchedule) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().plan(id, schedule, self.today());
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

    /// Carries the tasks `ids` over to `day`; [`Self::undo`] puts them back.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn keep_tasks(&self, ids: &[TaskId], day: LocalDate) {
        self.move_tasks(UndoableAction::Kept, ids, day);
    }

    /// Carries the task `id` over to `day`, later than the day being planned; [`Self::undo`] puts
    /// it back.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn postpone_task(&self, id: &TaskId, day: LocalDate) {
        self.move_tasks(UndoableAction::Postponed, std::slice::from_ref(id), day);
    }

    /// Marks the task `id` as done; [`Self::undo`] brings it back.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn finish_task(&self, id: &TaskId) {
        let mut tasks = self.tasks;
        self.change_undoably(UndoableAction::Finished, std::slice::from_ref(id), |id| {
            tasks.write().set_status(id, TaskStatus::Done)
        });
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

    /// Marks the task `id` as "to deepen", or removes that mark.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn toggle_to_deepen(&self, id: &TaskId) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().toggle_to_deepen(id);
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

    fn move_tasks(&self, action: UndoableAction, ids: &[TaskId], day: LocalDate) {
        let mut tasks = self.tasks;
        let today = self.today();
        self.change_undoably(action, ids, |id| {
            tasks.write().assign_to_day(id, day, today)
        });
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
