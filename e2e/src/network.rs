use crate::error::E2eError;
use thirtyfour::{WebDriver, cdp::domains::network::NetworkConditions};

/// Cuts the browser's network (`offline` is true) or restores it, like a device losing its
/// connection.
///
/// Returns an [`E2eError::WebDriver`] if the browser refuses the setting.
pub async fn set_offline(driver: &WebDriver, offline: bool) -> Result<(), E2eError> {
    driver
        .cdp()
        .network()
        .emulate_network_conditions(NetworkConditions {
            offline,
            ..NetworkConditions::new()
        })
        .await?;
    Ok(())
}
