use thirtyfour::{By, WebDriver};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    page::{
        browser_day, capture_task, create_todo_task, fill_field, select_filter, task_containing,
    },
};

const TODAY_TITLES: &str = ".today-tasks .task-title";
const UPCOMING_TITLES: &str = ".upcoming-tasks .task-title";

async fn texts(driver: &WebDriver, css: &str) -> Result<Vec<String>, E2eError> {
    let mut texts = Vec::new();
    for element in driver.find_all(By::Css(css)).await? {
        texts.push(element.text().await?);
    }
    Ok(texts)
}

async fn click(driver: &WebDriver, css: &str) -> Result<(), E2eError> {
    driver.find(By::Css(css)).await?.click().await?;
    Ok(())
}

async fn set_priority(driver: &WebDriver, title: &str, priority: &str) -> Result<(), E2eError> {
    driver.find(task_containing(title)).await?.click().await?;
    click(driver, ".task-detail-edit").await?;
    fill_field(driver, ".priority-select", priority).await?;
    click(driver, ".task-edit-save").await?;
    click(driver, ".task-detail-back").await
}

#[tokio::test(flavor = "multi_thread")]
async fn today_and_the_coming_days_are_sorted_by_date_then_priority() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let driver = &app.driver;
    assert_eq!(
        texts(driver, ".task-list-empty").await?,
        ["Rien de prévu aujourd'hui."],
        "the plan of the day is shown first"
    );

    let (yesterday, today) = (
        browser_day(driver, -1).await?,
        browser_day(driver, 0).await?,
    );
    let (tomorrow, later) = (browser_day(driver, 1).await?, browser_day(driver, 7).await?);
    for (title, date, time) in [
        ("Dans sept jours", &later, None),
        ("Demain normal", &tomorrow, None),
        ("Demain important", &tomorrow, Some("18:00")),
        ("Ce soir", &today, Some("20:00")),
        ("Ce matin", &today, Some("08:00")),
        ("Important", &today, None),
        ("Oublié", &yesterday, None),
    ] {
        capture_task(driver, title, Some(date), time).await?;
        driver.find(task_containing(title)).await?;
    }
    set_priority(driver, "Demain important", "p1").await?;
    set_priority(driver, "Important", "p2").await?;

    assert_eq!(
        texts(driver, TODAY_TITLES).await?,
        ["Oublié", "Important", "Ce matin", "Ce soir"]
    );
    assert_eq!(
        texts(driver, UPCOMING_TITLES).await?,
        ["Demain important", "Demain normal", "Dans sept jours"]
    );
    assert_eq!(texts(driver, ".task-late").await?, ["En retard"]);

    driver
        .find(task_containing("Oublié"))
        .await?
        .find(By::Css("input[type=checkbox]"))
        .await?
        .click()
        .await?;
    assert_eq!(
        texts(driver, TODAY_TITLES).await?,
        ["Important", "Ce matin", "Ce soir"],
        "a finished task leaves the plan"
    );

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn one_action_assigns_a_task_to_today() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let driver = &app.driver;
    create_todo_task(driver, "Ranger le bureau").await?;
    let later = browser_day(driver, 30).await?;
    capture_task(driver, "Préparer le voyage", Some(&later), Some("10:00")).await?;

    driver
        .find(task_containing("Préparer le voyage"))
        .await?
        .click()
        .await?;
    click(driver, ".task-assign-today").await?;
    let schedule = driver.find(By::Css(".task-detail-schedule")).await?;
    assert_eq!(schedule.text().await?, "Quand : aujourd'hui à 10:00");
    let status = driver.find(By::Css(".status-badge")).await?;
    assert_eq!(status.text().await?, "À faire", "the draft is now planned");
    assert!(texts(driver, ".task-assign-today").await?.is_empty());
    click(driver, ".task-detail-back").await?;

    select_filter(driver, "Aujourd'hui").await?;
    assert_eq!(texts(driver, TODAY_TITLES).await?, ["Préparer le voyage"]);
    let undated = driver.find(By::Css(".undated-tasks")).await?;
    assert_eq!(undated.text().await?, "1 tâche sans date");
    undated.click().await?;
    driver
        .find(task_containing("Ranger le bureau"))
        .await?
        .find(By::Css(".task-assign-today"))
        .await?
        .click()
        .await?;

    select_filter(driver, "Aujourd'hui").await?;
    assert_eq!(
        texts(driver, TODAY_TITLES).await?,
        ["Préparer le voyage", "Ranger le bureau"],
        "the timed task comes before the one due by the end of the day"
    );
    assert!(texts(driver, ".undated-tasks").await?.is_empty());

    app.shutdown().await
}
