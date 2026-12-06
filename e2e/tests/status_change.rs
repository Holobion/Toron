use thirtyfour::{By, WebDriver};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    page::{create_todo_task, select_filter},
};

const TASK_ITEM: &str = "#tasks .task-item";
const ADVANCE: &str = ".task-detail-advance";
const DETAIL_BADGE: &str = ".task-detail-card .status-badge";

async fn advance_and_read_status(driver: &WebDriver) -> Result<(String, String), E2eError> {
    driver.find(By::Css(ADVANCE)).await?.click().await?;
    let status = driver.find(By::Css(DETAIL_BADGE)).await?.text().await?;
    let action = driver.find(By::Css(ADVANCE)).await?.text().await?;
    Ok((status, action))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_moves_through_its_statuses() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    create_todo_task(&app.driver, "Préparer la première tâche").await?;
    let task = app.driver.find(By::Css(TASK_ITEM)).await?;
    let list_badge = task.find(By::Css(".status-badge")).await?;
    assert_eq!(list_badge.text().await?, "À faire");

    task.click().await?;
    let detail_badge = app.driver.find(By::Css(DETAIL_BADGE)).await?;
    assert_eq!(detail_badge.text().await?, "À faire");
    assert_eq!(
        app.driver.find(By::Css(ADVANCE)).await?.text().await?,
        "Commencer"
    );

    assert_eq!(
        advance_and_read_status(&app.driver).await?,
        ("En cours".to_owned(), "Terminer".to_owned())
    );
    assert_eq!(
        advance_and_read_status(&app.driver).await?,
        ("Terminée".to_owned(), "Rouvrir".to_owned())
    );

    app.driver
        .find(By::Css(".task-detail-back"))
        .await?
        .click()
        .await?;
    assert!(
        app.driver.find_all(By::Css(TASK_ITEM)).await?.is_empty(),
        "a done task is not in the active list"
    );
    select_filter(&app.driver, "Terminées").await?;
    let task = app.driver.find(By::Css(TASK_ITEM)).await?;
    assert!(
        !task.find_all(By::Css(".task-done")).await?.is_empty(),
        "a done task looks done"
    );
    assert!(
        task.find(By::Css("input[type=checkbox]"))
            .await?
            .is_selected()
            .await?
    );

    task.click().await?;
    assert_eq!(
        advance_and_read_status(&app.driver).await?,
        ("À faire".to_owned(), "Commencer".to_owned())
    );

    app.shutdown().await
}
