use toron_backend::{
    domain::{
        ContributionContent, ContributionId, TaskDescription, TaskId, TaskStatus, TaskTitle,
        Timestamp, UserId,
    },
    services::{ContributionDraft, TaskDraft},
};
use uuid::Uuid;

pub const CREATED: &str = "2026-01-01T10:00:00Z";
pub const UPDATED: &str = "2026-01-02T10:00:00Z";
pub const NOW: &str = "2026-02-01T08:00:00Z";

pub fn at(raw: &str) -> Timestamp {
    Timestamp::parse(raw).expect("timestamp")
}

pub fn new_user_id() -> UserId {
    UserId::from_uuid(Uuid::new_v4()).expect("user id")
}

pub fn new_task_id() -> TaskId {
    TaskId::from_uuid(Uuid::new_v4()).expect("task id")
}

pub fn new_contribution_id() -> ContributionId {
    ContributionId::from_uuid(Uuid::new_v4()).expect("contribution id")
}

pub fn task_draft(title: &str) -> TaskDraft {
    TaskDraft {
        title: TaskTitle::parse(title).expect("title"),
        description: TaskDescription::default(),
        status: TaskStatus::Backlog,
        schedule: None,
        priority: None,
        abandoned_at: None,
        carried_from: None,
        triaged_at: None,
        to_deepen_since: None,
        created_at: at(CREATED),
        updated_at: at(CREATED),
    }
}

pub fn contribution_draft(task_id: TaskId, content: &str) -> ContributionDraft {
    ContributionDraft {
        task_id,
        content: ContributionContent::parse(content).expect("content"),
        created_at: at(CREATED),
        updated_at: at(CREATED),
    }
}
