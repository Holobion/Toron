use std::time::Duration;
use thirtyfour::{By, Key, WebDriver, prelude::ElementQueryable};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    page::{create_todo_task, open_and_wait_for, select_filter},
};

async fn reload_and_wait_for(driver: &WebDriver, css: &str) -> Result<(), E2eError> {
    driver.refresh().await?;
    driver
        .query(By::Css(css))
        .wait(Duration::from_secs(20), Duration::from_millis(200))
        .first()
        .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn tasks_and_entries_are_still_there_after_a_reload() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    app.driver
        .find(By::Css(".quick-capture-button"))
        .await?
        .click()
        .await?;
    app.driver
        .find(By::Css(".quick-capture-input"))
        .await?
        .send_keys("Tâche persistante" + Key::Enter)
        .await?;

    let items = app.driver.find_all(By::Css("#tasks .task-item")).await?;
    let new_task = items.last().expect("the new task is listed");
    assert!(new_task.text().await?.contains("Tâche persistante"));
    new_task.click().await?;
    app.driver
        .find(By::Css(".activity-input"))
        .await?
        .send_keys("Entrée persistante")
        .await?;
    app.driver
        .find(By::Css(".activity-add"))
        .await?
        .click()
        .await?;
    for _ in 0..2 {
        app.driver
            .find(By::Css(".task-detail-advance"))
            .await?
            .click()
            .await?;
    }
    let url_before = app.driver.current_url().await?;

    reload_and_wait_for(&app.driver, ".activity-entry").await?;

    assert_eq!(app.driver.current_url().await?, url_before);
    let card = app.driver.find(By::Css(".task-detail-card")).await?;
    let text = card.text().await?;
    assert!(text.contains("Tâche persistante"), "task kept: {text}");
    assert!(text.contains("En cours"), "status kept: {text}");
    let entry = app.driver.find(By::Css(".activity-content")).await?;
    assert_eq!(entry.text().await?, "Entrée persistante");

    app.driver
        .find(By::Css(".task-detail-back"))
        .await?
        .click()
        .await?;
    select_filter(&app.driver, "À faire et en cours").await?;
    let titles = app.driver.find_all(By::Css("#tasks .task-item")).await?;
    assert_eq!(titles.len(), 1, "only the new task");

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_deleted_task_does_not_come_back() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let task_path = create_todo_task(&app.driver, "Tâche à supprimer").await?;
    open_and_wait_for(
        &app.driver,
        &app.url(&task_path),
        By::Css(".task-delete"),
        app.startup_timeout(),
    )
    .await?
    .click()
    .await?;
    app.driver
        .find(By::Css(".task-delete-confirm"))
        .await?
        .click()
        .await?;

    reload_and_wait_for(&app.driver, "#tasks h2").await?;

    assert!(
        app.driver
            .find_all(By::Css("#tasks .task-item"))
            .await?
            .is_empty()
    );

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn corrupted_data_is_reported_and_not_trusted() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    app.driver
        .execute(
            "const session = JSON.parse(localStorage.getItem('toron.session.v1'));
             localStorage.setItem('toron.user.' + session.user_id + '.toron.tasks.v1', '{broken');",
            vec![],
        )
        .await?;

    reload_and_wait_for(&app.driver, "[role=alert]").await?;

    let alert = app.driver.find(By::Css("[role=alert]")).await?;
    assert_eq!(
        alert.text().await?,
        "Les données enregistrées sont illisibles."
    );
    assert!(
        app.driver
            .find_all(By::Css("#tasks .task-item"))
            .await?
            .is_empty()
    );

    app.shutdown().await
}
