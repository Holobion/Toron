//! Behaviour every repository implementation must have, run against each of them: the mocks,
//! the browser storage repositories and the PowerSync repositories (on a real SQLite database).

use super::{
    ContributionRepository, ContributionRepositoryError, DailyPlanRepository, TaskRepository,
    TaskRepositoryError,
};
use crate::models::{
    Contribution, ContributionContent, ContributionId, DailyPlan, LocalDate, SyncStatus, Task,
    TaskDescription, TaskId, TaskPriority, TaskSchedule, TaskStatus, TaskTitle, Timestamp, UserId,
};

fn task(id: &str, title: &str, created_at: u64) -> Task {
    Task {
        id: TaskId::parse(id).expect("id"),
        title: TaskTitle::parse(title).expect("title"),
        description: TaskDescription::parse("détail").expect("description"),
        status: TaskStatus::Backlog,
        schedule: TaskSchedule::default(),
        priority: TaskPriority::default(),
        abandoned_at: None,
        carried_from: None,
        triaged_at: None,
        to_deepen_since: None,
        created_at: Timestamp::from_millis(created_at),
        updated_at: Timestamp::from_millis(created_at),
        deleted_at: None,
        sync_status: SyncStatus::Pending,
    }
}

fn contribution(id: &str, task_id: &str, created_at: u64) -> Contribution {
    Contribution {
        id: ContributionId::parse(id).expect("id"),
        task_id: TaskId::parse(task_id).expect("task id"),
        content: ContributionContent::parse("avancé").expect("content"),
        created_at: Timestamp::from_millis(created_at),
        updated_at: Timestamp::from_millis(created_at),
        deleted_at: None,
        sync_status: SyncStatus::Pending,
    }
}

/// Checks the [`TaskRepository`] contract. `settle` lets an asynchronous implementation finish
/// its pending work (and reload what it stored) before each read.
pub fn task_repository_contract<R: TaskRepository>(
    mut repository: R,
    mut settle: impl FnMut(&mut R),
) {
    assert_eq!(repository.list(), Ok(Vec::new()), "starts empty");

    let first = task("11111111-1111-4111-8111-111111111111", "Première", 1_000);
    let second = task("22222222-2222-4222-8222-222222222222", "Seconde", 2_000);
    assert_eq!(repository.insert(first.clone()), Ok(first.clone()));
    assert_eq!(repository.insert(second.clone()), Ok(second.clone()));
    settle(&mut repository);
    assert_eq!(
        repository.list(),
        Ok(vec![first.clone(), second.clone()]),
        "keeps inserted tasks, oldest first"
    );

    let mut changed = first.clone();
    changed.title = TaskTitle::parse("Première modifiée").expect("title");
    changed.description = TaskDescription::default();
    changed.status = TaskStatus::Done;
    changed.updated_at = Timestamp::from_millis(3_000);
    changed.deleted_at = Some(Timestamp::from_millis(3_000));
    assert_eq!(repository.update(changed.clone()), Ok(changed.clone()));
    settle(&mut repository);
    assert_eq!(
        repository.list(),
        Ok(vec![changed, second]),
        "replaces the updated task, deleted ones included"
    );

    let unknown = task("33333333-3333-4333-8333-333333333333", "Inconnue", 4_000);
    assert_eq!(
        repository.update(unknown.clone()),
        Err(TaskRepositoryError::NotFound(unknown.id)),
        "refuses to update an unknown task"
    );
}

/// Checks the [`DailyPlanRepository`] contract (see [`task_repository_contract`]).
pub fn daily_plan_repository_contract<R: DailyPlanRepository>(
    mut repository: R,
    mut settle: impl FnMut(&mut R),
) {
    assert_eq!(repository.list(), Ok(Vec::new()), "starts empty");

    let owner = UserId::parse("99999999-9999-4999-8999-999999999999").expect("owner");
    let plan = |day| {
        let day = LocalDate::parse(day).expect("day");
        DailyPlan::new(&owner, day, Timestamp::from_millis(1_000))
    };
    let (first, second) = (plan("2027-01-02"), plan("2027-01-03"));
    for plan in [&first, &second] {
        assert_eq!(repository.save(plan.clone()), Ok(plan.clone()));
    }
    settle(&mut repository);
    assert_eq!(repository.list(), Ok(vec![first.clone(), second.clone()]));

    let changed = DailyPlan {
        completed_at: Some(Timestamp::from_millis(2_000)),
        updated_at: Timestamp::from_millis(2_000),
        ..second
    };
    assert_eq!(repository.save(changed.clone()), Ok(changed.clone()));
    settle(&mut repository);
    assert_eq!(repository.list(), Ok(vec![first, changed]));
}

