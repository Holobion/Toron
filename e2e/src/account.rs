use crate::{TestApp, error::E2eError, page::open_and_wait_for};
use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use thirtyfour::{By, WebDriver, prelude::ElementQueryable};

/// Password of every account created by the tests.
pub const TEST_PASSWORD: &str = "mot-de-passe-e2e";
/// How long a sign-up or sign-in may take (password hashing included).
const AUTH_TIMEOUT: Duration = Duration::from_secs(30);
const POLL_INTERVAL: Duration = Duration::from_millis(200);

/// An account created for one test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestUser {
    pub email: String,
}

/// Returns an email address no other test run uses.
pub fn unique_email() -> String {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let sequence = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("e2e-{nanos}-{sequence}@example.org")
}

/// Opens the sign-up page, creates a new account and waits for its task list.
///
/// Returns an [`E2eError::WebDriver`] if a page or element does not show up in time.
pub async fn sign_up(app: &TestApp) -> Result<TestUser, E2eError> {
    open_and_wait_for(
        &app.driver,
        &app.url("/inscription"),
        By::Css("#auth-form input[name=email]"),
        app.startup_timeout(),
    )
    .await?;
    let user = TestUser {
        email: unique_email(),
    };
    submit_credentials(&app.driver, &user.email, TEST_PASSWORD).await?;
    wait_for(&app.driver, "#tasks h2").await?;
    Ok(user)
}

/// Fills the email and password of the sign-up or sign-in form on screen and submits it.
///
/// Returns an [`E2eError::WebDriver`] if the form is not on screen.
pub async fn submit_credentials(
    driver: &WebDriver,
    email: &str,
    password: &str,
) -> Result<(), E2eError> {
    driver
        .find(By::Css("#auth-form input[name=email]"))
        .await?
        .send_keys(email)
        .await?;
    driver
        .find(By::Css("#auth-form input[name=password]"))
        .await?
        .send_keys(password)
        .await?;
    driver
        .find(By::Css("#auth-form button[type=submit]"))
        .await?
        .click()
        .await?;
    Ok(())
}

/// Presses the sign-out button and waits for the sign-in page.
///
/// Returns an [`E2eError::WebDriver`] if the button or the sign-in form is missing.
pub async fn sign_out(driver: &WebDriver) -> Result<(), E2eError> {
    driver.find(By::Css("#sign-out")).await?.click().await?;
    wait_for(driver, "#sign-in #auth-form").await
}

/// Waits until an element matching `css` is on screen, for as long as authentication may take.
///
/// Returns an [`E2eError::WebDriver`] if it does not show up in time.
pub async fn wait_for(driver: &WebDriver, css: &str) -> Result<(), E2eError> {
    driver
        .query(By::Css(css))
        .wait(AUTH_TIMEOUT, POLL_INTERVAL)
        .first()
        .await?;
    Ok(())
}

/// Posts to the account endpoint `path` (for example `/api/auth/refresh`) from the page, with
/// its cookies, and returns the HTTP status.
///
/// Returns an [`E2eError::WebDriver`] if the script fails or does not return a status.
pub async fn post_from_page(driver: &WebDriver, path: &str) -> Result<u64, E2eError> {
    let result = driver
        .execute(
            "return fetch(arguments[0], { method: 'POST' }).then((response) => response.status);",
            vec![serde_json::Value::String(path.to_owned())],
        )
        .await?;
    result.convert::<u64>().map_err(E2eError::from)
}
