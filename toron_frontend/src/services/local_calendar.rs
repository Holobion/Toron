use crate::models::{LocalDate, LocalDateTime, TimeOfDay};

/// Returns the current date and time in the time zone of the device.
#[cfg(target_arch = "wasm32")]
pub fn local_now() -> LocalDateTime {
    let now = js_sys::Date::new_0();
    parse_or_epoch(&format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        now.get_full_year(),
        now.get_month() + 1,
        now.get_date(),
        now.get_hours(),
        now.get_minutes()
    ))
}

/// Returns the current date and time in UTC: native builds do not read the time zone of the
/// device yet.
#[cfg(not(target_arch = "wasm32"))]
pub fn local_now() -> LocalDateTime {
    use super::{Clock, SystemClock};
    let now = SystemClock.now().to_rfc3339();
    parse_or_epoch(now.get(..16).unwrap_or_default())
}

fn parse_or_epoch(raw: &str) -> LocalDateTime {
    LocalDateTime::parse(raw).unwrap_or(LocalDate::EPOCH.at(TimeOfDay::MIDNIGHT))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn reads_the_current_day() {
        assert!(local_now().date > LocalDate::parse("2026-01-01").expect("date"));
    }

    #[test]
    fn an_unreadable_clock_gives_the_epoch() {
        assert_eq!(parse_or_epoch("?").date, LocalDate::EPOCH);
    }
}
