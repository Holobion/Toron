use crate::error::E2eError;
use std::time::Duration;
use thirtyfour::{By, WebDriver, WebElement, prelude::ElementQueryable};
use tokio::time::{Instant, sleep};

const ATTEMPT_TIMEOUT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(200);

/// Opens `url` and returns the first element matching `selector`, reloading the page until it appears.
///
/// Returns an [`E2eError::WebDriver`] if the page cannot be loaded or the element is still missing after `timeout`.
pub async fn open_and_wait_for(
    driver: &WebDriver,
    url: &str,
    selector: By,
    timeout: Duration,
) -> Result<WebElement, E2eError> {
    let deadline = Instant::now() + timeout;
    loop {
        let attempt = find_after_navigation(driver, url, selector.clone()).await;
        match attempt {
            Ok(element) => return Ok(element),
            Err(error) if Instant::now() >= deadline => return Err(error),
            Err(_) => sleep(POLL_INTERVAL).await,
        }
    }
}

async fn find_after_navigation(
    driver: &WebDriver,
    url: &str,
    selector: By,
) -> Result<WebElement, E2eError> {
    driver.goto(url).await?;
    let element = driver
        .query(selector)
        .wait(ATTEMPT_TIMEOUT, POLL_INTERVAL)
        .first()
        .await?;
    Ok(element)
}

/// Presses the home list filter button labelled `label` (for example `Terminées`).
///
/// Returns an [`E2eError::WebDriver`] if no such button exists or it cannot be clicked.
pub async fn select_filter(driver: &WebDriver, label: &str) -> Result<(), E2eError> {
    driver
        .find(By::XPath(format!(
            "//button[contains(@class, 'task-filter') and normalize-space(.)='{label}']"
        )))
        .await?
        .click()
        .await?;
    Ok(())
}
