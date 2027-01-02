use crate::{
    models::{
        LocalDate, NewTask, SyncStatus, Task, TaskDescription, TaskEdit, TaskId, TaskPriority,
        TaskSchedule, TaskStatus, TaskTitle,
    },
    repositories::{TaskRepository, TaskRepositoryError},
};

use super::{Clock, IdGenerator};

/// Task use cases. Identifiers and timestamps come from the injected generator and clock,
/// and every change marks the task as waiting for synchronization. An action that leaves a task as it
/// was is not a change: nothing is stored.
pub struct TaskService<R, I, C> {
    repository: R,
    ids: I,
    clock: C,
}

#[allow(dead_code)]
impl<R, I, C> TaskService<R, I, C>
where
    R: TaskRepository,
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

    /// Returns the tasks that have not been deleted.
    pub fn list(&self) -> Result<Vec<Task>, TaskRepositoryError> {
        let tasks = self.repository.list()?;
        Ok(tasks
            .into_iter()
            .filter(|task| !task.is_deleted())
            .collect())
    }

    /// Creates a `Backlog` task with a new id and the current time.
    pub fn create(&mut self, input: NewTask) -> Result<Task, TaskRepositoryError> {
        let now = self.clock.now();
        self.repository.insert(Task {
            id: self.ids.next_task_id(),
            title: input.title,
            description: input.description,
            status: TaskStatus::Backlog,
            schedule: input.schedule,
            priority: input.priority,
            abandoned_at: None,
            carried_from: None,
            triaged_at: None,
            to_deepen_since: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            sync_status: SyncStatus::Pending,
        })
    }

    /// Sets the status of the task `id`; an abandoned task is thereby resumed.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn set_status(
        &mut self,
        id: &TaskId,
        status: TaskStatus,
    ) -> Result<Task, TaskRepositoryError> {
        self.change(id, |task| {
            task.status = status;
            task.abandoned_at = None;
        })
    }

    /// Replaces the title of the task `id`.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn rename(&mut self, id: &TaskId, title: TaskTitle) -> Result<Task, TaskRepositoryError> {
        self.change(id, |task| task.title = title)
    }

    /// Replaces the description of the task `id`.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn describe(
        &mut self,
        id: &TaskId,
        description: TaskDescription,
    ) -> Result<Task, TaskRepositoryError> {
        self.change(id, |task| task.description = description)
    }

    /// Replaces the editable values of the task `id` with `edit`, in one change made on `today`.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn edit(
        &mut self,
        id: &TaskId,
        edit: TaskEdit,
        today: LocalDate,
    ) -> Result<Task, TaskRepositoryError> {
        self.change(id, |task| {
            task.title = edit.title;
            task.description = edit.description;
            task.reschedule(edit.schedule, today);
            task.priority = edit.priority;
        })
    }

    /// Plans the task `id` for `day`, in one change made on `today`: its schedule is moved there, and a `Backlog`
    /// task becomes `Todo`.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn assign_to_day(
        &mut self,
        id: &TaskId,
        day: LocalDate,
        today: LocalDate,
    ) -> Result<Task, TaskRepositoryError> {
        self.change(id, |task| {
            schedule_task(task, task.schedule.moved_to(day), today)
        })
    }

    /// Gives the task `id` the schedule `schedule`, in one change made on `today`; a `Backlog` task becomes `Todo`
    /// when it gets a date.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn plan(
        &mut self,
        id: &TaskId,
        schedule: TaskSchedule,
        today: LocalDate,
    ) -> Result<Task, TaskRepositoryError> {
        self.change(id, |task| schedule_task(task, schedule, today))
    }

    /// Replaces the priority of the task `id`.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn prioritize(
        &mut self,
        id: &TaskId,
        priority: TaskPriority,
    ) -> Result<Task, TaskRepositoryError> {
        self.change(id, |task| task.priority = priority)
    }

    /// Records that the captured tasks `ids` are sorted. Those sorted or deleted meanwhile, here or on
    /// another device, stay as they are.
    ///
    /// Returns a [`TaskRepositoryError`] when a task cannot be read or stored.
    pub fn finish_triage(&mut self, ids: &[TaskId]) -> Result<(), TaskRepositoryError> {
        let triaged_at = self.clock.now();
        let still_listed = self
            .list()?
            .into_iter()
            .filter(|task| ids.contains(&task.id));
        for task in still_listed {
            self.change(&task.id, |task| {
                task.triaged_at.get_or_insert(triaged_at);
            })?;
        }
        Ok(())
    }

    /// Abandons the task `id`: it is no longer to be done, but keeps its status and its schedule.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn abandon(&mut self, id: &TaskId) -> Result<Task, TaskRepositoryError> {
        let abandoned_at = self.clock.now();
        self.change(id, |task| task.abandoned_at = Some(abandoned_at))
    }

    /// Resumes the abandoned task `id`, as it was before.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn resume(&mut self, id: &TaskId) -> Result<Task, TaskRepositoryError> {
        self.change(id, |task| task.abandoned_at = None)
    }

    /// Marks the task `id` as "to deepen", or removes that mark.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn toggle_to_deepen(&mut self, id: &TaskId) -> Result<Task, TaskRepositoryError> {
        let now = self.clock.now();
        self.change(id, |task| {
            task.to_deepen_since = match task.to_deepen_since {
                Some(_) => None,
                None => Some(now),
            }
        })
    }

    /// Gives the task `previous.id` the planning it had in `previous`: its schedule, its status,
    /// and whether it is abandoned or carried over. Its other values stay as they are now.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was deleted.
    pub fn restore_planning(&mut self, previous: &Task) -> Result<Task, TaskRepositoryError> {
        self.change(&previous.id, |task| {
            task.schedule = previous.schedule;
            task.status = previous.status;
            task.abandoned_at = previous.abandoned_at;
            task.carried_from = previous.carried_from;
        })
    }

    /// Soft deletes the task `id`: it stays stored with `deleted_at` set and leaves [`Self::list`].
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when the task does not exist or was already deleted.
    pub fn delete(&mut self, id: &TaskId) -> Result<(), TaskRepositoryError> {
        let deleted_at = self.clock.now();
        self.change(id, |task| task.deleted_at = Some(deleted_at))
            .map(drop)
    }

    fn change(
        &mut self,
        id: &TaskId,
        apply: impl FnOnce(&mut Task),
    ) -> Result<Task, TaskRepositoryError> {
        let stored = self
            .repository
            .list()?
            .into_iter()
            .find(|task| &task.id == id && !task.is_deleted())
            .ok_or_else(|| TaskRepositoryError::NotFound(id.clone()))?;
        let mut task = stored.clone();
        apply(&mut task);
        if task == stored {
            return Ok(stored);
        }
        task.updated_at = self.clock.now();
        task.sync_status = SyncStatus::Pending;
        self.repository.update(task)
    }
}

