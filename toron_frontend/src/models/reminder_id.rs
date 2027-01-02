use super::{LocalDateTime, ReminderSubject, UserId};
use uuid::Uuid;

/// Identifier of a [`super::Reminder`], derived from its owner, its subject and its moment.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ReminderId(Uuid);

/// The raw value is not a UUID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidReminderId;

impl ReminderId {
    /// Returns the only identifier the reminder of `owner` about `subject` at `due_at` can have,
    /// the one the backend expects: every device recognizes a reminder another one showed.
    pub fn for_moment(owner: &UserId, subject: &ReminderSubject, due_at: LocalDateTime) -> Self {
        let subject = match subject {
            ReminderSubject::Task(id) => id.as_str(),
            ReminderSubject::Planning => "planning",
        };
        let name = format!("reminder:{subject}@{due_at}");
        Self(Uuid::new_v5(&owner.as_uuid(), name.as_bytes()))
    }

    /// Parses an identifier written by its `Display`.
    ///
    /// Returns [`InvalidReminderId`] when `raw` is not a UUID.
    pub fn parse(raw: &str) -> Result<Self, InvalidReminderId> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| InvalidReminderId)
    }
}

impl std::fmt::Display for ReminderId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.hyphenated().fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::TaskId;

    /// The backend derives the same identifiers: both tests use the same examples.
    #[test]
    fn derives_one_reminder_id_per_subject_and_moment() {
        let owner = UserId::parse("6f1c9a5e-7a43-4c1e-9d55-0d3c6f2a8b11").expect("owner");
        let task = TaskId::parse("11111111-1111-4111-8111-111111111111").expect("task");
        let due_at = LocalDateTime::parse("2027-01-03T18:00").expect("moment");
        for (subject, expected) in [
            (
                ReminderSubject::Task(task),
                "ee07d1a2-5983-55d3-bee7-c62248d7b41c",
            ),
            (
                ReminderSubject::Planning,
                "745a9080-196d-5c6b-9d11-f6027eacd5f5",
            ),
        ] {
            let id = ReminderId::for_moment(&owner, &subject, due_at);
            assert_eq!(id.to_string(), expected);
            assert_eq!(ReminderId::parse(expected), Ok(id));
        }
        assert_eq!(ReminderId::parse("reminder"), Err(InvalidReminderId));
    }
}
