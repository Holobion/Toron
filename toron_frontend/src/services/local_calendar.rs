use crate::models::LocalDate;

/// Returns the current day in the time zone of the device.
#[cfg(target_arch = "wasm32")]
pub fn today() -> LocalDate {
    let now = js_sys::Date::new_0();
    LocalDate::new(now.get_full_year(), now.get_month() + 1, now.get_date())
        .unwrap_or(LocalDate::EPOCH)
}

/// Returns the current day in UTC: native builds do not read the time zone of the device yet.
#[cfg(not(target_arch = "wasm32"))]
pub fn today() -> LocalDate {
    use super::{Clock, SystemClock};
    let now = SystemClock.now().to_rfc3339();
    now.get(..10)
        .and_then(|date| LocalDate::parse(date).ok())
        .unwrap_or(LocalDate::EPOCH)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn reads_the_current_day() {
        assert!(today() > LocalDate::parse("2026-01-01").expect("date"));
    }
}
