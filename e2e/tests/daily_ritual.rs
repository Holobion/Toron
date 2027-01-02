use thirtyfour::{By, WebDriver, prelude::ElementQueryable};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    clock::set_local_hour,
    devices::{two_devices, wait_for_indicator, wait_for_xpath},
    page::{
        browser_day, capture_task, click, next_planning_step, open_and_wait_for, open_planning,
        select_filter, task_containing, texts, wait_until_saved,
    },
};

async fn capture(driver: &WebDriver, title: &str, offset: Option<i32>) -> Result<(), E2eError> {
    let day = match offset {
        Some(offset) => Some(browser_day(driver, offset).await?),
        None => None,
    };
    capture_task(driver, title, day.as_deref(), None).await?;
    driver.query(task_containing(title)).first().await?;
    Ok(())
}

async fn choose_top_task(driver: &WebDriver, title: &str) -> Result<(), E2eError> {
    let option = format!("//label[contains(., '{title}')]/input");
    driver
        .query(By::XPath(option))
        .first()
        .await?
        .click()
        .await?;
    Ok(())
}

async fn reload(app: &TestApp, path: &str, css: &str) -> Result<(), E2eError> {
    wait_until_saved(&app.driver).await?;
    let ready = By::Css(css);
    open_and_wait_for(&app.driver, &app.url(path), ready, app.startup_timeout()).await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_evening_ritual_prepares_the_next_day() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    set_local_hour(driver, 20).await?;
    sign_up(&app).await?;
    capture(driver, "Devis", Some(0)).await?;
    capture(driver, "Lire", None).await?;
    capture(driver, "Impôts", Some(3)).await?;

    select_filter(driver, "Aujourd'hui").await?;
    click(driver, ".ritual-banner-link").await?;
    driver.query(By::Css(".planning-triage")).first().await?;
    next_planning_step(driver, "planning-leftovers").await?;
    click(driver, ".leftover-keep").await?;
    next_planning_step(driver, "planning-pick").await?;
    assert_eq!(
        texts(driver, ".planned-item").await?.len(),
        1,
        "the task kept is planned"
    );
    click(driver, ".suggestion-item[aria-label='Impôts'] button").await?;
    assert_eq!(texts(driver, ".planned-item").await?.len(), 2);

    next_planning_step(driver, "planning-top-task").await?;
    choose_top_task(driver, "Impôts").await?;
    reload(&app, "/planification", ".planning-pick").await?;
    assert_eq!(
        texts(driver, ".planned-item").await?.len(),
        2,
        "nothing is lost by leaving midway"
    );
    next_planning_step(driver, "planning-top-task").await?;
    next_planning_step(driver, "planning-summary").await?;
    let summary = texts(driver, ".planning-summary").await?.concat();
    assert!(summary.contains("2 tâches prévues"), "{summary}");
    assert!(
        summary.contains("La plus importante : Impôts"),
        "the choice made before leaving is kept: {summary}"
    );

    click(driver, ".planning-home").await?;
    driver.query(By::Css(".upcoming-tasks")).first().await?;
    assert!(
        texts(driver, ".ritual-banner").await?.is_empty(),
        "tomorrow is planned"
    );
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_skipped_ritual_is_offered_in_the_morning() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    set_local_hour(driver, 9).await?;
    sign_up(&app).await?;
    assert!(
        texts(driver, ".ritual-banner").await?.is_empty(),
        "nothing to plan yet"
    );
    capture(driver, "Oubliée", Some(-1)).await?;
    capture(driver, "Prévue", Some(0)).await?;
    select_filter(driver, "Aujourd'hui").await?;
    driver
        .query(By::XPath(
            "//*[contains(@class, 'ritual-banner') and contains(., \"Planifier aujourd'hui\")]",
        ))
        .first()
        .await?;

    open_planning(driver).await?;
    next_planning_step(driver, "planning-leftovers").await?;
    click(driver, ".leftover-keep").await?;
    next_planning_step(driver, "planning-pick").await?;
    next_planning_step(driver, "planning-top-task").await?;
    choose_top_task(driver, "Prévue").await?;
    next_planning_step(driver, "planning-summary").await?;

    reload(&app, "/", ".task-top").await?;
    assert!(texts(driver, ".ritual-banner").await?.is_empty());
    let today = texts(driver, ".today-tasks .task-item").await?;
    assert_eq!(today.len(), 2);
    assert!(
        today[0].contains("Prévue") && today[0].contains("La plus importante"),
        "{today:?}"
    );

    open_planning(driver).await?;
    click(driver, ".planning-tomorrow").await?;
    driver.query(By::Css(".ritual-progress")).first().await?;
    assert_eq!(
        texts(driver, "#planning h2").await?,
        ["Planifier demain"],
        "the next day can be planned early"
    );
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn a_planning_goes_on_on_the_other_device() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let second = two_devices(&app).await?;
    for driver in [&app.driver, &second] {
        set_local_hour(driver, 9).await?;
        driver.refresh().await?;
    }
    wait_for_indicator(&app.driver, "up-to-date").await?;
    capture(&app.driver, "Courses", Some(0)).await?;
    capture(&app.driver, "Réunion", Some(0)).await?;
    wait_for_xpath(&second, "//*[contains(@class, 'ritual-banner')]").await?;

    open_planning(&app.driver).await?;
    next_planning_step(&app.driver, "planning-pick").await?;
    next_planning_step(&app.driver, "planning-top-task").await?;
    choose_top_task(&app.driver, "Réunion").await?;
    wait_for_xpath(
        &second,
        "//*[contains(@class, 'task-item') and contains(., 'Réunion') and contains(., 'La plus importante')]",
    )
    .await?;

    open_planning(&second).await?;
    next_planning_step(&second, "planning-top-task").await?;
    next_planning_step(&second, "planning-summary").await?;
    click(&app.driver, "#navbar a[href='/']").await?;
    wait_for_xpath(
        &app.driver,
        "//*[@id='tasks' and contains(., 'La plus importante') and not(.//*[contains(@class, 'ritual-banner')])]",
    )
    .await?;

    second.quit().await?;
    app.shutdown().await
}
