//! Two browsers signed in as the same user, and waiting for what one of them synchronizes.

use crate::{
    TestApp,
    account::{TEST_PASSWORD, sign_up, submit_credentials, wait_for},
    error::E2eError,
    page::task_containing,
};
use std::time::Duration;
use thirtyfour::{By, WebDriver, prelude::ElementQueryable};

const SYNC_TIMEOUT: Duration = Duration::from_secs(45);
const POLL: Duration = Duration::from_millis(300);

/// Waits until a listed task contains `title`, for as long as a synchronization may take.
///
/// Returns an [`E2eError::WebDriver`] if it does not show up in time.
pub async fn wait_for_task(driver: &WebDriver, title: &str) -> Result<(), E2eError> {
    wait_for_synced(driver, task_containing(title)).await
}

/// Waits until an element matches `xpath`, for as long as a synchronization may take.
///
/// Returns an [`E2eError::WebDriver`] if it does not show up in time.
pub async fn wait_for_xpath(driver: &WebDriver, xpath: &str) -> Result<(), E2eError> {
    wait_for_synced(driver, By::XPath(xpath)).await
}

/// Waits until the synchronization indicator shows `state` (`offline`, `up-to-date`…).
///
/// Returns an [`E2eError::WebDriver`] if it does not in time.
pub async fn wait_for_indicator(driver: &WebDriver, state: &str) -> Result<(), E2eError> {
    wait_for_synced(
        driver,
        By::Css(format!("#sync-indicator[data-state={state}]")),
    )
    .await
}

async fn wait_for_synced(driver: &WebDriver, locator: By) -> Result<(), E2eError> {
    driver
        .query(locator)
        .wait(SYNC_TIMEOUT, POLL)
        .first()
        .await?;
    Ok(())
}

/// Signs up on the first device and signs in as the same user on a second one, which the caller
/// ends with `quit`.
///
/// Returns an [`E2eError::WebDriver`] if a page or element does not show up in time.
pub async fn two_devices(app: &TestApp) -> Result<WebDriver, E2eError> {
    let user = sign_up(app).await?;
    let second = app.second_session().await?;
    second.goto(&app.url("/connexion")).await?;
    wait_for(&second, "#auth-form input[name=email]").await?;
    submit_credentials(&second, &user.email, TEST_PASSWORD).await?;
    wait_for(&second, "#tasks h2").await?;
    Ok(second)
}
