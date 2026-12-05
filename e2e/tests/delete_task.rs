use thirtyfour::By;
use toron_e2e::{E2eError, TestApp, page::open_and_wait_for};

const TASK_ITEM: &str = "#tasks .task-item";

#[tokio::test(flavor = "multi_thread")]
async fn a_deleted_task_disappears_after_confirmation() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let task = open_and_wait_for(
        &app.driver,
        &app.url("/"),
        By::Css(TASK_ITEM),
        app.startup_timeout(),
    )
    .await?;
    let initial_count = app.driver.find_all(By::Css(TASK_ITEM)).await?.len();
    task.click().await?;

    app.driver
        .find(By::Css(".task-delete"))
        .await?
        .click()
        .await?;
    let dialog = app
        .driver
        .find(By::Css(".task-delete-confirmation"))
        .await?;
    assert!(dialog.text().await?.contains("Supprimer cette tâche ?"));

    app.driver
        .find(By::Css(".task-delete-cancel"))
        .await?
        .click()
        .await?;
    assert!(
        app.driver
            .find_all(By::Css(".task-delete-confirmation"))
            .await?
            .is_empty(),
        "cancelling closes the confirmation"
    );
    assert!(
        !app.driver
            .find_all(By::Css(".task-detail-card"))
            .await?
            .is_empty()
    );

    app.driver
        .find(By::Css(".task-delete"))
        .await?
        .click()
        .await?;
    app.driver
        .find(By::Css(".task-delete-confirm"))
        .await?
        .click()
        .await?;

    assert!(
        app.driver
            .find_all(By::Css(".task-detail-card"))
            .await?
            .is_empty()
    );
    let remaining = app.driver.find_all(By::Css(TASK_ITEM)).await?.len();
    assert_eq!(remaining, initial_count - 1);

    app.shutdown().await
}
