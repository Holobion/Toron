use thirtyfour::{By, WebDriver, prelude::ElementQueryable};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    clock::set_local_hour,
    devices::{two_devices, wait_for_indicator, wait_for_xpath},
    page::{
        browser_day, capture_task, click, open_planning, select_filter, task_containing, texts,
    },
};

/// Captures a task for the day `offset` days from now and waits until it is listed.
async fn capture_for(driver: &WebDriver, title: &str, offset: i32) -> Result<(), E2eError> {
    let day = browser_day(driver, offset).await?;
    capture_task(driver, title, Some(&day), None).await?;
    driver.query(task_containing(title)).first().await?;
    Ok(())
}

async fn decide(driver: &WebDriver, title: &str, button: &str) -> Result<(), E2eError> {
    let item = format!(".leftover-item[aria-label=\"{title}\"] .leftover-{button}");
    click(driver, &item).await
}

async fn leftover_titles(driver: &WebDriver) -> Result<Vec<String>, E2eError> {
    let mut titles = Vec::new();
    for item in driver.find_all(By::Css(".leftover-item")).await? {
        titles.extend(item.attr("aria-label").await?);
    }
    Ok(titles)
}

async fn listed(driver: &WebDriver, title: &str, text: &str) -> Result<(), E2eError> {
    wait_for_xpath(
        driver,
        &format!("//*[contains(@class, 'task-item') and contains(., '{title}') and contains(., '{text}')]"),
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn unfinished_tasks_are_kept_postponed_finished_or_abandoned() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    set_local_hour(driver, 20).await?;
    sign_up(&app).await?;
    for (title, offset) in [
        ("Garder", 0),
        ("Reporter", 0),
        ("Finir", -1),
        ("Abandonner", -2),
        ("Plus tard", 1),
    ] {
        capture_for(driver, title, offset).await?;
    }
    open_planning(driver).await?;
    assert!(
        leftover_titles(driver).await?.is_empty(),
        "new captures are sorted first"
    );
    click(driver, ".triage-finish").await?;
    driver.query(By::Css(".leftover-item")).first().await?;
    assert_eq!(
        leftover_titles(driver).await?,
        ["Abandonner", "Finir", "Garder", "Reporter"]
    );

    decide(driver, "Abandonner", "abandon").await?;
    decide(driver, "Finir", "finish").await?;
    decide(driver, "Reporter", "postpone").await?;
    assert_eq!(leftover_titles(driver).await?, ["Garder"]);
    click(driver, ".undo-button").await?;
    assert_eq!(leftover_titles(driver).await?, ["Garder", "Reporter"]);
    decide(driver, "Reporter", "postpone").await?;
    decide(driver, "Garder", "keep").await?;
    assert!(leftover_titles(driver).await?.is_empty());

    click(driver, "#navbar a[href='/']").await?;
    select_filter(driver, "À faire et en cours").await?;
    listed(driver, "Garder", "Reporté depuis aujourd").await?;
    listed(driver, "Garder", "pour demain").await?;
    listed(driver, "Reporter", "Reporté depuis aujourd").await?;
    assert_eq!(
        texts(driver, ".task-carried-over").await?.len(),
        2,
        "a task planned for tomorrow from the start is not carried over"
    );
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn in_the_morning_everything_left_is_kept_for_today_at_once() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    set_local_hour(driver, 9).await?;
    sign_up(&app).await?;
    for (title, offset) in [("Hier", -1), ("Avant-hier", -2), ("Ce matin", 0)] {
        capture_for(driver, title, offset).await?;
    }
    open_planning(driver).await?;
    assert_eq!(
        texts(driver, "#planning h2").await?,
        ["Planifier aujourd'hui"]
    );
    click(driver, ".triage-finish").await?;
    driver.query(By::Css(".leftover-item")).first().await?;
    assert_eq!(leftover_titles(driver).await?, ["Avant-hier", "Hier"]);
    click(driver, ".leftover-keep-all").await?;
    assert!(leftover_titles(driver).await?.is_empty());

    click(driver, "#navbar a[href='/']").await?;
    select_filter(driver, "Aujourd'hui").await?;
    listed(driver, "Hier", "Reporté depuis hier").await?;
    assert!(
        texts(driver, ".task-late").await?.is_empty(),
        "nothing is late any more"
    );
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn a_carried_over_task_is_flagged_on_the_other_device() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let second = two_devices(&app).await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;
    capture_for(&app.driver, "Courses", -1).await?;
    open_planning(&app.driver).await?;
    click(&app.driver, ".triage-finish").await?;
    decide(&app.driver, "Courses", "keep").await?;

    select_filter(&second, "Aujourd'hui").await?;
    listed(&second, "Courses", "Reporté depuis hier").await?;
    click(&app.driver, ".undo-button").await?;
    wait_for_xpath(
        &second,
        "//*[contains(@class, 'task-late')]/ancestor::li[not(contains(., 'Reporté'))]",
    )
    .await?;

    second.quit().await?;
    app.shutdown().await
}
