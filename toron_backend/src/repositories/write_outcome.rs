/// Result of a guarded write: whether the row was written or the guard refused it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WriteOutcome {
    Applied,
    Skipped,
}
