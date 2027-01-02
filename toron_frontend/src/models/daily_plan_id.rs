use super::{LocalDate, UserId};
use uuid::Uuid;

/// Identifier of a [`super::DailyPlan`], derived from its owner and its day.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DailyPlanId(Uuid);

/// The raw value is not a UUID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidDailyPlanId;

impl DailyPlanId {
    /// Returns the only identifier the plan of `owner` for `day` can have, the one the backend
    /// expects: devices creating it separately create the same record.
    pub fn for_day(owner: &UserId, day: LocalDate) -> Self {
        let name = format!("daily-plan:{day}");
        Self(Uuid::new_v5(&owner.as_uuid(), name.as_bytes()))
    }

    /// Parses an identifier written by its `Display`.
    ///
    /// Returns [`InvalidDailyPlanId`] when `raw` is not a UUID.
    pub fn parse(raw: &str) -> Result<Self, InvalidDailyPlanId> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| InvalidDailyPlanId)
    }
}

impl std::fmt::Display for DailyPlanId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.hyphenated().fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The backend derives the same identifier: both tests use the same example.
    #[test]
    fn derives_one_plan_id_per_owner_and_day() {
        let owner = UserId::parse("6f1c9a5e-7a43-4c1e-9d55-0d3c6f2a8b11").expect("owner");
        let day = LocalDate::parse("2027-01-03").expect("day");
        let id = DailyPlanId::for_day(&owner, day);
        assert_eq!(id.to_string(), "fc841d9d-57dc-588f-8723-19c2a78f6e11");
        assert_eq!(DailyPlanId::parse(&id.to_string()), Ok(id));
        assert_eq!(DailyPlanId::parse("plan-1"), Err(InvalidDailyPlanId));
    }
}
