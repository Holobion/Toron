use thirtyfour::{By, WebDriver, WebElement, prelude::ElementQueryable};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    clock::set_local_hour,
    devices::{two_devices, wait_for_indicator, wait_for_task, wait_for_xpath},
    network::set_offline,
    page::{
        browser_day, capture_task, click, fill_field, next_planning_step, open_and_wait_for,
        open_planning, select_filter, task_containing, texts, wait_until_saved,
    },
};

/// Returns the captured task titled `title` in the triage list.
async fn triaged(driver: &WebDriver, title: &str) -> Result<WebElement, E2eError> {
    let item = By::Css(format!(".triage-item[aria-label=\"{title}\"]"));
    Ok(driver.query(item).first().await?)
}

async fn choose(driver: &WebDriver, title: &str, css: &str) -> Result<(), E2eError> {
    let item = triaged(driver, title).await?;
    item.find(By::Css(css)).await?.click().await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn captures_are_sorted_in_place_until_the_triage_is_finished() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    set_local_hour(driver, 20).await?;
    sign_up(&app).await?;
    for title in ["Appeler Paul", "Lire", "Réserver"] {
        capture_task(driver, title, None, None).await?;
        driver.find(task_containing(title)).await?;
    }

    open_planning(driver).await?;
    assert_eq!(
        texts(driver, "#planning h2").await?,
        ["Planifier demain"],
        "the evening prepares the next day"
    );
    assert_eq!(texts(driver, ".triage-missing").await?, ["Quand ?"; 3]);

    choose(driver, "Appeler Paul", "[data-day=tomorrow]").await?;
    fill_field(
        driver,
        ".triage-item[aria-label='Appeler Paul'] .priority-select",
        "p1",
    )
    .await?;
    choose(driver, "Lire", "[data-day=other]").await?;
    fill_field(driver, ".triage-item .schedule-kind", "at").await?;
    let moment = format!("{}T14:00", browser_day(driver, 1).await?);
    fill_field(driver, ".triage-item .schedule-moment", &moment).await?;
    click(driver, ".schedule-picker-save").await?;
    driver
        .query(By::XPath(
            "//*[contains(@class, 'triage-item') and contains(., 'demain à 14:00')]",
        ))
        .first()
        .await?;
    assert_eq!(
        texts(driver, ".triage-item[data-complete=true]")
            .await?
            .len(),
        2,
        "sorted tasks stay on screen"
    );
    assert_eq!(texts(driver, ".triage-missing").await?, ["Quand ?"]);

    next_planning_step(driver, "planning-pick").await?;
    wait_until_saved(driver).await?;
    open_and_wait_for(
        driver,
        &app.url("/planification"),
        By::Css(".planning-pick"),
        app.startup_timeout(),
    )
    .await?;

    click(driver, "#navbar a[href='/']").await?;
    select_filter(driver, "Aujourd'hui").await?;
    assert_eq!(
        texts(driver, ".upcoming-tasks .task-title").await?,
        ["Appeler Paul", "Lire"]
    );
    capture_task(driver, "Nouvelle idée", None, None).await?;
    driver.find(task_containing("Nouvelle idée")).await?;
    open_planning(driver).await?;
    triaged(driver, "Nouvelle idée").await?;
    assert_eq!(
        texts(driver, ".triage-item").await?.len(),
        1,
        "only what was captured since"
    );
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn an_abandoned_task_can_be_brought_back() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let driver = &app.driver;
    capture_task(driver, "Apprendre le grec", None, None).await?;
    driver.find(task_containing("Apprendre le grec")).await?;
    open_planning(driver).await?;

    choose(driver, "Apprendre le grec", ".triage-abandon").await?;
    let bar = driver.query(By::Css(".undo-bar")).first().await?;
    assert!(bar.text().await?.contains("Abandonnée : Apprendre le grec"));
    click(driver, ".undo-button").await?;
    triaged(driver, "Apprendre le grec").await?;
    assert!(texts(driver, ".undo-bar").await?.is_empty());

    choose(driver, "Apprendre le grec", ".triage-abandon").await?;
    click(driver, "#navbar a[href='/']").await?;
    select_filter(driver, "Backlog").await?;
    assert!(texts(driver, ".task-title").await?.is_empty());
    select_filter(driver, "Abandonnées").await?;
    driver
        .find(task_containing("Apprendre le grec"))
        .await?
        .click()
        .await?;
    click(driver, ".task-resume").await?;
    driver
        .query(By::Css(".task-detail-advance"))
        .first()
        .await?;
    click(driver, ".task-detail-back").await?;
    select_filter(driver, "Backlog").await?;
    assert_eq!(
        texts(driver, ".task-title").await?,
        ["Apprendre le grec"],
        "back where it was"
    );
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_abandoned_on_its_page_cannot_be_undone_later_by_accident() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let driver = &app.driver;
    capture_task(driver, "Apprendre le grec", None, None).await?;
    driver
        .query(task_containing("Apprendre le grec"))
        .first()
        .await?
        .click()
        .await?;
    click(driver, ".task-abandon").await?;
    driver.query(By::Css(".task-resume")).first().await?;
    open_planning(driver).await?;
    assert!(texts(driver, ".undo-bar").await?.is_empty());
    app.shutdown().await
}

