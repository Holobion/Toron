mod planning;
mod reminders;

use super::{day_changes, use_session_store, user_sync::UserSync, StoreError, Undo};
use crate::{
    models::{
        Contribution, ContributionContent, DailyPlan, DayPart, HomeView, LocalDate, NewTask,
        ReminderId, Task, TaskEdit, TaskId, TaskStatus, UserId,
    },
    repositories::{
        contributions_from_json, daily_plans_from_json, shown_reminders_from_json, tasks_from_json,
        ContributionRepository, LoadedRows, PowerSyncContributionRepository,
        PowerSyncDailyPlanRepository, PowerSyncReminderRepository, PowerSyncTaskRepository,
        TaskRepository, TaskRepositoryError,
    },
    services::{
        local_now, ContributionService, LegacyData, PlanningService, ReminderService, SystemClock,
        TaskService, UuidGenerator,
    },
    storage::StorageError,
    sync::{
        write_queue, ConnectionStatus, DatabaseError, QueueStatus, Snapshot, SyncState, WriteQueue,
    },
};
use dioxus::prelude::*;
use std::{cell::RefCell, rc::Rc};

type AppTaskService = TaskService<PowerSyncTaskRepository, UuidGenerator, SystemClock>;
type AppContributionService =
    ContributionService<PowerSyncContributionRepository, UuidGenerator, SystemClock>;
type AppPlanningService = PlanningService<PowerSyncDailyPlanRepository, SystemClock>;
type AppReminderService = ReminderService<PowerSyncReminderRepository, SystemClock>;

#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "native builds have no local database yet, only the browser build reads and writes these"
    )
)]
/// The task state of the signed-in user: views read it and write through it, and every
/// view that read it re-renders after a change, made here or by the synchronization. It is
/// `Copy`, so it can be moved into event handlers.
///
/// Reads come from snapshots of the user's local database, which a watch query keeps current:
/// changes made on another device appear as soon as they are downloaded. Writes are applied to
/// the snapshots right away and to the local database in order, from where PowerSync uploads them.
#[derive(Clone, Copy)]
pub struct TaskStore {
    user: Signal<UserId>,
    tasks: Signal<AppTaskService>,
    contributions: Signal<AppContributionService>,
    planning: Signal<AppPlanningService>,
    reminders: Signal<AppReminderService>,
    task_rows: Signal<Snapshot<Task>>,
    contribution_rows: Signal<Snapshot<Contribution>>,
    daily_plan_rows: Signal<Snapshot<DailyPlan>>,
    shown_reminder_rows: Signal<Snapshot<ReminderId>>,
    writes: Signal<WriteQueue>,
    revision: Signal<u64>,
    loaded: Signal<LoadedTables>,
    saving: Signal<bool>,
    sync: Signal<SyncState>,
    home_view: Signal<HomeView>,
    search_text: Signal<String>,
    today: Signal<LocalDate>,
    day_part: Signal<DayPart>,
    undo: Signal<Option<Undo>>,
    last_error: Signal<Option<StoreError>>,
}

/// Which tables of the local database have been read at least once.
#[derive(Clone, Copy, Debug, Default)]
struct LoadedTables {
    tasks: bool,
    contributions: bool,
    daily_plans: bool,
    shown_reminders: bool,
}

impl LoadedTables {
    fn is_complete(self) -> bool {
        self.tasks && self.contributions && self.daily_plans && self.shown_reminders
    }
}

#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "the synchronization hooks are called by the browser build only"
    )
)]
impl TaskStore {
    fn create(user: &UserId) -> (Self, UserSync) {
        let task_rows = Snapshot::default();
        let contribution_rows = Snapshot::default();
        let daily_plan_rows = Snapshot::default();
        let shown_reminder_rows = Snapshot::default();
        let (writes, receiver) = write_queue();
        let tasks = TaskService::new(
            PowerSyncTaskRepository::new(user.clone(), task_rows.clone(), writes.clone()),
            UuidGenerator,
            SystemClock,
        );
        let contributions = ContributionService::new(
            PowerSyncContributionRepository::new(
                user.clone(),
                contribution_rows.clone(),
                writes.clone(),
            ),
            UuidGenerator,
            SystemClock,
        );
        let planning = PlanningService::new(
            user.clone(),
            PowerSyncDailyPlanRepository::new(
                user.clone(),
                daily_plan_rows.clone(),
                writes.clone(),
            ),
            SystemClock,
        );
        let reminders = ReminderService::new(
            user.clone(),
            PowerSyncReminderRepository::new(
                user.clone(),
                shown_reminder_rows.clone(),
                writes.clone(),
            ),
            SystemClock,
        );
        let now = local_now();
        let store = Self {
            user: Signal::new(user.clone()),
            tasks: Signal::new(tasks),
            contributions: Signal::new(contributions),
            planning: Signal::new(planning),
            reminders: Signal::new(reminders),
            task_rows: Signal::new(task_rows.clone()),
            contribution_rows: Signal::new(contribution_rows.clone()),
            daily_plan_rows: Signal::new(daily_plan_rows),
            shown_reminder_rows: Signal::new(shown_reminder_rows),
            writes: Signal::new(writes),
            revision: Signal::new(0),
            loaded: Signal::new(LoadedTables::default()),
            saving: Signal::new(false),
            sync: Signal::new(SyncState::default()),
            home_view: Signal::new(HomeView::default()),
            search_text: Signal::new(String::new()),
            today: Signal::new(now.date),
            day_part: Signal::new(DayPart::at(now.time)),
            undo: Signal::new(None),
            last_error: Signal::new(None),
        };
        let sync = UserSync {
            user: user.clone(),
            receiver,
        };
        (store, sync)
    }

