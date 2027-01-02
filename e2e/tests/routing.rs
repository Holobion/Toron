use thirtyfour::By;
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    page::{create_todo_task, open_and_wait_for, select_filter},
};

const TITLE: &str = "Préparer la première tâche";

const TASK_ITEM: &str = "#tasks .task-item";

#[tokio::test(flavor = "multi_thread")]
async fn the_detail_view_has_its_own_url_and_the_back_button_works() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let task_path = create_todo_task(&app.driver, TITLE).await?;
    app.driver.find(By::Css(TASK_ITEM)).await?.click().await?;

    let detail = app.driver.find(By::Css(".task-detail-card")).await?;
    assert!(detail.text().await?.contains(TITLE));
    assert_eq!(app.driver.current_url().await?.path(), task_path);

    app.driver.back().await?;
    let list_item = app.driver.find(By::Css(TASK_ITEM)).await?;
    assert!(list_item.is_displayed().await?);
    assert_eq!(app.driver.current_url().await?.path(), "/");

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_url_opens_the_detail_view_directly() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let task_path = create_todo_task(&app.driver, TITLE).await?;
    let card = open_and_wait_for(
        &app.driver,
        &app.url(&task_path),
        By::Css(".task-detail-card"),
        app.startup_timeout(),
    )
    .await?;
    assert!(card.text().await?.contains(TITLE));

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_task_shows_a_not_found_page() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    create_todo_task(&app.driver, TITLE).await?;
    let heading = open_and_wait_for(
        &app.driver,
        &app.url("/tasks/does-not-exist"),
        By::Css(".task-not-found h2"),
        app.startup_timeout(),
    )
    .await?;
    assert_eq!(heading.text().await?, "Tâche introuvable");

    app.driver
        .find(By::Css(".task-not-found a"))
        .await?
        .click()
        .await?;
    select_filter(&app.driver, "À faire et en cours").await?;
    assert!(
        app.driver
            .find(By::Css(TASK_ITEM))
            .await?
            .is_displayed()
            .await?
    );

    app.shutdown().await
}
