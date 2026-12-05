use thirtyfour::{By, Key, WebElement};
use toron_e2e::{E2eError, TestApp, page::open_and_wait_for};

const TASK_ITEM: &str = "#tasks .task-item";

async fn replace_text(field: &WebElement, text: &str) -> Result<(), E2eError> {
    field
        .send_keys(Key::Control + "a" + Key::Null + Key::Delete + text)
        .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edited_task_shows_its_new_title_and_description() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    open_and_wait_for(
        &app.driver,
        &app.url("/"),
        By::Css(TASK_ITEM),
        app.startup_timeout(),
    )
    .await?
    .click()
    .await?;

    app.driver
        .find(By::Css(".task-detail-edit"))
        .await?
        .click()
        .await?;
    replace_text(
        &app.driver.find(By::Css(".task-edit-title")).await?,
        "Titre modifié",
    )
    .await?;
    replace_text(
        &app.driver.find(By::Css(".task-edit-description")).await?,
        "Une description",
    )
    .await?;
    app.driver
        .find(By::Css(".task-edit-save"))
        .await?
        .click()
        .await?;

    let card = app.driver.find(By::Css(".task-detail-card")).await?;
    let text = card.text().await?;
    assert!(
        text.contains("Titre modifié"),
        "detail shows the new title: {text}"
    );
    assert!(
        text.contains("Une description"),
        "detail shows the description: {text}"
    );

    app.driver
        .find(By::Css(".task-detail-back"))
        .await?
        .click()
        .await?;
    let item = app.driver.find(By::Css(TASK_ITEM)).await?;
    assert!(item.text().await?.contains("Titre modifié"));

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn an_empty_title_is_rejected_and_nothing_changes() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    open_and_wait_for(
        &app.driver,
        &app.url("/"),
        By::Css(TASK_ITEM),
        app.startup_timeout(),
    )
    .await?
    .click()
    .await?;

    app.driver
        .find(By::Css(".task-detail-edit"))
        .await?
        .click()
        .await?;
    replace_text(&app.driver.find(By::Css(".task-edit-title")).await?, "").await?;
    app.driver
        .find(By::Css(".task-edit-save"))
        .await?
        .click()
        .await?;

    let alert = app.driver.find(By::Css(".task-edit-error")).await?;
    assert_eq!(alert.text().await?, "Le titre ne peut pas être vide.");

    app.driver
        .find(By::Css("button[type=button]"))
        .await?
        .click()
        .await?;
    let card = app.driver.find(By::Css(".task-detail-card")).await?;
    assert!(card.text().await?.contains("Préparer la première tâche"));

    app.shutdown().await
}