    /// Returns the tasks that are not deleted, or an empty list if they cannot be read (the error is then in [`Self::last_error`]).
    pub fn tasks(&self) -> Vec<Task> {
        self.watch_changes();
        let outcome = self.tasks.read().list();
        self.read_or_empty(outcome)
    }

    /// Returns whether the local database has been read once, so an empty list means "nothing
    /// stored" rather than "not loaded yet".
    pub fn is_loaded(&self) -> bool {
        self.loaded.read().is_complete()
    }

    /// Returns the activity log of the task `id`, oldest entry first, or an empty list if it cannot be read.
    pub fn contributions_for(&self, id: &TaskId) -> Vec<Contribution> {
        self.watch_changes();
        let outcome = self.contributions.read().list_for_task(id);
        self.read_or_empty(outcome)
    }

    /// Returns the activity entries of every task, or an empty list if they cannot be read.
    pub fn contributions(&self) -> Vec<Contribution> {
        self.watch_changes();
        let outcome = self.contributions.read().list();
        self.read_or_empty(outcome)
    }

    /// Returns the synchronization state: connection to the sync service and changes not uploaded yet.
    pub fn sync_state(&self) -> SyncState {
        self.sync.read().clone()
    }

    /// Replaces the tasks with `loaded`, rows read from the local database (a watch query result),
    /// unless local changes are still being applied: the next result will include them.
    pub(super) fn apply_task_rows(&self, json: &str) {
        if !self.writes.read().is_idle() {
            return;
        }
        match tasks_from_json(json) {
            Ok(loaded) => self.replace_task_rows(loaded),
            Err(error) => self.report_database_error(error),
        }
    }

    /// Replaces the activity entries, like [`Self::apply_task_rows`].
    pub(super) fn apply_contribution_rows(&self, json: &str) {
        if !self.writes.read().is_idle() {
            return;
        }
        match contributions_from_json(json) {
            Ok(loaded) => self.replace_contribution_rows(loaded),
            Err(error) => self.report_database_error(error),
        }
    }

    /// Replaces the daily plans, like [`Self::apply_task_rows`].
    pub(super) fn apply_daily_plan_rows(&self, json: &str) {
        if !self.writes.read().is_idle() {
            return;
        }
        match daily_plans_from_json(json) {
            Ok(loaded) => self.replace_daily_plan_rows(loaded),
            Err(error) => self.report_database_error(error),
        }
    }

    /// Replaces the shown reminders, like [`Self::apply_task_rows`].
    pub(super) fn apply_shown_reminder_rows(&self, json: &str) {
        if !self.writes.read().is_idle() {
            return;
        }
        match shown_reminders_from_json(json) {
            Ok(loaded) => self.replace_shown_reminder_rows(loaded),
            Err(error) => self.report_database_error(error),
        }
    }

    pub(super) fn replace_task_rows(&self, loaded: LoadedRows<Task>) {
        self.task_rows.read().replace(loaded.rows);
        let mut tables = self.loaded;
        tables.write().tasks = true;
        self.report_unreadable(loaded.error);
        self.bump();
    }

    pub(super) fn replace_contribution_rows(&self, loaded: LoadedRows<Contribution>) {
        self.contribution_rows.read().replace(loaded.rows);
        let mut tables = self.loaded;
        tables.write().contributions = true;
        self.report_unreadable(loaded.error);
        self.bump();
    }

    pub(super) fn replace_daily_plan_rows(&self, loaded: LoadedRows<DailyPlan>) {
        self.daily_plan_rows.read().replace(loaded.rows);
        let mut tables = self.loaded;
        tables.write().daily_plans = true;
        self.report_unreadable(loaded.error);
        self.bump();
    }

    pub(super) fn replace_shown_reminder_rows(&self, loaded: LoadedRows<ReminderId>) {
        self.shown_reminder_rows.read().replace(loaded.rows);
        let mut tables = self.loaded;
        tables.write().shown_reminders = true;
        self.report_unreadable(loaded.error);
        self.bump();
    }

    pub(super) fn set_connection(&self, connection: ConnectionStatus) {
        let mut sync = self.sync;
        sync.write().connection = connection;
    }

    pub(super) fn set_queue(&self, queue: QueueStatus) {
        let mut sync = self.sync;
        sync.write().queue = queue;
    }

    /// Shows `error` as the latest failure.
    pub(super) fn report_database_error(&self, error: DatabaseError) {
        let mut last_error = self.last_error;
        last_error.set(Some(error.into()));
    }