/// Checks the [`ContributionRepository`] contract (see [`task_repository_contract`]).
pub fn contribution_repository_contract<R: ContributionRepository>(
    mut repository: R,
    mut settle: impl FnMut(&mut R),
) {
    assert_eq!(repository.list(), Ok(Vec::new()), "starts empty");

    let task_id = "11111111-1111-4111-8111-111111111111";
    let first = contribution("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa", task_id, 1_000);
    let second = contribution("bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb", task_id, 2_000);
    assert_eq!(repository.insert(first.clone()), Ok(first.clone()));
    assert_eq!(repository.insert(second.clone()), Ok(second.clone()));
    settle(&mut repository);
    assert_eq!(repository.list(), Ok(vec![first.clone(), second.clone()]));

    let mut deleted = first.clone();
    deleted.updated_at = Timestamp::from_millis(3_000);
    deleted.deleted_at = Some(Timestamp::from_millis(3_000));
    assert_eq!(repository.update(deleted.clone()), Ok(deleted.clone()));
    settle(&mut repository);
    assert_eq!(repository.list(), Ok(vec![deleted, second]));

    let unknown = contribution("cccccccc-cccc-4ccc-8ccc-cccccccccccc", task_id, 4_000);
    assert_eq!(
        repository.update(unknown.clone()),
        Err(ContributionRepositoryError::NotFound(unknown.id))
    );
}

mod mock {
    use super::*;
    use crate::repositories::{
        MockContributionRepository, MockDailyPlanRepository, MockTaskRepository,
    };

    #[test]
    fn mock_daily_plan_repository_meets_the_contract() {
        daily_plan_repository_contract(MockDailyPlanRepository::default(), |_| {});
    }

    #[test]
    fn mock_task_repository_meets_the_contract() {
        task_repository_contract(MockTaskRepository::new(), |_| {});
    }

    #[test]
    fn mock_contribution_repository_meets_the_contract() {
        contribution_repository_contract(MockContributionRepository::new(), |_| {});
    }
}

mod browser_storage {
    use super::*;
    use crate::{
        repositories::{StoredContributionRepository, StoredTaskRepository},
        storage::InMemoryStorage,
    };

    #[test]
    fn stored_task_repository_meets_the_contract() {
        task_repository_contract(
            StoredTaskRepository::new(InMemoryStorage::default()),
            |_| {},
        );
    }

