//! Write use cases against the in-memory store.

mod support;

use std::sync::Arc;

use support::fixtures::*;
use toron_backend::{
    domain::{ContributionContent, TaskChanges, TaskStatus, TaskTitle},
    repositories::{ContributionRepository, TaskRepository, memory::MemoryStore},
    services::{ContributionService, Entity, FixedClock, ServiceError, TaskService},
};

struct Fixture {
    store: Arc<MemoryStore>,
    tasks: TaskService,
    contributions: ContributionService,
}

fn fixture() -> Fixture {
    let store = Arc::new(MemoryStore::default());
    let clock = Arc::new(FixedClock(at(NOW)));
    Fixture {
        tasks: TaskService::new(store.clone(), clock.clone()),
        contributions: ContributionService::new(store.clone(), store.clone(), clock),
        store,
    }
}

fn field_of(error: ServiceError) -> &'static str {
    match error {
        ServiceError::Validation(fields) => fields[0].field,
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[tokio::test]
async fn put_creates_a_task_of_the_caller() {
    let fixture = fixture();
    let (owner, id) = (new_user_id(), new_task_id());

    let task = fixture
        .tasks
        .put(owner, id, task_draft("Write"))
        .await
        .expect("created");

    assert_eq!(task.title.as_str(), "Write");
    assert_eq!(task.owner_id, owner);
    assert_eq!(
        TaskRepository::find(&*fixture.store, id)
            .await
            .expect("find"),
        Some(task)
    );
}

#[tokio::test]
async fn put_replaces_a_task_but_keeps_its_creation_time() {
    let fixture = fixture();
    let (owner, id) = (new_user_id(), new_task_id());
    fixture
        .tasks
        .put(owner, id, task_draft("Write"))
        .await
        .expect("created");

    let mut draft = task_draft("Rewrite");
    draft.created_at = at("2025-06-01T00:00:00Z");
    draft.updated_at = at(UPDATED);
    let task = fixture.tasks.put(owner, id, draft).await.expect("replaced");

    assert_eq!(task.title.as_str(), "Rewrite");
    assert_eq!(task.created_at, at(CREATED));
    assert_eq!(task.updated_at, at(UPDATED));
}

#[tokio::test]
async fn put_refuses_another_owner_or_a_deleted_task() {
    let fixture = fixture();
    let id = new_task_id();
    fixture
        .tasks
        .put(new_user_id(), id, task_draft("Mine"))
        .await
        .expect("created");

    let foreign = fixture
        .tasks
        .put(new_user_id(), id, task_draft("Theirs"))
        .await;
    assert!(matches!(foreign, Err(ServiceError::Conflict(Entity::Task))));

    let (owner, deleted_id) = (new_user_id(), new_task_id());
    fixture
        .tasks
        .put(owner, deleted_id, task_draft("Gone"))
        .await
        .expect("created");
    fixture
        .tasks
        .delete(owner, deleted_id)
        .await
        .expect("deleted");
    let revived = fixture
        .tasks
        .put(owner, deleted_id, task_draft("Back"))
        .await;
    assert!(matches!(revived, Err(ServiceError::Conflict(Entity::Task))));
}

#[tokio::test]
async fn put_refuses_an_update_before_creation() {
    let fixture = fixture();
    let mut draft = task_draft("Write");
    draft.updated_at = at("2025-01-01T00:00:00Z");

    let error = fixture
        .tasks
        .put(new_user_id(), new_task_id(), draft)
        .await
        .expect_err("invalid");
    assert_eq!(field_of(error), "updated_at");
}

#[tokio::test]
async fn patch_changes_only_the_given_fields() {
    let fixture = fixture();
    let (owner, id) = (new_user_id(), new_task_id());
    fixture
        .tasks
        .put(owner, id, task_draft("Write"))
        .await
        .expect("created");

    let changes = TaskChanges {
        status: Some(TaskStatus::Doing),
        ..TaskChanges::default()
    };
    let task = fixture
        .tasks
        .patch(owner, id, changes, None)
        .await
        .expect("patched");

    assert_eq!(task.status, TaskStatus::Doing);
    assert_eq!(task.title.as_str(), "Write");
    assert_eq!(task.updated_at, at(NOW));
}

#[tokio::test]
async fn patch_refuses_empty_changes_and_unknown_or_foreign_tasks() {
    let fixture = fixture();
    let (owner, id) = (new_user_id(), new_task_id());
    fixture
        .tasks
        .put(owner, id, task_draft("Write"))
        .await
        .expect("created");

    let empty = fixture
        .tasks
        .patch(owner, id, TaskChanges::default(), None)
        .await;
    assert_eq!(field_of(empty.expect_err("invalid")), "body");

    let changes = TaskChanges {
        title: Some(TaskTitle::parse("x").expect("title")),
        ..TaskChanges::default()
    };
    let unknown = fixture
        .tasks
        .patch(owner, new_task_id(), changes.clone(), None)
        .await;
    assert!(matches!(unknown, Err(ServiceError::NotFound(Entity::Task))));
    let foreign = fixture.tasks.patch(new_user_id(), id, changes, None).await;
    assert!(matches!(foreign, Err(ServiceError::NotFound(Entity::Task))));
}

#[tokio::test]
async fn delete_marks_the_task_and_its_contributions_and_is_idempotent() {
    let fixture = fixture();
    let (owner, task_id, contribution_id) = (new_user_id(), new_task_id(), new_contribution_id());
    fixture
        .tasks
        .put(owner, task_id, task_draft("Write"))
        .await
        .expect("task");
    fixture
        .contributions
        .put(
            owner,
            contribution_id,
            contribution_draft(task_id, "Started"),
        )
        .await
        .expect("contribution");

    let foreign = fixture.tasks.delete(new_user_id(), task_id).await;
    assert!(matches!(foreign, Err(ServiceError::NotFound(Entity::Task))));
    fixture.tasks.delete(owner, task_id).await.expect("deleted");
    fixture
        .tasks
        .delete(owner, task_id)
        .await
        .expect("deleted again");

    let task = TaskRepository::find(&*fixture.store, task_id)
        .await
        .expect("find");
    assert_eq!(task.and_then(|task| task.deleted_at), Some(at(NOW)));
    let contribution = ContributionRepository::find(&*fixture.store, contribution_id)
        .await
        .expect("find");
    assert_eq!(contribution.and_then(|c| c.deleted_at), Some(at(NOW)));

    let unknown = fixture.tasks.delete(owner, new_task_id()).await;
    assert!(matches!(unknown, Err(ServiceError::NotFound(Entity::Task))));
}

#[tokio::test]
async fn contribution_needs_an_active_task_of_the_same_owner() {
    let fixture = fixture();
    let (owner, task_id) = (new_user_id(), new_task_id());
    fixture
        .tasks
        .put(owner, task_id, task_draft("Write"))
        .await
        .expect("task");

    let foreign = fixture
        .contributions
        .put(
            new_user_id(),
            new_contribution_id(),
            contribution_draft(task_id, "Hi"),
        )
        .await;
    assert_eq!(field_of(foreign.expect_err("invalid")), "task_id");

    let unknown = fixture
        .contributions
        .put(
            owner,
            new_contribution_id(),
            contribution_draft(new_task_id(), "Hi"),
        )
        .await;
    assert_eq!(field_of(unknown.expect_err("invalid")), "task_id");
}

#[tokio::test]
async fn contribution_cannot_move_to_another_task() {
    let fixture = fixture();
    let (owner, first, second, id) = (
        new_user_id(),
        new_task_id(),
        new_task_id(),
        new_contribution_id(),
    );
    fixture
        .tasks
        .put(owner, first, task_draft("First"))
        .await
        .expect("task");
    fixture
        .tasks
        .put(owner, second, task_draft("Second"))
        .await
        .expect("task");
    fixture
        .contributions
        .put(owner, id, contribution_draft(first, "Note"))
        .await
        .expect("created");

    let moved = fixture
        .contributions
        .put(owner, id, contribution_draft(second, "Note"))
        .await;
    assert!(matches!(
        moved,
        Err(ServiceError::Conflict(Entity::Contribution))
    ));
}

#[tokio::test]
async fn contribution_patch_and_delete() {
    let fixture = fixture();
    let (owner, task_id, id) = (new_user_id(), new_task_id(), new_contribution_id());
    fixture
        .tasks
        .put(owner, task_id, task_draft("Write"))
        .await
        .expect("task");
    fixture
        .contributions
        .put(owner, id, contribution_draft(task_id, "Draft"))
        .await
        .expect("created");

    let content = ContributionContent::parse("Final").expect("content");
    let patched = fixture
        .contributions
        .patch(owner, id, content, Some(at(UPDATED)))
        .await
        .expect("patched");
    assert_eq!(patched.content.as_str(), "Final");
    assert_eq!(patched.updated_at, at(UPDATED));

    let foreign = fixture.contributions.delete(new_user_id(), id).await;
    assert!(matches!(
        foreign,
        Err(ServiceError::NotFound(Entity::Contribution))
    ));
    fixture
        .contributions
        .delete(owner, id)
        .await
        .expect("deleted");
    let content = ContributionContent::parse("Again").expect("content");
    let after_delete = fixture.contributions.patch(owner, id, content, None).await;
    assert!(matches!(
        after_delete,
        Err(ServiceError::NotFound(Entity::Contribution))
    ));
}