    fn report_unreadable(&self, error: Option<StorageError>) {
        if let Some(error) = error {
            let mut last_error = self.last_error;
            last_error.set(Some(TaskRepositoryError::Storage(error).into()));
        }
    }

    fn watch_changes(&self) {
        let _ = *self.revision.read();
    }

    fn bump(&self) {
        let mut revision = self.revision;
        revision += 1;
        let mut saving = self.saving;
        saving.set(!self.writes.read().is_idle());
    }

    /// Returns whether changes are still being written to the local database. Leaving the page
    /// at that moment would lose them.
    pub fn is_saving(&self) -> bool {
        *self.saving.read()
    }

    pub(super) fn mark_saved(&self) {
        let mut saving = self.saving;
        saving.set(false);
    }

    pub(super) fn writes_are_applied(&self) -> bool {
        self.writes.read().is_idle()
    }

    /// Returns what the home page shows; it is kept while navigating between pages.
    pub fn home_view(&self) -> HomeView {
        *self.home_view.read()
    }

    /// Chooses what the home page shows, instead of search results if any.
    pub fn set_home_view(&self, view: HomeView) {
        let mut current = self.home_view;
        current.set(view);
        self.set_search_text(String::new());
    }

    /// Returns what the user typed in the search field of the home page; it is kept while
    /// navigating between pages.
    pub fn search_text(&self) -> String {
        self.search_text.read().clone()
    }

    /// Replaces the text to search for; a blank one shows the home view again.
    pub fn set_search_text(&self, text: String) {
        let mut search_text = self.search_text;
        search_text.set(text);
    }

    /// Returns the current day on this device; views that read it re-render when the day changes.
    pub fn today(&self) -> LocalDate {
        *self.today.read()
    }

    /// Reads the calendar and the clock again, in case the day or its part changed since the app
    /// was opened.
    pub(super) fn refresh_now(&self) {
        let now = local_now();
        let (mut today, mut day_part) = (self.today, self.day_part);
        if *today.peek() != now.date {
            today.set(now.date);
        }
        let part = DayPart::at(now.time);
        if *day_part.peek() != part {
            day_part.set(part);
        }
    }

    /// Returns the error of the latest failed action, if any.
    pub fn last_error(&self) -> Option<StoreError> {
        self.last_error.read().clone()
    }

    /// Creates a `Backlog` task from `input` and switches the home page to a view that shows it.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn add_task(&self, input: NewTask) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().create(input);
        if let Ok(task) = &outcome {
            self.set_home_view(HomeView::showing_captured(task, self.today()));
        }
        self.record(outcome);
    }

    /// Replaces the editable values of the task `id` with `edit`.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn edit_task(&self, id: &TaskId, edit: TaskEdit) {
        let mut tasks = self.tasks;
        let outcome = tasks.write().edit(id, edit, self.today());
        self.record(outcome);
    }

    /// Plans the task `id` for today.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn assign_to_today(&self, id: &TaskId) {
        let mut tasks = self.tasks;
        let today = self.today();
        let outcome = tasks.write().assign_to_day(id, today, today);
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

    /// Adds the tasks and activity entries of `data`, saved by earlier versions, to the user's
    /// database; records that are already there are skipped. They keep their ids and dates.
    ///
    /// A failure is kept in [`Self::last_error`]; a success clears it.
    pub fn import_legacy(&self, data: &LegacyData) {
        let owner = self.user.read().clone();
        let writes = self.writes.read().clone();
        let mut tasks = PowerSyncTaskRepository::new(
            owner.clone(),
            self.task_rows.read().clone(),
            writes.clone(),
        );
        let mut contributions = PowerSyncContributionRepository::new(
            owner,
            self.contribution_rows.read().clone(),
            writes,
        );
        let outcome = (|| -> Result<(), StoreError> {
            for task in &data.tasks {
                if !self
                    .task_rows
                    .read()
                    .contains(|stored| stored.id == task.id)
                {
                    tasks.insert(task.clone())?;
                }
            }
            for contribution in &data.contributions {
                if !self
                    .contribution_rows
                    .read()
                    .contains(|stored| stored.id == contribution.id)
                {
                    contributions.insert(contribution.clone())?;
                }
            }
            Ok(())
        })();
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
        self.bump();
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

/// Creates the [`TaskStore`] of `user`, on that user's local database, starts the database and
/// its synchronization (stopped when the calling component goes away), and makes the store
/// available to every descendant of the calling component.
pub fn provide_task_store(user: &UserId) -> TaskStore {
    let sessions = use_session_store();
    let user = user.clone();
    let (store, sync) = use_hook(move || {
        let (store, sync) = TaskStore::create(&user);
        (store, Rc::new(RefCell::new(Some(sync))))
    });
    use_future(move || {
        let sync = sync.borrow_mut().take();
        async move {
            if let Some(sync) = sync {
                sync.run(store, sessions).await;
            }
        }
    });
    use_future(move || day_changes::follow(store));
    use_context_provider(move || store)
}

/// Returns the [`TaskStore`] provided by an ancestor; it must have been created with [`provide_task_store`].
pub fn use_task_store() -> TaskStore {
    use_context::<TaskStore>()
}
