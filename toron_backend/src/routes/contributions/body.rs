use serde::{Deserialize, Serialize};

use crate::{
    domain::{Contribution, ContributionContent, TaskId, Timestamp, UserId},
    routes::fields::FieldErrors,
    services::{ContributionDraft, FieldError},
};

/// Body of `PUT /api/contributions/{id}`: the complete contribution. Every field is checked,
/// and all invalid fields are reported together; `owner_id`, when sent, must be the signed-in
/// user.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutContributionRequest {
    task_id: Option<String>,
    owner_id: Option<String>,
    content: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

/// Body of `PATCH /api/contributions/{id}`: the new content, and optionally when it changed.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchContributionRequest {
    content: Option<String>,
    updated_at: Option<String>,
}

/// A contribution as returned by the API.
#[derive(Debug, Serialize)]
pub struct ContributionResponse {
    id: String,
    task_id: String,
    owner_id: String,
    content: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl PutContributionRequest {
    /// Validates every field of the body, for a contribution of `owner`.
    ///
    /// Returns every invalid field.
    pub fn into_draft(self, owner: UserId) -> Result<ContributionDraft, Vec<FieldError>> {
        let body = self;
        let mut errors = FieldErrors::default();
        let task_id = errors.required("task_id", body.task_id.as_deref(), TaskId::parse);
        errors.owner(body.owner_id.as_deref(), owner);
        let content = errors.required(
            "content",
            body.content.as_deref(),
            ContributionContent::parse,
        );
        let created_at =
            errors.required("created_at", body.created_at.as_deref(), Timestamp::parse);
        let updated_at =
            errors.required("updated_at", body.updated_at.as_deref(), Timestamp::parse);
        let draft = (|| {
            Some(ContributionDraft {
                task_id: task_id?,
                content: content?,
                created_at: created_at?,
                updated_at: updated_at?,
            })
        })();
        errors.finish(draft)
    }
}

impl PatchContributionRequest {
    /// Validates the body into the new content and the optional update time.
    ///
    /// Returns every invalid field.
    pub fn into_change(self) -> Result<(ContributionContent, Option<Timestamp>), Vec<FieldError>> {
        let mut errors = FieldErrors::default();
        let content = errors.required(
            "content",
            self.content.as_deref(),
            ContributionContent::parse,
        );
        let updated_at =
            errors.optional("updated_at", self.updated_at.as_deref(), Timestamp::parse);
        errors.finish(content.map(|content| (content, updated_at)))
    }
}

impl From<Contribution> for ContributionResponse {
    fn from(contribution: Contribution) -> Self {
        Self {
            id: contribution.id.to_string(),
            task_id: contribution.task_id.to_string(),
            owner_id: contribution.owner_id.to_string(),
            content: contribution.content.as_str().to_owned(),
            created_at: contribution.created_at.to_string(),
            updated_at: contribution.updated_at.to_string(),
            deleted_at: contribution.deleted_at.map(|at| at.to_string()),
        }
    }
}
