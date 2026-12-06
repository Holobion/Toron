use thirtyfour::By;
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    page::{create_todo_task, select_filter},
};

const CHECKBOX: &str = "#tasks .task-item input[type=checkbox]";

#[tokio::test(flavor = "multi_thread")]
async fn a_change_made_in_the_list_is_seen_by_the_detail_view_and_back() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    create_todo_task(&app.driver, "Préparer la première tâche").await?;
    let checkbox = app.driver.find(By::Css(CHECKBOX)).await?;
    assert!(!checkbox.is_selected().await?);

    checkbox.click().await?;
    assert!(
        app.driver
            .find_all(By::Css(".task-detail-view"))
            .await?
            .is_empty(),
        "toggling must not open the detail view"
    );
    assert!(
        app.driver.find_all(By::Css(CHECKBOX)).await?.is_empty(),
        "a done task leaves the active list"
    );
    let empty = app.driver.find(By::Css(".task-list-empty")).await?;
    assert!(empty.text().await?.contains("Rien à faire"));

    select_filter(&app.driver, "Terminées").await?;
    let checkbox = app.driver.find(By::Css(CHECKBOX)).await?;
    assert!(
        checkbox.is_selected().await?,
        "the done list shows the task as done"
    );

    app.driver
        .find(By::Css("#tasks .task-item"))
        .await?
        .click()
        .await?;
    let detail = app.driver.find(By::Css(".task-detail-card")).await?;
    assert!(detail.text().await?.contains("Terminée"));

    app.driver
        .find(By::Css(".task-detail-back"))
        .await?
        .click()
        .await?;
    let checkbox = app.driver.find(By::Css(CHECKBOX)).await?;
    assert!(
        checkbox.is_selected().await?,
        "the filter and the change survive the navigation"
    );

    checkbox.click().await?;
    assert!(app.driver.find_all(By::Css(CHECKBOX)).await?.is_empty());
    select_filter(&app.driver, "À faire et en cours").await?;
    let checkbox = app.driver.find(By::Css(CHECKBOX)).await?;
    assert!(
        !checkbox.is_selected().await?,
        "unchecking sets the task back to todo"
    );

    app.shutdown().await
}