/// Pressing a choice again uploads nothing: the backend would refuse a change without content.
#[tokio::test(flavor = "multi_thread")]
async fn pressing_the_chosen_day_again_does_not_fail() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let driver = &app.driver;
    capture_task(driver, "Courses", None, None).await?;
    driver.query(task_containing("Courses")).first().await?;
    open_planning(driver).await?;
    for _ in 0..2 {
        choose(driver, "Courses", "[data-day=tomorrow]").await?;
        wait_until_saved(driver).await?;
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
    click(driver, "#navbar a[href='/']").await?;
    select_filter(driver, "À faire et en cours").await?;
    let item = driver.query(task_containing("Courses")).first().await?;
    let text = item.text().await?;
    assert!(!text.contains("échec"), "{text}");
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn a_triage_reaches_the_other_device() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let second = two_devices(&app).await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;
    for title in ["Garder", "Laisser tomber"] {
        capture_task(&app.driver, title, None, None).await?;
        app.driver.find(task_containing(title)).await?;
    }
    open_planning(&second).await?;
    wait_for_xpath(&second, "//li[@aria-label='Garder']").await?;
    wait_for_xpath(&second, "//li[@aria-label='Laisser tomber']").await?;

    open_planning(&app.driver).await?;
    choose(&app.driver, "Laisser tomber", ".triage-abandon").await?;
    wait_for_xpath(
        &second,
        "//ul[@class='triage-list' and not(contains(., 'Laisser tomber'))]",
    )
    .await?;
    click(&app.driver, ".undo-button").await?;
    wait_for_xpath(&second, "//li[@aria-label='Laisser tomber']").await?;

    next_planning_step(&app.driver, "planning-pick").await?;
    wait_for_xpath(&second, "//*[contains(@class, 'planning-pick')]").await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;

    second.quit().await?;
    app.shutdown().await
}

/// A task captured offline is still proposed when it arrives after the triage of another device.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn a_task_captured_offline_before_a_triage_is_still_to_be_sorted() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let second = two_devices(&app).await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;
    set_offline(&app.driver, true).await?;
    capture_task(&app.driver, "Hors ligne", None, None).await?;
    app.driver
        .query(task_containing("Hors ligne"))
        .first()
        .await?;

    capture_task(&second, "Triée", None, None).await?;
    second.query(task_containing("Triée")).first().await?;
    open_planning(&second).await?;
    triaged(&second, "Triée").await?;
    next_planning_step(&second, "planning-pick").await?;
    wait_until_saved(&second).await?;

    set_offline(&app.driver, false).await?;
    click(&second, "#navbar a[href='/']").await?;
    select_filter(&second, "Backlog").await?;
    wait_for_task(&second, "Hors ligne").await?;
    open_planning(&second).await?;
    triaged(&second, "Hors ligne").await?;
    assert_eq!(texts(&second, ".triage-item").await?.len(), 1);

    second.quit().await?;
    app.shutdown().await
}