    #[test]
    fn stored_contribution_repository_meets_the_contract() {
        contribution_repository_contract(
            StoredContributionRepository::new(InMemoryStorage::default()),
            |_| {},
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod powersync {
    use super::*;
    use crate::{
        models::{LocalDateTime, Reminder, ReminderSubject},
        repositories::{
            load_contributions, load_daily_plans, load_shown_reminders, load_tasks,
            PowerSyncContributionRepository, PowerSyncDailyPlanRepository,
            PowerSyncReminderRepository, PowerSyncTaskRepository, ReminderRepository,
        },
        sync::{write_queue, LocalDatabase, Snapshot, SqlStatement, SqliteTestDatabase},
    };
    use futures::executor::block_on;

    fn owner() -> UserId {
        UserId::parse("99999999-9999-4999-8999-999999999999").expect("owner")
    }

    #[test]
    fn powersync_task_repository_meets_the_contract_on_sqlite() {
        let database = SqliteTestDatabase::open();
        let (writes, mut receiver) = write_queue();
        let snapshot = Snapshot::default();
        let repository = PowerSyncTaskRepository::new(owner(), snapshot.clone(), writes);
        task_repository_contract(repository, |_| {
            block_on(receiver.apply_queued(&database)).expect("writes applied");
            let loaded = block_on(load_tasks(&database)).expect("tasks read");
            assert_eq!(loaded.error, None);
            snapshot.replace(loaded.rows);
        });
    }

    #[test]
    fn powersync_contribution_repository_meets_the_contract_on_sqlite() {
        let database = SqliteTestDatabase::open();
        let (writes, mut receiver) = write_queue();
        let snapshot = Snapshot::default();
        let repository = PowerSyncContributionRepository::new(owner(), snapshot.clone(), writes);
        contribution_repository_contract(repository, |_| {
            block_on(receiver.apply_queued(&database)).expect("writes applied");
            let loaded = block_on(load_contributions(&database)).expect("contributions read");
            assert_eq!(loaded.error, None);
            snapshot.replace(loaded.rows);
        });
    }

    #[test]
    fn powersync_daily_plan_repository_meets_the_contract_on_sqlite() {
        let database = SqliteTestDatabase::open();
        let (writes, mut receiver) = write_queue();
        let snapshot = Snapshot::default();
        let repository = PowerSyncDailyPlanRepository::new(owner(), snapshot.clone(), writes);
        daily_plan_repository_contract(repository, |_| {
            block_on(receiver.apply_queued(&database)).expect("writes applied");
            let loaded = block_on(load_daily_plans(&database)).expect("plans read");
            assert_eq!(loaded.error, None);
            snapshot.replace(loaded.rows);
        });
    }

    #[test]
    fn a_plan_downloaded_meanwhile_is_completed_on_sqlite() {
        let database = SqliteTestDatabase::open();
        let (writes, mut receiver) = write_queue();
        let day = LocalDate::parse("2027-01-04").expect("day");
        let task = |raw| Some(TaskId::parse(raw).expect("id"));
        let (chosen, other) = (
            task("11111111-1111-4111-8111-111111111111"),
            task("22222222-2222-4222-8222-222222222222"),
        );
        let mut save = |plan: &DailyPlan| {
            let mut repository =
                PowerSyncDailyPlanRepository::new(owner(), Snapshot::default(), writes.clone());
            repository.save(plan.clone()).expect("saved");
            block_on(receiver.apply_queued(&database)).expect("writes applied");
            block_on(load_daily_plans(&database)).expect("read").rows
        };
        let downloaded = DailyPlan {
            top_task_id: other,
            completed_at: Some(Timestamp::from_millis(1_500)),
            ..DailyPlan::new(&owner(), day, Timestamp::from_millis(1_000))
        };
        save(&downloaded);

        let decided = DailyPlan {
            top_task_id: chosen.clone(),
            ..DailyPlan::new(&owner(), day, Timestamp::from_millis(2_000))
        };
        let merged = DailyPlan {
            top_task_id: chosen,
            updated_at: Timestamp::from_millis(2_000),
            ..downloaded
        };
        assert_eq!(save(&decided), vec![merged.clone()]);

        let same_choice = DailyPlan {
            updated_at: Timestamp::from_millis(3_000),
            ..decided
        };
        assert_eq!(
            save(&same_choice),
            vec![merged],
            "a row with only a new updated_at would be refused by the backend"
        );
    }

    #[test]
    fn shown_reminders_are_recorded_once_on_sqlite() {
        let database = SqliteTestDatabase::open();
        let (writes, mut receiver) = write_queue();
        let snapshot = Snapshot::default();
        let mut repository = PowerSyncReminderRepository::new(owner(), snapshot.clone(), writes);
        let due_at = LocalDateTime::parse("2027-01-04T18:00").expect("moment");
        let task_id = task("11111111-1111-4111-8111-111111111111", "Une", 1_000).id;
        for subject in [ReminderSubject::Task(task_id), ReminderSubject::Planning] {
            let reminder = Reminder::new(&owner(), subject, due_at);
            assert!(!repository.was_shown(reminder.id));
            for shown_at in [1_000, 2_000] {
                let shown_at = Timestamp::from_millis(shown_at);
                repository.record(&reminder, shown_at).expect("recorded");
                block_on(receiver.apply_queued(&database)).expect("writes applied");
            }
            let loaded = block_on(load_shown_reminders(&database)).expect("reminders read");
            assert_eq!(loaded.error, None);
            snapshot.replace(loaded.rows);
            assert!(repository.was_shown(reminder.id));
        }
        let query = SqlStatement::new(
            "SELECT owner_id, task_id, due_at, shown_at FROM reminders ORDER BY task_id",
            Vec::new(),
        );
        let rows: Vec<serde_json::Value> = block_on(database.query(&query)).expect("read");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["task_id"], serde_json::Value::Null);
        assert_eq!(rows[1]["task_id"], "11111111-1111-4111-8111-111111111111");
        assert_eq!(rows[1]["due_at"], "2027-01-04T18:00");
        assert_eq!(rows[1]["shown_at"], "1970-01-01T00:00:01.000Z");
        assert_eq!(rows[1]["owner_id"], owner().as_str());
    }

    fn stored_task(database: &SqliteTestDatabase) -> serde_json::Value {
        let query = SqlStatement::new("SELECT schedule, priority FROM tasks", Vec::new());
        let mut rows: Vec<serde_json::Value> = block_on(database.query(&query)).expect("read");
        rows.remove(0)
    }

    #[test]
    fn schedules_are_stored_and_read_back() {
        let database = SqliteTestDatabase::open();
        let (writes, mut receiver) = write_queue();
        let mut repository = PowerSyncTaskRepository::new(owner(), Snapshot::default(), writes);
        let mut stored = task("11111111-1111-4111-8111-111111111111", "Une", 1_000);
        stored.schedule = TaskSchedule::parse("at:2027-01-02T14:00").expect("schedule");
        repository.insert(stored.clone()).expect("inserted");
        for schedule in ["at:2027-01-02T14:00", "deadline:2027-01-08", "whenever"] {
            stored.schedule = TaskSchedule::parse(schedule).expect("schedule");
            repository.update(stored.clone()).expect("updated");
            block_on(receiver.apply_queued(&database)).expect("writes applied");
            assert_eq!(stored_task(&database)["schedule"], schedule);
            let loaded = block_on(load_tasks(&database)).expect("read");
            assert_eq!(loaded.rows, vec![stored.clone()]);
        }
    }

    #[test]
    fn priorities_are_stored_and_read_back() {
        let database = SqliteTestDatabase::open();
        let (writes, mut receiver) = write_queue();
        let mut repository = PowerSyncTaskRepository::new(owner(), Snapshot::default(), writes);
        let mut stored = task("11111111-1111-4111-8111-111111111111", "Une", 1_000);
        repository.insert(stored.clone()).expect("inserted");
        for priority in TaskPriority::ALL {
            stored.priority = priority;
            repository.update(stored.clone()).expect("updated");
            block_on(receiver.apply_queued(&database)).expect("writes applied");
            let loaded = block_on(load_tasks(&database)).expect("read");
            assert_eq!(loaded.rows, vec![stored.clone()]);
        }
    }

    #[test]
    fn abandoning_carrying_over_and_marking_to_deepen_are_stored_and_undone() {
        let database = SqliteTestDatabase::open();
        let (writes, mut receiver) = write_queue();
        let mut repository = PowerSyncTaskRepository::new(owner(), Snapshot::default(), writes);
        let mut stored = task("11111111-1111-4111-8111-111111111111", "Une", 1_000);
        repository.insert(stored.clone()).expect("inserted");
        let day = LocalDate::parse("2027-01-04").expect("day");
        stored.triaged_at = Some(Timestamp::from_millis(1_500));
        for (abandoned_at, carried_from) in [
            (Some(Timestamp::from_millis(2_000)), Some(day)),
            (None, None),
        ] {
            stored.abandoned_at = abandoned_at;
            stored.to_deepen_since = abandoned_at;
            stored.carried_from = carried_from;
            repository.update(stored.clone()).expect("updated");
            block_on(receiver.apply_queued(&database)).expect("writes applied");
            let loaded = block_on(load_tasks(&database)).expect("read");
            assert_eq!(loaded.rows, vec![stored.clone()]);
        }
    }

    #[test]
    fn editing_a_row_without_a_schedule_or_priority_does_not_invent_one() {
        let database = SqliteTestDatabase::open();
        database.run(
            "INSERT INTO tasks (id, owner_id, title, status, created_at, updated_at)
             VALUES ('11111111-1111-4111-8111-111111111111', 'o', 'Ancienne', 'todo',
                '2026-01-31T09:30:00Z', '2026-01-31T09:30:00Z');",
        );
        let (writes, mut receiver) = write_queue();
        let snapshot = Snapshot::default();
        snapshot.replace(block_on(load_tasks(&database)).expect("read").rows);
        let mut repository = PowerSyncTaskRepository::new(owner(), snapshot.clone(), writes);

        let mut edited = snapshot.rows().remove(0);
        edited.status = TaskStatus::Doing;
        repository.update(edited.clone()).expect("updated");
        block_on(receiver.apply_queued(&database)).expect("writes applied");
        let untouched = stored_task(&database);
        assert_eq!(untouched["schedule"], serde_json::Value::Null);
        assert_eq!(untouched["priority"], serde_json::Value::Null);

        edited.schedule = TaskSchedule::parse("deadline:2027-01-08").expect("schedule");
        edited.priority = TaskPriority::P1;
        repository.update(edited).expect("updated");
        block_on(receiver.apply_queued(&database)).expect("writes applied");
        let chosen = stored_task(&database);
        assert_eq!(chosen["schedule"], "deadline:2027-01-08");
        assert_eq!(chosen["priority"], "p1");
    }

    #[test]
    fn sync_status_follows_the_upload_queue_and_the_failures() {
        let database = SqliteTestDatabase::open();
        let (writes, mut receiver) = write_queue();
        let mut repository = PowerSyncTaskRepository::new(owner(), Snapshot::default(), writes);
        repository
            .insert(task("11111111-1111-4111-8111-111111111111", "Une", 1_000))
            .expect("inserted");
        repository
            .insert(task("22222222-2222-4222-8222-222222222222", "Deux", 2_000))
            .expect("inserted");
        block_on(receiver.apply_queued(&database)).expect("writes applied");
        let statuses = |database: &SqliteTestDatabase| -> Vec<SyncStatus> {
            block_on(load_tasks(database))
                .expect("read")
                .rows
                .into_iter()
                .map(|task| task.sync_status)
                .collect()
        };
        assert_eq!(
            statuses(&database),
            vec![SyncStatus::Pending, SyncStatus::Pending]
        );

        database.run(
            "DELETE FROM ps_crud;
             INSERT INTO upload_failures (id, table_name, kind, attempts, failed_at)
             VALUES ('22222222-2222-4222-8222-222222222222', 'tasks', 'rejected', 1, '');",
        );
        assert_eq!(
            statuses(&database),
            vec![SyncStatus::Synced, SyncStatus::Failed]
        );
    }

    #[test]
    fn rows_written_by_the_sync_service_are_read_back_and_invalid_ones_reported() {
        let database = SqliteTestDatabase::open();
        database.run(
            "INSERT INTO tasks (id, owner_id, title, description, status, created_at, updated_at, deleted_at)
                VALUES ('11111111-1111-4111-8111-111111111111', 'o', 'Synchronisée',
                NULL, 'doing', '2026-01-31T09:30:00.123456Z', '2026-01-31 09:31:00Z', NULL);
             INSERT INTO tasks (id, owner_id, title, description, status, created_at, updated_at, deleted_at)
                VALUES ('22222222-2222-4222-8222-222222222222', 'o', '   ',
                '', 'todo', '2026-01-31T09:30:00Z', '2026-01-31T09:30:00Z', NULL);
             DELETE FROM ps_crud;",
        );
        let loaded = block_on(load_tasks(&database)).expect("read");
        assert_eq!(loaded.rows.len(), 1);
        let synced = &loaded.rows[0];
        assert_eq!(synced.title.as_str(), "Synchronisée");
        assert_eq!(synced.description.as_str(), "");
        assert_eq!(synced.status, TaskStatus::Doing);
        assert_eq!(
            synced.schedule,
            TaskSchedule::Whenever,
            "a row downloaded before the column existed has no date"
        );
        assert_eq!(synced.priority, TaskPriority::P3, "nor a chosen priority");
        assert_eq!(synced.created_at, Timestamp::from_millis(1_769_851_800_123));
        assert_eq!(synced.sync_status, SyncStatus::Synced);
        assert!(loaded.error.is_some(), "the blank title is reported");
    }
}
