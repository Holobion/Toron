//! Notifications of the browser: what the user allows, and what the page shows.

use crate::error::E2eError;
use serde::Deserialize;
use serde_json::json;
use thirtyfour::WebDriver;
use tokio::time::{Duration, Instant, sleep};

/// The page waits some seconds after it opens, then checks the reminders every few seconds.
const SHOWN_TIMEOUT: Duration = Duration::from_secs(40);
const POLL: Duration = Duration::from_millis(500);

/// Wraps the notifications of the page to list them in the local storage, which every tab shares.
const RECORD_NOTIFICATIONS: &str = "
    const Browser = window.Notification;
    window.Notification = class extends Browser {
        constructor(title, options) {
            super(title, options);
            const shown = JSON.parse(localStorage.getItem('e2e-notifications') ?? '[]');
            shown.push({ title, body: options.body });
            localStorage.setItem('e2e-notifications', JSON.stringify(shown));
            window.latestNotification = this;
        }
    };";

/// A notification the page showed.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct ShownNotification {
    pub title: String,
    pub body: String,
}

/// What the user answers about the notifications of the app.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Answer {
    Allow,
    Refuse,
}

/// Lists the notifications shown by the current tab, from the next time it loads a page.
///
/// Returns an [`E2eError::WebDriver`] if the browser refuses the script.
pub async fn record_notifications(driver: &WebDriver) -> Result<(), E2eError> {
    let cdp = driver.cdp();
    cdp.send_raw("Page.enable", json!({})).await?;
    cdp.send_raw(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({ "source": RECORD_NOTIFICATIONS }),
    )
    .await?;
    Ok(())
}

/// Gives the `answer` of the user to the browser, for every page of the app.
///
/// Returns an [`E2eError::WebDriver`] if the browser refuses it.
pub async fn answer_permission(driver: &WebDriver, answer: Answer) -> Result<(), E2eError> {
    let setting = match answer {
        Answer::Allow => "granted",
        Answer::Refuse => "denied",
    };
    let origin = driver.current_url().await?.origin().ascii_serialization();
    driver
        .cdp()
        .send_raw(
            "Browser.setPermission",
            json!({
                "permission": { "name": "notifications" },
                "setting": setting,
                "origin": origin,
            }),
        )
        .await?;
    Ok(())
}

/// Returns the notifications shown so far by the tabs of this browser, oldest first.
///
/// Returns an [`E2eError::WebDriver`] if the page cannot be read.
pub async fn shown_notifications(driver: &WebDriver) -> Result<Vec<ShownNotification>, E2eError> {
    let shown = driver
        .execute(
            "return JSON.parse(localStorage.getItem('e2e-notifications') ?? '[]');",
            Vec::new(),
        )
        .await?;
    Ok(shown.convert()?)
}

/// Waits until this browser has shown `count` notifications, or for as long as it may take, and
/// returns those it has shown.
///
/// Returns an [`E2eError::WebDriver`] if the page cannot be read.
pub async fn wait_for_notifications(
    driver: &WebDriver,
    count: usize,
) -> Result<Vec<ShownNotification>, E2eError> {
    let deadline = Instant::now() + SHOWN_TIMEOUT;
    loop {
        let shown = shown_notifications(driver).await?;
        if shown.len() >= count || Instant::now() >= deadline {
            return Ok(shown);
        }
        sleep(POLL).await;
    }
}

/// Clicks the latest notification shown by the current tab.
///
/// Returns an [`E2eError::WebDriver`] if it has not shown any.
pub async fn click_latest_notification(driver: &WebDriver) -> Result<(), E2eError> {
    driver
        .execute(
            "window.latestNotification.dispatchEvent(new Event('click'));",
            Vec::new(),
        )
        .await?;
    Ok(())
}
