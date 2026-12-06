use crate::error::E2eError;
use std::time::Duration;
use thirtyfour::{By, Key, WebDriver, WebElement, prelude::ElementQueryable};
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

/// Captures a task titled `title` from the home list, plans it (`Backlog` → `À faire`) and comes
/// back to the active list, where it is then the only task.
///
/// Returns the path of the task's detail page, or an [`E2eError::WebDriver`] if a step fails.
pub async fn create_todo_task(driver: &WebDriver, title: &str) -> Result<String, E2eError> {
    driver
        .find(By::Css(".quick-capture-button"))
        .await?
        .click()
        .await?;
    driver
        .find(By::Css(".quick-capture-input"))
        .await?
        .send_keys(title.to_owned() + Key::Enter)
        .await?;
    driver
        .find(By::XPath(format!(
            "//*[contains(@class, 'task-item') and contains(., '{title}')]"
        )))
        .await?
        .click()
        .await?;
    let path = driver.current_url().await?.path().to_owned();
    driver
        .find(By::Css(".task-detail-advance"))
        .await?
        .click()
        .await?;
    driver
        .find(By::Css(".task-detail-back"))
        .await?
        .click()
        .await?;
    select_filter(driver, "À faire et en cours").await?;
    Ok(path)
}
