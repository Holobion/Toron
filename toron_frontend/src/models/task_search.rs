use super::{excerpt::Excerpt, folded_text::FoldedText, Contribution, Task, TaskId};
use std::{cmp::Reverse, collections::HashMap};

/// What the user looks for: words or parts of words, all of them required, in any order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchQuery {
    terms: Vec<FoldedText>,
}

impl SearchQuery {
    /// Reads what the user typed as plain text: nothing in it is an operator.
    ///
    /// Returns `None` when it is blank.
    pub fn parse(typed: &str) -> Option<Self> {
        let terms: Vec<FoldedText> = typed.split_whitespace().map(FoldedText::of).collect();
        (!terms.is_empty()).then_some(Self { terms })
    }
}

/// A task that contains everything the user looks for.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskMatch {
    pub task: Task,
    /// Where a term that is not in the title was found: in the description or an activity entry.
    pub excerpt: Option<Excerpt>,
}

/// The tasks found, each list in display order: those whose title says it all first, then the
/// latest changed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchResults {
    /// The tasks still to be done.
    pub open: Vec<TaskMatch>,
    /// The finished and abandoned tasks.
    pub closed: Vec<TaskMatch>,
}

impl SearchResults {
    /// Returns how many tasks were found.
    pub fn count(&self) -> usize {
        self.open.len() + self.closed.len()
    }

    /// Keeps the first `limit` results.
    pub fn truncated(mut self, limit: usize) -> Self {
        self.open.truncate(limit);
        self.closed.truncate(limit - self.open.len());
        self
    }
}

/// A text of a task, as written and as compared.
#[derive(Clone, Debug, PartialEq)]
struct SearchableText {
    original: String,
    folded: FoldedText,
}

impl SearchableText {
    fn of(original: &str) -> Self {
        Self {
            original: original.to_owned(),
            folded: FoldedText::of(original),
        }
    }
}

/// A task with its texts ready to be searched.
#[derive(Clone, Debug, PartialEq)]
struct IndexedTask {
    task: Task,
    title: FoldedText,
    /// The description, then the activity entries.
    details: Vec<SearchableText>,
}

impl IndexedTask {
    fn find(&self, query: &SearchQuery) -> Option<TaskMatch> {
        let is_found = query.terms.iter().all(|term| {
            self.title.contains(term) || self.details.iter().any(|text| text.folded.contains(term))
        });
        is_found.then(|| TaskMatch {
            task: self.task.clone(),
            excerpt: self.excerpt(query),
        })
    }

    fn excerpt(&self, query: &SearchQuery) -> Option<Excerpt> {
        let term = query.terms.iter().find(|term| !self.title.contains(term))?;
        let text = self
            .details
            .iter()
            .find(|text| text.folded.contains(term))?;
        Excerpt::around(&text.original, term)
    }
}

/// The texts of every task, prepared once so that each key pressed only compares them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchIndex {
    tasks: Vec<IndexedTask>,
}

impl SearchIndex {
    /// Prepares `tasks` with their activity `entries`. An entry of a task that is not in `tasks` is
    /// left out.
    pub fn of(tasks: Vec<Task>, entries: &[Contribution]) -> Self {
        let mut entries_by_task: HashMap<&TaskId, Vec<&Contribution>> = HashMap::new();
        for entry in entries {
            entries_by_task
                .entry(&entry.task_id)
                .or_default()
                .push(entry);
        }
        let tasks = tasks
            .into_iter()
            .map(|task| {
                let entries = entries_by_task.remove(&task.id).unwrap_or_default();
                let details = std::iter::once(task.description.as_str())
                    .chain(entries.into_iter().map(|entry| entry.content.as_str()))
                    .map(SearchableText::of)
                    .collect();
                IndexedTask {
                    title: FoldedText::of(task.title.as_str()),
                    details,
                    task,
                }
            })
            .collect();
        Self { tasks }
    }

    /// Returns the tasks that contain every term of `query` in their title, description or
    /// activity.
    pub fn search(&self, query: &SearchQuery) -> SearchResults {
        let mut found: Vec<TaskMatch> = self
            .tasks
            .iter()
            .filter_map(|task| task.find(query))
            .collect();
        found.sort_by_key(|found| (found.excerpt.is_some(), Reverse(found.task.updated_at)));
        let (open, closed) = found.into_iter().partition(|found| found.task.is_open());
        SearchResults { open, closed }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        test_task, ContributionContent, ContributionId, SyncStatus, TaskDescription, TaskStatus,
        TaskTitle, Timestamp,
    };

