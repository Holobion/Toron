/// A requested change to a nullable field.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Change<T> {
    /// The field keeps its stored value.
    #[default]
    Keep,
    /// The field loses its value.
    Clear,
    /// The field takes this value.
    Set(T),
}

impl<T> Change<T> {
    /// Returns the value of the field after the change, given its `stored` value.
    pub fn applied_to(self, stored: Option<T>) -> Option<T> {
        match self {
            Self::Keep => stored,
            Self::Clear => None,
            Self::Set(value) => Some(value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_clears_or_sets_the_value() {
        assert_eq!(Change::Keep.applied_to(Some(1)), Some(1));
        assert_eq!(Change::Clear.applied_to(Some(1)), None);
        assert_eq!(Change::Set(2).applied_to(Some(1)), Some(2));
        assert_eq!(Change::Set(2).applied_to(None), Some(2));
    }
}