/// Gives `task` a schedule on `today`; one with a date is a decision to do the task.
fn schedule_task(task: &mut Task, schedule: TaskSchedule, today: LocalDate) {
    task.reschedule(schedule, today);
    if task.status == TaskStatus::Backlog && schedule != TaskSchedule::Whenever {
        task.status = TaskStatus::Todo;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        models::{TaskPriority, TaskSchedule, Timestamp},
        repositories::MockTaskRepository,
        services::{SequentialIdGenerator, StepClock},
    };

    type TestService = TaskService<MockTaskRepository, SequentialIdGenerator, StepClock>;

    fn service() -> TestService {
        TaskService::new(
            MockTaskRepository::new(),
            SequentialIdGenerator::default(),
            StepClock::starting_at(100),
        )
    }

    fn title(raw: &str) -> TaskTitle {
        TaskTitle::parse(raw).expect("valid title")
    }

    fn create(service: &mut TestService, raw: &str) -> Task {
        service
            .create(NewTask::titled(title(raw)))
            .expect("task should be created")
    }

    fn today() -> LocalDate {
        LocalDate::parse("2027-01-04").expect("date")
    }

    #[test]
    fn creates_backlog_tasks_with_generated_id_and_clock_time() {
        let mut service = service();

        let first = create(&mut service, "Acheter du pain");
        let second = create(&mut service, "Lire");

        assert_eq!(first.title.as_str(), "Acheter du pain");
        assert_eq!(first.status, TaskStatus::Backlog);
        assert_eq!(first.sync_status, SyncStatus::Pending);
        assert_eq!(first.created_at, Timestamp::from_millis(100));
        assert_eq!(first.updated_at, first.created_at);
        assert_ne!(first.id, second.id);
        assert_eq!(service.list().expect("tasks should be listed").len(), 2);
    }

    #[test]
    fn changes_status_and_refreshes_the_update_time() {
        let mut service = service();
        let task = create(&mut service, "Lire");

        let updated = service
            .set_status(&task.id, TaskStatus::Done)
            .expect("task should be updated");

        assert_eq!(updated.status, TaskStatus::Done);
        assert!(updated.updated_at > updated.created_at);
        assert_eq!(updated.sync_status, SyncStatus::Pending);
    }

    #[test]
    fn renames_and_describes_tasks() {
        let mut service = service();
        let task = create(&mut service, "Lire");

        service
            .rename(&task.id, title("Lire un chapitre"))
            .expect("task should be renamed");
        let described = service
            .describe(
                &task.id,
                TaskDescription::parse("Chapitre 3").expect("valid description"),
            )
            .expect("task should be described");

        assert_eq!(described.title.as_str(), "Lire un chapitre");
        assert_eq!(described.description.as_str(), "Chapitre 3");
    }

    #[test]
    fn creates_tasks_with_their_schedule() {
        let schedule = TaskSchedule::parse("at:2027-01-02T14:00").expect("schedule");
        let task = service()
            .create(NewTask {
                schedule,
                ..NewTask::titled(title("Appeler"))
            })
            .expect("task should be created");
        assert_eq!(task.schedule, schedule);
        assert_eq!(task.status, TaskStatus::Backlog);
    }

    #[test]
    fn edits_every_value_in_one_change() {
        let mut service = service();
        let task = create(&mut service, "Lire");

        let schedule = TaskSchedule::parse("deadline:2027-01-08").expect("schedule");

        let edited = service
            .edit(
                &task.id,
                TaskEdit {
                    title: title("Lire un livre"),
                    description: TaskDescription::parse("Roman").expect("valid description"),
                    schedule,
                    priority: TaskPriority::P1,
                },
                today(),
            )
            .expect("task should be edited");

        assert_eq!(edited.title.as_str(), "Lire un livre");
        assert_eq!(edited.description.as_str(), "Roman");
        assert_eq!(edited.schedule, schedule);
        assert_eq!(edited.priority, TaskPriority::P1);
        assert_eq!(edited.updated_at, Timestamp::from_millis(101));
    }

    #[test]
    fn assigning_to_a_day_plans_the_task() {
        let mut service = service();
        let task = create(&mut service, "Lire");
        let day = LocalDate::parse("2027-01-02").expect("date");

        let planned = service.assign_to_day(&task.id, day, day).expect("assigned");
        assert_eq!(planned.schedule, TaskSchedule::Deadline(day));
        assert_eq!(planned.status, TaskStatus::Todo);

        service
            .set_status(&task.id, TaskStatus::Doing)
            .expect("started");
        let again = service.assign_to_day(&task.id, day, day).expect("assigned");
        assert_eq!(again.status, TaskStatus::Doing, "only a draft changes");
    }

    #[test]
    fn carrying_a_task_over_can_be_undone() {
        let mut service = service();
        let task = create(&mut service, "Lire");
        let planned = service
            .assign_to_day(&task.id, today(), today())
            .expect("planned");
        let tomorrow = today().plus_days(1).expect("day");
        let carried = service
            .assign_to_day(&task.id, tomorrow, today())
            .expect("carried over");
        assert_eq!(carried.carried_over_from(), Some(today()));
        let restored = service.restore_planning(&planned).expect("restored");
        assert_eq!(restored.schedule, planned.schedule);
        assert_eq!(restored.carried_from, None);
    }

    #[test]
    fn deleting_is_soft_and_hides_the_task() {
        let mut service = service();
        let task = create(&mut service, "Lire");

        service.delete(&task.id).expect("task should be deleted");

        assert!(service.list().expect("tasks should be listed").is_empty());
        let stored = service.repository.list().expect("stored tasks");
        assert_eq!(stored.len(), 1);
        assert!(stored[0].deleted_at.is_some());
        assert_eq!(stored[0].sync_status, SyncStatus::Pending);
    }

    #[test]
    fn reports_unknown_and_deleted_tasks_as_not_found() {
        let mut service = service();
        let task = create(&mut service, "Lire");
        service.delete(&task.id).expect("task should be deleted");

        assert_eq!(
            service.set_status(&task.id, TaskStatus::Doing),
            Err(TaskRepositoryError::NotFound(task.id.clone()))
        );
        assert_eq!(
            service.delete(&task.id),
            Err(TaskRepositoryError::NotFound(task.id))
        );
    }

    #[test]
    fn abandoning_and_resuming_keep_the_rest() {
        let mut service = service();
        let task = create(&mut service, "Lire");
        let abandoned = service.abandon(&task.id).expect("abandoned");
        assert!(abandoned.is_abandoned());
        assert_eq!(abandoned.status, task.status);
        let resumed = service.resume(&task.id).expect("resumed");
        assert!(resumed.is_open());
        assert_eq!(resumed.status, task.status);
    }

    #[test]
    fn changing_the_status_resumes_an_abandoned_task() {
        let mut service = service();
        let task = create(&mut service, "Lire");
        service.abandon(&task.id).expect("abandoned");
        let started = service
            .set_status(&task.id, TaskStatus::Doing)
            .expect("started");
        assert_eq!(started.abandoned_at, None);
    }

    #[test]
    fn planning_a_date_leaves_the_backlog_and_can_be_undone() {
        let mut service = service();
        let task = create(&mut service, "Lire");
        let undated = service
            .plan(&task.id, TaskSchedule::Whenever, today())
            .expect("planned");
        assert_eq!(undated.status, TaskStatus::Backlog);

        let dated = TaskSchedule::parse("deadline:2027-01-08").expect("schedule");
        let planned = service.plan(&task.id, dated, today()).expect("planned");
        assert_eq!(planned.schedule, dated);
        assert_eq!(planned.status, TaskStatus::Todo);

        service
            .prioritize(&task.id, TaskPriority::P1)
            .expect("prioritized");
        let restored = service.restore_planning(&task).expect("restored");
        assert_eq!(restored.schedule, task.schedule);
        assert_eq!(restored.status, task.status);
        assert_eq!(
            restored.priority,
            TaskPriority::P1,
            "not part of the planning"
        );
    }

    #[test]
    fn a_change_that_changes_nothing_is_not_stored() {
        let mut service = service();
        let today = today();
        let id = create(&mut service, "Write").id;
        let planned = service.assign_to_day(&id, today, today).expect("planned");
        let edit = TaskEdit {
            title: planned.title.clone(),
            description: planned.description.clone(),
            schedule: planned.schedule,
            priority: planned.priority,
        };
        assert_eq!(
            service.assign_to_day(&id, today, today),
            Ok(planned.clone())
        );
        assert_eq!(service.edit(&id, edit, today), Ok(planned.clone()));
        assert_eq!(
            service.prioritize(&id, planned.priority),
            Ok(planned.clone())
        );
        assert_eq!(service.list(), Ok(vec![planned]));
    }

    #[test]
    fn the_mark_to_deepen_outlives_the_planning_of_the_task() {
        let mut service = service();
        let id = create(&mut service, "Lire").id;
        let marked = service.toggle_to_deepen(&id).expect("marked");
        assert!(marked.is_to_deepen());
        assert_eq!(marked.status, TaskStatus::Backlog);

        let before = service.list().expect("tasks").remove(0);
        let abandoned = service.abandon(&id).expect("abandoned");
        assert!(!abandoned.is_to_deepen());
        let restored = service.restore_planning(&before).expect("restored");
        assert!(restored.is_to_deepen());
        assert_eq!(restored.to_deepen_since, marked.to_deepen_since);

        let unmarked = service.toggle_to_deepen(&id).expect("unmarked");
        assert_eq!(unmarked.to_deepen_since, None);
    }

    #[test]
    fn finishing_a_triage_sorts_only_the_given_tasks_once() {
        let mut service = service();
        let shown = create(&mut service, "Shown").id;
        let arrived_meanwhile = create(&mut service, "Arrived meanwhile").id;
        let deleted = create(&mut service, "Deleted").id;
        service.delete(&deleted).expect("deleted");

        let ids = [shown.clone(), deleted];
        service.finish_triage(&ids).expect("sorted");
        let sorted = service.list().expect("tasks");
        service.finish_triage(&ids).expect("already sorted");

        let is_sorted = |id: &TaskId| {
            let task = sorted.iter().find(|task| &task.id == id);
            task.is_some_and(|task| task.triaged_at.is_some())
        };
        assert!(is_sorted(&shown) && !is_sorted(&arrived_meanwhile));
        assert_eq!(service.list(), Ok(sorted));
    }
}