    fn task(id: &str, title: &str, description: &str) -> Task {
        Task {
            title: TaskTitle::parse(title).expect("title"),
            description: TaskDescription::parse(description).expect("description"),
            ..test_task(id)
        }
    }

    fn entry(task_id: &str, content: &str) -> Contribution {
        Contribution {
            id: ContributionId::parse(content).expect("id"),
            task_id: TaskId::parse(task_id).expect("task id"),
            content: ContributionContent::parse(content).expect("content"),
            created_at: Timestamp::from_millis(1),
            updated_at: Timestamp::from_millis(1),
            deleted_at: None,
            sync_status: SyncStatus::Synced,
        }
    }

    fn search(index: &SearchIndex, typed: &str) -> SearchResults {
        index.search(&SearchQuery::parse(typed).expect("query"))
    }

    fn ids(found: &[TaskMatch]) -> Vec<&str> {
        found.iter().map(|found| found.task.id.as_str()).collect()
    }

    fn sample() -> SearchIndex {
        SearchIndex::of(
            vec![
                task("hotel", "Réserver l’hôtel", "À Évian, 2 nuits"),
                task("eggs", "Acheter des œufs", "100 % bio"),
                task("code", "Apprendre le C++", ""),
            ],
            &[
                entry("hotel", "Appelé la réception : rappeler mardi"),
                entry("gone", "Entrée d'une tâche supprimée"),
            ],
        )
    }

    #[test]
    fn searches_titles_descriptions_and_entries() {
        let index = sample();
        for (typed, expected) in [
            ("HOTEL", vec!["hotel"]),
            ("l'hôtel", vec!["hotel"]),
            ("evian", vec!["hotel"]),
            ("reception", vec!["hotel"]),
            ("oeuf", vec!["eggs"]),
            ("  mardi   reserver ", vec!["hotel"]),
            ("mardi oeuf", vec![]),
            ("supprimee", vec![]),
        ] {
            assert_eq!(ids(&search(&index, typed).open), expected, "{typed}");
        }
    }

    #[test]
    fn what_is_typed_is_never_a_syntax() {
        let index = sample();
        for (typed, expected) in [
            ("%", vec!["eggs"]),
            ("c++", vec!["code"]),
            ("*", vec![]),
            ("_", vec![]),
            ("\"hotel", vec![]),
            ("hotel OR oeufs", vec![]),
            ("title:hotel", vec![]),
        ] {
            assert_eq!(ids(&search(&index, typed).open), expected, "{typed}");
        }
        assert_eq!(SearchQuery::parse(" \t"), None);
    }

    #[test]
    fn says_where_a_term_outside_the_title_was_found() {
        let index = sample();
        assert_eq!(search(&index, "hotel").open[0].excerpt, None);
        let results = search(&index, "hotel reception");
        let excerpt = results.open[0].excerpt.as_ref().expect("excerpt");
        assert_eq!(excerpt.before, "Appelé la ");
        assert_eq!(excerpt.found, "réception");
    }

    #[test]
    fn titles_come_first_and_closed_tasks_apart() {
        let changed = |id: &str, title: &str, description: &str, at| Task {
            updated_at: Timestamp::from_millis(at),
            ..task(id, title, description)
        };
        let index = SearchIndex::of(
            vec![
                changed("in text", "Autre", "devis", 9),
                changed("old title", "Devis", "", 1),
                changed("new title", "Devis", "", 5),
                Task {
                    status: TaskStatus::Done,
                    ..changed("done", "Devis", "", 2)
                },
                Task {
                    abandoned_at: Some(Timestamp::from_millis(3)),
                    ..changed("abandoned", "Devis", "", 3)
                },
            ],
            &[],
        );
        let results = search(&index, "devis");
        assert_eq!(ids(&results.open), ["new title", "old title", "in text"]);
        assert_eq!(ids(&results.closed), ["abandoned", "done"]);
        assert_eq!(results.count(), 5);
        let first = results.truncated(4);
        assert_eq!((first.open.len(), first.closed.len()), (3, 1));
        assert_eq!(first.truncated(2).count(), 2);
    }
}
