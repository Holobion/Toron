use thirtyfour::By;
use toron_e2e::{E2eError, TestApp, account::sign_up};

#[tokio::test(flavor = "multi_thread")]
async fn a_new_account_starts_with_an_empty_task_list() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;

    let heading = app.driver.find(By::Css("#tasks h2")).await?;
    assert_eq!(heading.text().await?, "Mes tâches");
    assert!(
        app.driver
            .find_all(By::Css("#tasks .task-item"))
            .await?
            .is_empty(),
        "no sample task for a new account"
    );
    let empty = app.driver.find(By::Css(".task-list-empty")).await?;
    assert!(empty.is_displayed().await?);

    app.shutdown().await
}
