use crate::error::E2eError;
use std::time::{SystemTime, UNIX_EPOCH};
use thirtyfour::WebDriver;

const SECONDS_PER_HOUR: u64 = 3600;
/// The time zone furthest west, `Etc/GMT+12`.
const EARLIEST_UTC_OFFSET: i64 = -12;

/// Moves the browser to a time zone where it is now `hour` o'clock (some minutes past), so a
/// test can run in the morning or in the evening. The page reads it the next time it is loaded.
///
/// Returns an [`E2eError::WebDriver`] if the browser refuses the time zone.
pub async fn set_local_hour(driver: &WebDriver, hour: u8) -> Result<(), E2eError> {
    let zone = zone_where_it_is(hour, current_utc_hour());
    driver.cdp().emulation().set_timezone_override(zone).await?;
    Ok(())
}

fn current_utc_hour() -> u8 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    u8::try_from(seconds / SECONDS_PER_HOUR % 24).unwrap_or_default()
}

/// Returns the name of a time zone where it is `hour` when it is `utc_hour` in UTC. The sign of
/// `Etc/GMT` zones is inverted: `Etc/GMT-2` is two hours ahead of UTC.
fn zone_where_it_is(hour: u8, utc_hour: u8) -> String {
    let ahead = i64::from(hour) - i64::from(utc_hour);
    let offset = (ahead - EARLIEST_UTC_OFFSET).rem_euclid(24) + EARLIEST_UTC_OFFSET;
    format!("Etc/GMT{:+}", -offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_zone_for_every_hour() {
        assert_eq!(zone_where_it_is(20, 18), "Etc/GMT-2");
        assert_eq!(zone_where_it_is(9, 14), "Etc/GMT+5");
        assert_eq!(zone_where_it_is(9, 23), "Etc/GMT-10");
        assert_eq!(zone_where_it_is(12, 12), "Etc/GMT+0");
        for hour in 0..24 {
            for utc_hour in 0..24 {
                let zone = zone_where_it_is(hour, utc_hour);
                let inverted: i64 = zone["Etc/GMT".len()..].parse().expect("offset");
                assert!((-14..=12).contains(&inverted), "{zone}");
                let local = (i64::from(utc_hour) - inverted).rem_euclid(24);
                assert_eq!(local, i64::from(hour));
            }
        }
    }
}
