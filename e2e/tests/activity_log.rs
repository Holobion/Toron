use thirtyfour::{By, Key};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    page::{create_todo_task, open_and_wait_for},
};

#[tokio::test(flavor = "multi_thread")]
async fn an_added_entry_shows_in_the_log_with_its_time() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let task_path = create_todo_task(&app.driver, "Préparer la première tâche").await?;
    open_and_wait_for(
        &app.driver,
        &app.url(&task_path),
        By::Css(".activity-log"),
        app.startup_timeout(),
    )
    .await?;
    let empty = app.driver.find(By::Css(".activity-empty")).await?;
    assert_eq!(empty.text().await?, "Aucune entrée pour le moment.");

    app.driver
        .find(By::Css(".activity-input"))
        .await?
        .send_keys("Premier avancement")
        .await?;
    app.driver
        .find(By::Css(".activity-add"))
        .await?
        .click()
        .await?;

    let entries = app.driver.find_all(By::Css(".activity-entry")).await?;
    assert_eq!(entries.len(), 1);
    let content = entries[0].find(By::Css(".activity-content")).await?;
    assert_eq!(content.text().await?, "Premier avancement");
    let time = entries[0]
        .find(By::Css(".activity-time"))
        .await?
        .text()
        .await?;
    assert!(
        time.ends_with("UTC") && time.contains('/'),
        "a dated entry: {time}"
    );
    assert!(
        app.driver
            .find_all(By::Css(".activity-empty"))
            .await?
            .is_empty()
    );
    let input = app.driver.find(By::Css(".activity-input")).await?;
    assert_eq!(
        input.value().await?.unwrap_or_default(),
        "",
        "the field is cleared"
    );

    input.send_keys("Second" + Key::Null).await?;
    app.driver
        .find(By::Css(".activity-add"))
        .await?
        .click()
        .await?;
    let entries = app.driver.find_all(By::Css(".activity-entry")).await?;
    assert_eq!(entries.len(), 2);
    let second = entries[1].find(By::Css(".activity-content")).await?;
    assert_eq!(second.text().await?, "Second");

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn an_empty_entry_is_rejected() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let task_path = create_todo_task(&app.driver, "Préparer la première tâche").await?;
    open_and_wait_for(
        &app.driver,
        &app.url(&task_path),
        By::Css(".activity-log"),
        app.startup_timeout(),
    )
    .await?;

    app.driver
        .find(By::Css(".activity-add"))
        .await?
        .click()
        .await?;

    let alert = app.driver.find(By::Css(".activity-error")).await?;
    assert_eq!(alert.text().await?, "L'entrée ne peut pas être vide.");
    assert!(
        app.driver
            .find_all(By::Css(".activity-entry"))
            .await?
            .is_empty()
    );

    app.shutdown().await
}
