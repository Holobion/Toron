use serde::{Deserialize, Serialize};

use crate::{
    domain::{LocalDate, Task, TaskChanges, TaskDescription, TaskTitle, Timestamp, UserId},
    routes::fields::{FieldErrors, NullableField, present},
    services::{FieldError, TaskDraft},
};

/// Body of `PUT /api/tasks/{id}`: the complete task. Every field is checked, and all invalid
/// fields are reported together; `description` may be omitted (no description), and
/// `owner_id`, when sent, must be the signed-in user. Clients older than `schedule`, `priority`,
/// `abandoned_at`, `carried_from`, `triaged_at` and `to_deepen_since` do not send them: see
/// [`TaskDraft`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutTaskRequest {
    owner_id: Option<String>,
    title: Option<String>,
    description: Option<String>,
    status: Option<String>,
    schedule: Option<String>,
    priority: Option<String>,
    abandoned_at: Option<String>,
    carried_from: Option<String>,
    triaged_at: Option<String>,
    to_deepen_since: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

/// Body of `PATCH /api/tasks/{id}`: the fields to change, and optionally when they changed.
/// `"abandoned_at": null` resumes an abandoned task, `"carried_from": null` forgets that the task
/// was carried over, and `"to_deepen_since": null` removes that mark.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchTaskRequest {
    title: Option<String>,
    description: Option<String>,
    status: Option<String>,
    schedule: Option<String>,
    priority: Option<String>,
    #[serde(default, deserialize_with = "present")]
    abandoned_at: NullableField,
    #[serde(default, deserialize_with = "present")]
    carried_from: NullableField,
    triaged_at: Option<String>,
    #[serde(default, deserialize_with = "present")]
    to_deepen_since: NullableField,
    updated_at: Option<String>,
}

/// A task as returned by the API.
#[derive(Debug, Serialize)]
pub struct TaskResponse {
    id: String,
    owner_id: String,
    title: String,
    description: String,
    status: &'static str,
    schedule: String,
    priority: &'static str,
    abandoned_at: Option<String>,
    carried_from: Option<String>,
    triaged_at: Option<String>,
    to_deepen_since: Option<String>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl PutTaskRequest {
    /// Validates every field of the body, for a task of `owner`.
    ///
    /// Returns every invalid field.
    pub fn into_draft(self, owner: UserId) -> Result<TaskDraft, Vec<FieldError>> {
        let body = self;
        let mut errors = FieldErrors::default();
        errors.owner(body.owner_id.as_deref(), owner);
        let title = errors.required("title", body.title.as_deref(), TaskTitle::parse);
        let description = errors.optional(
            "description",
            body.description.as_deref(),
            TaskDescription::parse,
        );
        let status = errors.required("status", body.status.as_deref(), str::parse);
        let schedule = errors.optional("schedule", body.schedule.as_deref(), str::parse);
        let priority = errors.optional("priority", body.priority.as_deref(), str::parse);
        let abandoned_at = errors.optional(
            "abandoned_at",
            body.abandoned_at.as_deref(),
            Timestamp::parse,
        );
        let carried_from = errors.optional(
            "carried_from",
            body.carried_from.as_deref(),
            LocalDate::parse,
        );
        let triaged_at =
            errors.optional("triaged_at", body.triaged_at.as_deref(), Timestamp::parse);
        let to_deepen_since = errors.optional(
            "to_deepen_since",
            body.to_deepen_since.as_deref(),
            Timestamp::parse,
        );
        let created_at =
            errors.required("created_at", body.created_at.as_deref(), Timestamp::parse);
        let updated_at =
            errors.required("updated_at", body.updated_at.as_deref(), Timestamp::parse);
        let draft = (|| {
            Some(TaskDraft {
                title: title?,
                description: description.unwrap_or_default(),
                status: status?,
                schedule,
                priority,
                abandoned_at,
                carried_from,
                triaged_at,
                to_deepen_since,
                created_at: created_at?,
                updated_at: updated_at?,
            })
        })();
        errors.finish(draft)
    }
}

impl PatchTaskRequest {
    /// Validates the body into the changes and the optional update time.
    ///
    /// Returns every invalid field.
    pub fn into_changes(self) -> Result<(TaskChanges, Option<Timestamp>), Vec<FieldError>> {
        let mut errors = FieldErrors::default();
        let changes = TaskChanges {
            title: errors.optional("title", self.title.as_deref(), TaskTitle::parse),
            description: errors.optional(
                "description",
                self.description.as_deref(),
                TaskDescription::parse,
            ),
            status: errors.optional("status", self.status.as_deref(), str::parse),
            schedule: errors.optional("schedule", self.schedule.as_deref(), str::parse),
            priority: errors.optional("priority", self.priority.as_deref(), str::parse),
            abandoned_at: errors.change("abandoned_at", &self.abandoned_at, Timestamp::parse),
            carried_from: errors.change("carried_from", &self.carried_from, LocalDate::parse),
            triaged_at: errors.optional("triaged_at", self.triaged_at.as_deref(), Timestamp::parse),
            to_deepen_since: errors.change(
                "to_deepen_since",
                &self.to_deepen_since,
                Timestamp::parse,
            ),
        };
        let updated_at =
            errors.optional("updated_at", self.updated_at.as_deref(), Timestamp::parse);
        errors.finish(Some((changes, updated_at)))
    }
}

impl From<Task> for TaskResponse {
    fn from(task: Task) -> Self {
        Self {
            id: task.id.to_string(),
            owner_id: task.owner_id.to_string(),
            title: task.title.as_str().to_owned(),
            description: task.description.as_str().to_owned(),
            status: task.status.as_str(),
            schedule: task.schedule.to_string(),
            priority: task.priority.as_str(),
            abandoned_at: task.abandoned_at.map(|at| at.to_string()),
            carried_from: task.carried_from.map(|day| day.to_string()),
            triaged_at: task.triaged_at.map(|at| at.to_string()),
            to_deepen_since: task.to_deepen_since.map(|at| at.to_string()),
            created_at: task.created_at.to_string(),
            updated_at: task.updated_at.to_string(),
            deleted_at: task.deleted_at.map(|at| at.to_string()),
        }
    }
}
