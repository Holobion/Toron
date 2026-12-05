use super::{ContributionContent, ContributionId, TaskId, Timestamp, UpdatedBeforeCreated, UserId};

/// An entry in a task's activity log; `deleted_at` is set once it is soft deleted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contribution {
    pub id: ContributionId,
    pub task_id: TaskId,
    pub owner_id: UserId,
    pub content: ContributionContent,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl Contribution {
    /// Returns whether the contribution has been soft deleted.
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Returns the contribution with `content` replaced and `updated_at` set.
    ///
    /// Returns [`UpdatedBeforeCreated`] when `updated_at` is earlier than `created_at`.
    pub fn with_content(
        mut self,
        content: ContributionContent,
        updated_at: Timestamp,
    ) -> Result<Self, UpdatedBeforeCreated> {
        if updated_at < self.created_at {
            return Err(UpdatedBeforeCreated);
        }
        self.content = content;
        self.updated_at = updated_at;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(raw: &str) -> Timestamp {
        Timestamp::parse(raw).expect("timestamp")
    }

    fn contribution() -> Contribution {
        Contribution {
            id: ContributionId::parse("2b0d4a8e-1f7c-4c55-9a1e-5d8f3c2b7a60").expect("id"),
            task_id: TaskId::parse("6f1c9a5e-7a43-4c1e-9d55-0d3c6f2a8b11").expect("id"),
            owner_id: UserId::parse("0f8e4d2c-3b1a-4e5f-8a7b-9c6d5e4f3a21").expect("id"),
            content: ContributionContent::parse("first").expect("content"),
            created_at: at("2026-01-01T10:00:00Z"),
            updated_at: at("2026-01-01T10:00:00Z"),
            deleted_at: None,
        }
    }

    #[test]
    fn replaces_the_content_and_the_update_time() {
        let changed = contribution()
            .with_content(
                ContributionContent::parse("second").expect("content"),
                at("2026-01-02T10:00:00Z"),
            )
            .expect("valid change");
        assert_eq!(changed.content.as_str(), "second");
        assert_eq!(changed.updated_at, at("2026-01-02T10:00:00Z"));
    }

    #[test]
    fn refuses_an_update_before_creation() {
        assert_eq!(
            contribution().with_content(
                ContributionContent::parse("second").expect("content"),
                at("2025-12-31T10:00:00Z"),
            ),
            Err(UpdatedBeforeCreated)
        );
    }
}
