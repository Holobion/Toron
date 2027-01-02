/// How important a task is, from `P1` (most) to `P5` (least). `P3`, the middle, is the default.
/// The most important priority is the smallest.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum TaskPriority {
    P1,
    P2,
    #[default]
    P3,
    P4,
    P5,
}

impl TaskPriority {
    /// Every priority, from the most to the least important.
    pub const ALL: [Self; 5] = [Self::P1, Self::P2, Self::P3, Self::P4, Self::P5];

    /// Returns the lowercase name stored in the databases and sent to the backend (`p1`, ...).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::P1 => "p1",
            Self::P2 => "p2",
            Self::P3 => "p3",
            Self::P4 => "p4",
            Self::P5 => "p5",
        }
    }

    /// Parses a name written by [`Self::as_str`], or returns `None`.
    pub fn from_name(raw: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|priority| priority.as_str() == raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for priority in TaskPriority::ALL {
            assert_eq!(TaskPriority::from_name(priority.as_str()), Some(priority));
        }
        for raw in ["", "P1", "p0", "p6"] {
            assert_eq!(TaskPriority::from_name(raw), None, "{raw}");
        }
    }

    #[test]
    fn sorts_the_most_important_first() {
        assert!(TaskPriority::ALL.is_sorted());
        assert_eq!(TaskPriority::default(), TaskPriority::P3);
    }
}
