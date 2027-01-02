use thirtyfour::{By, WebDriver};
use toron_e2e::{
    E2eError, TestApp,
    account::{sign_up, wait_for},
    page::{capture_task, fill_field, select_filter, task_containing, wait_until_saved},
};

async fn detail_priority(driver: &WebDriver) -> Result<String, E2eError> {
    Ok(driver
        .find(By::Css(".task-detail-priority"))
        .await?
        .text()
        .await?)
}

#[tokio::test(flavor = "multi_thread")]
async fn the_priority_is_shown_on_cards_and_edited_on_the_task_page() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    capture_task(&app.driver, "Payer le loyer", None, None).await?;
    select_filter(&app.driver, "Backlog").await?;

    let item = app.driver.find(task_containing("Payer le loyer")).await?;
    let priority = item.find(By::Css(".task-priority")).await?;
    assert_eq!(priority.text().await?, "P3", "the default priority");

    item.click().await?;
    assert_eq!(detail_priority(&app.driver).await?, "Priorité : P3");
    app.driver
        .find(By::Css(".task-detail-edit"))
        .await?
        .click()
        .await?;
    fill_field(&app.driver, ".priority-select", "p1").await?;
    app.driver
        .find(By::Css(".task-edit-save"))
        .await?
        .click()
        .await?;
    assert_eq!(detail_priority(&app.driver).await?, "Priorité : P1");

    wait_until_saved(&app.driver).await?;
    app.driver.refresh().await?;
    wait_for(&app.driver, ".task-detail-priority").await?;
    assert_eq!(detail_priority(&app.driver).await?, "Priorité : P1");

    app.shutdown().await
}
