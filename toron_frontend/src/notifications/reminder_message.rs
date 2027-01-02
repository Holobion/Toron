use crate::{
    components::labels::{planning_reminder_label, task_reminder_label},
    models::{undated_count, Reminder, ReminderSubject, Task},
};

/// The text of the notification of a [`Reminder`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReminderMessage {
    /// Notifications with the same tag replace each other in a browser.
    pub tag: String,
    pub title: String,
    pub body: String,
}

impl ReminderMessage {
    /// Writes the notification of `reminder` for a user having `tasks`.
    ///
    /// Returns `None` when the task it is about is not one of them any more.
    pub fn of(reminder: &Reminder, tasks: &[Task]) -> Option<Self> {
        let (title, body) = match &reminder.subject {
            ReminderSubject::Task(id) => (
                tasks
                    .iter()
                    .find(|task| &task.id == id)?
                    .title
                    .as_str()
                    .to_owned(),
                task_reminder_label(reminder.due_at.time),
            ),
            ReminderSubject::Planning => (
                "Prépare ta journée de demain".to_owned(),
                planning_reminder_label(undated_count(tasks)),
            ),
        };
        Some(Self {
            tag: reminder.id.to_string(),
            title,
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{test_task, LocalDateTime, UserId};

    fn reminder(subject: ReminderSubject) -> Reminder {
        let owner = UserId::parse("99999999-9999-4999-8999-999999999999").expect("owner");
        let due_at = LocalDateTime::parse("2027-01-04T18:00").expect("moment");
        Reminder::new(&owner, subject, due_at)
    }

    #[test]
    fn a_task_reminder_shows_the_title_and_the_time() {
        let task = test_task("t");
        let reminder = reminder(ReminderSubject::Task(task.id.clone()));
        let message = ReminderMessage::of(&reminder, std::slice::from_ref(&task)).expect("message");
        assert_eq!(message.tag, reminder.id.to_string());
        assert_eq!(message.title, task.title.as_str().to_owned());
        assert_eq!(message.body, "Prévue à 18:00.");
        assert_eq!(ReminderMessage::of(&reminder, &[]), None);
    }

    #[test]
    fn the_planning_reminder_counts_the_tasks_without_a_date() {
        let reminder = reminder(ReminderSubject::Planning);
        let message = ReminderMessage::of(&reminder, &[test_task("t")]).expect("message");
        assert_eq!(message.title, "Prépare ta journée de demain");
        assert_eq!(
            message.body,
            "1 tâche sans date attend un jour. Quelques clics suffisent."
        );
    }
}
