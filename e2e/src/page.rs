use crate::error::E2eError;
use std::time::Duration;
use thirtyfour::{By, Key, WebDriver, WebElement, prelude::ElementQueryable};
use tokio::time::{Instant, sleep};

const ATTEMPT_TIMEOUT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(200);

/// Waits until the page has written every change to its local database, so that leaving or
/// reloading the page cannot lose one. Returns at once when the page is not a signed-in workspace.
///
/// Returns an [`E2eError::WebDriver`] if the page cannot be queried.
pub async fn wait_until_saved(driver: &WebDriver) -> Result<(), E2eError> {
    let deadline = Instant::now() + ATTEMPT_TIMEOUT;
    loop {
        let pending = driver
            .find_all(By::Css("#local-writes[data-pending=true]"))
            .await?;
        if pending.is_empty() || Instant::now() >= deadline {
            return Ok(());
        }
        sleep(POLL_INTERVAL).await;
    }
}

/// Opens `url` and returns the first element matching `selector`, reloading the page until it appears.
///
/// Returns an [`E2eError::WebDriver`] if the page cannot be loaded or the element is still missing after `timeout`.
pub async fn open_and_wait_for(
    driver: &WebDriver,
    url: &str,
    selector: By,
    timeout: Duration,
) -> Result<WebElement, E2eError> {
    wait_until_saved(driver).await?;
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
            "//button[contains(@class, 'task-filter') and normalize-space(.)=\"{label}\"]"
        )))
        .await?
        .click()
        .await?;
    Ok(())
}

/// Sets the value of the field matching `css`, as a date or time picker does: typing in those
/// fields depends on the language of the browser. A `<select>` takes the value of its option.
///
/// Returns an [`E2eError::WebDriver`] if no such field is on screen.
pub async fn fill_field(driver: &WebDriver, css: &str, value: &str) -> Result<(), E2eError> {
    let field = driver.find(By::Css(css)).await?;
    driver
        .execute(
            "const [field, value] = arguments;
             field.value = value;
             field.dispatchEvent(new Event('input', { bubbles: true }));
             field.dispatchEvent(new Event('change', { bubbles: true }));",
            vec![field.to_json()?, value.into()],
        )
        .await?;
    Ok(())
}

/// Returns the day `offset` days after the browser's current local day, as `YYYY-MM-DD`.
///
/// Returns an [`E2eError::WebDriver`] if the script fails.
pub async fn browser_day(driver: &WebDriver, offset: i32) -> Result<String, E2eError> {
    let day = driver
        .execute(
            "const day = new Date();
             day.setDate(day.getDate() + arguments[0]);
             const pad = (number) => String(number).padStart(2, '0');
             return `${day.getFullYear()}-${pad(day.getMonth() + 1)}-${pad(day.getDate())}`;",
            vec![offset.into()],
        )
        .await?;
    day.convert::<String>().map_err(E2eError::from)
}

/// Returns the browser's current local time, as `HH:MM`.
///
/// Returns an [`E2eError::WebDriver`] if the script fails.
pub async fn browser_time(driver: &WebDriver) -> Result<String, E2eError> {
    let time = driver
        .execute(
            "const pad = (number) => String(number).padStart(2, '0');
             const now = new Date();
             return `${pad(now.getHours())}:${pad(now.getMinutes())}`;",
            Vec::new(),
        )
        .await?;
    time.convert::<String>().map_err(E2eError::from)
}

/// Opens the capture form, fills its title and optional date and time, and submits it.
///
/// Returns an [`E2eError::WebDriver`] if a step fails.
pub async fn capture_task(
    driver: &WebDriver,
    title: &str,
    date: Option<&str>,
    time: Option<&str>,
) -> Result<(), E2eError> {
    driver
        .find(By::Css(".quick-capture-button"))
        .await?
        .click()
        .await?;
    if let Some(date) = date {
        fill_field(driver, ".quick-capture-date", date).await?;
    }
    if let Some(time) = time {
        fill_field(driver, ".quick-capture-time", time).await?;
    }
    driver
        .find(By::Css(".quick-capture-input"))
        .await?
        .send_keys(title.to_owned() + Key::Enter)
        .await?;
    Ok(())
}

/// Returns the locator of the listed task whose text contains `text`.
pub fn task_containing(text: &str) -> By {
    By::XPath(format!(
        "//*[contains(@class, 'task-item') and contains(., \"{text}\")]"
    ))
}

/// Captures a task titled `title` from the home list, plans it (`Backlog` → `À faire`) and comes
/// back to the active list, where it is then the only task.
///
/// Returns the path of the task's detail page, or an [`E2eError::WebDriver`] if a step fails.
pub async fn create_todo_task(driver: &WebDriver, title: &str) -> Result<String, E2eError> {
    capture_task(driver, title, None, None).await?;
    driver.find(task_containing(title)).await?.click().await?;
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

/// Returns the texts of the elements matching `css`, in page order.
///
/// Returns an [`E2eError::WebDriver`] if the page cannot be queried.
pub async fn texts(driver: &WebDriver, css: &str) -> Result<Vec<String>, E2eError> {
    let mut texts = Vec::new();
    for element in driver.find_all(By::Css(css)).await? {
        texts.push(element.text().await?);
    }
    Ok(texts)
}

/// Clicks the first element matching `css`, once it is on screen.
///
/// Returns an [`E2eError::WebDriver`] if there is none or it cannot be clicked.
pub async fn click(driver: &WebDriver, css: &str) -> Result<(), E2eError> {
    driver.query(By::Css(css)).first().await?.click().await?;
    Ok(())
}

/// Opens the planning page from the navigation bar and waits until its tasks are loaded.
///
/// Returns an [`E2eError::WebDriver`] if the link or the page is missing.
pub async fn open_planning(driver: &WebDriver) -> Result<(), E2eError> {
    click(driver, "#navbar a[href='/planification']").await?;
    driver.query(By::Css("#planning section")).first().await?;
    Ok(())
}

/// Goes on to the next step of the planning ritual, and waits until the step whose section has the
/// class `section` is shown.
///
/// Returns an [`E2eError::WebDriver`] if that step is not the next one.
pub async fn next_planning_step(driver: &WebDriver, section: &str) -> Result<(), E2eError> {
    click(driver, ".planning-next").await?;
    driver.query(By::Css(format!(".{section}"))).first().await?;
    Ok(())
}
