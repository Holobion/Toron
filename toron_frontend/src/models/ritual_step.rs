/// The steps of the daily planning ritual, in order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RitualStep {
    /// Sort the new captures.
    Triage,
    /// Decide on the unfinished tasks of previous days.
    Leftovers,
    /// Add suggested tasks to the day.
    Pick,
    /// Choose the most important task.
    TopTask,
}

/// What is waiting for a decision when a planning starts or moves on.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RitualBacklog {
    pub has_captures: bool,
    pub has_leftovers: bool,
}

impl RitualStep {
    pub const ALL: [Self; 4] = [Self::Triage, Self::Leftovers, Self::Pick, Self::TopTask];

    /// Returns the step a planning starts at, or resumes at when it was left midway: the first one
    /// with something to decide.
    pub fn first(backlog: RitualBacklog) -> Self {
        if backlog.has_captures {
            Self::Triage
        } else {
            Self::after_triage(backlog)
        }
    }

    /// Returns the step that follows, without the leftovers when there is none, or `None` after the
    /// last one.
    pub fn next(self, backlog: RitualBacklog) -> Option<Self> {
        match self {
            Self::Triage => Some(Self::after_triage(backlog)),
            Self::Leftovers => Some(Self::Pick),
            Self::Pick => Some(Self::TopTask),
            Self::TopTask => None,
        }
    }

    fn after_triage(backlog: RitualBacklog) -> Self {
        if backlog.has_leftovers {
            Self::Leftovers
        } else {
            Self::Pick
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: RitualBacklog = RitualBacklog {
        has_captures: false,
        has_leftovers: false,
    };
    const LEFTOVERS: RitualBacklog = RitualBacklog {
        has_captures: false,
        has_leftovers: true,
    };

    #[test]
    fn starts_where_something_waits() {
        let captures = RitualBacklog {
            has_captures: true,
            has_leftovers: true,
        };
        assert_eq!(RitualStep::first(captures), RitualStep::Triage);
        assert_eq!(RitualStep::first(LEFTOVERS), RitualStep::Leftovers);
        assert_eq!(RitualStep::first(EMPTY), RitualStep::Pick);
    }

    #[test]
    fn goes_through_the_steps_and_skips_absent_leftovers() {
        assert_eq!(RitualStep::Triage.next(EMPTY), Some(RitualStep::Pick));
        let mut steps = vec![RitualStep::Triage];
        while let Some(next) = steps.last().and_then(|step| step.next(LEFTOVERS)) {
            steps.push(next);
        }
        assert_eq!(steps, RitualStep::ALL);
    }
}
