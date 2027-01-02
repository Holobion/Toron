use thirtyfour::{By, WebDriver, prelude::ElementQueryable};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    clock::set_local_hour,
    devices::{two_devices, wait_for_indicator, wait_for_task, wait_for_xpath},
    network::set_offline,
    page::{
        capture_task, click, next_planning_step, open_and_wait_for, open_planning, select_filter,
        task_containing, texts, wait_until_saved,
    },
};

const SECTION_TITLES: &str = ".to-deepen-tasks .task-title";

/// Opens the task titled `title` from a list and presses its `À approfondir` button, which then
/// reads `pressed`.
async fn toggle_on_page(driver: &WebDriver, title: &str, pressed: bool) -> Result<(), E2eError> {
    let task = driver.query(task_containing(title)).first().await?;
    task.click().await?;
    click(driver, ".to-deepen-toggle").await?;
    driver
        .query(By::Css(format!(
            ".to-deepen-toggle[aria-pressed='{pressed}']"
        )))
        .first()
        .await?;
    click(driver, ".task-detail-back").await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_marked_task_has_its_home_section_until_it_is_finished() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let driver = &app.driver;
    for title in ["Méditation", "Courses"] {
        capture_task(driver, title, None, None).await?;
        driver.query(task_containing(title)).first().await?;
    }
    toggle_on_page(driver, "Méditation", true).await?;
    select_filter(driver, "Aujourd'hui").await?;
    assert_eq!(texts(driver, SECTION_TITLES).await?, ["Méditation"]);

    wait_until_saved(driver).await?;
    open_and_wait_for(
        driver,
        &app.url("/"),
        By::Css(".to-deepen-tasks"),
        app.startup_timeout(),
    )
    .await?;
    toggle_on_page(driver, "Méditation", false).await?;
    assert!(texts(driver, SECTION_TITLES).await?.is_empty());

    select_filter(driver, "Backlog").await?;
    toggle_on_page(driver, "Méditation", true).await?;
    select_filter(driver, "Aujourd'hui").await?;
    click(driver, ".to-deepen-tasks input[type=checkbox]").await?;
    assert!(texts(driver, SECTION_TITLES).await?.is_empty());
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn the_evening_proposes_what_was_marked_while_sorting() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    set_local_hour(driver, 20).await?;
    sign_up(&app).await?;
    for title in ["Méditation", "Courses"] {
        capture_task(driver, title, None, None).await?;
        driver.query(task_containing(title)).first().await?;
    }

    open_planning(driver).await?;
    let button = ".triage-item[aria-label='Méditation'] .to-deepen-toggle";
    click(driver, button).await?;
    driver
        .query(By::Css(format!("{button}[aria-pressed=true]")))
        .first()
        .await?;
    next_planning_step(driver, "planning-pick").await?;
    assert_eq!(
        texts(driver, ".planning-to-deepen h3").await?,
        ["À approfondir ?"]
    );
    click(
        driver,
        ".planning-to-deepen [aria-label='Ajouter : Méditation']",
    )
    .await?;
    driver.query(By::Css(".planned-item")).first().await?;
    assert!(texts(driver, ".planning-to-deepen").await?.is_empty());
    click(driver, ".undo-button").await?;
    driver
        .query(By::Css(".planning-to-deepen .suggestion-item"))
        .first()
        .await?;

    next_planning_step(driver, "planning-top-task").await?;
    click(driver, "#navbar a[href='/']").await?;
    select_filter(driver, "Aujourd'hui").await?;
    assert_eq!(
        texts(driver, SECTION_TITLES).await?,
        ["Méditation"],
        "going on without picking it keeps it for later"
    );
    app.shutdown().await
}

/// The mark goes both ways between devices, and a change made without seeing it keeps it.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn the_mark_reaches_the_other_device_and_back() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let second = two_devices(&app).await?;
    let first = &app.driver;
    wait_for_indicator(first, "up-to-date").await?;
    capture_task(first, "Méditation", None, None).await?;
    select_filter(&second, "Backlog").await?;
    wait_for_task(&second, "Méditation").await?;

    set_offline(&second, true).await?;
    wait_for_indicator(&second, "offline").await?;
    second
        .query(task_containing("Méditation"))
        .first()
        .await?
        .click()
        .await?;
    click(&second, ".task-detail-advance").await?;
    click(&second, ".task-detail-back").await?;
    select_filter(&second, "Aujourd'hui").await?;
    toggle_on_page(first, "Méditation", true).await?;
    wait_for_indicator(first, "up-to-date").await?;
    wait_until_saved(&second).await?;
    set_offline(&second, false).await?;

    let marked_and_planned = "//section[@class='to-deepen-tasks']//li[contains(., 'Méditation') \
         and contains(., 'À faire') and contains(., 'synchronisée')]";
    wait_for_xpath(&second, marked_and_planned).await?;
    select_filter(first, "Aujourd'hui").await?;
    wait_for_xpath(first, marked_and_planned).await?;

    toggle_on_page(&second, "Méditation", false).await?;
    wait_for_xpath(
        first,
        "//section[@id='tasks' and not(.//section[@class='to-deepen-tasks'])]",
    )
    .await?;
    select_filter(first, "À faire et en cours").await?;
    wait_for_xpath(
        first,
        "//li[contains(., 'Méditation') and contains(., 'synchronisée') and not(contains(., 'À approfondir'))]",
    )
    .await?;
    second.quit().await?;
    app.shutdown().await
}
