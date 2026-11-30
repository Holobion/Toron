use thirtyfour::By;
use toron_e2e::{E2eError, TestApp, page::open_and_wait_for};

#[tokio::test(flavor = "multi_thread")]
async fn home_page_shows_the_task_list() -> Result<(), E2eError> {
    let app = TestApp::start().await?;

    let heading = open_and_wait_for(
        &app.driver,
        &app.url("/"),
        By::Css("#tasks h2"),
        app.startup_timeout(),
    )
    .await?;
    assert_eq!(heading.text().await?, "Mes tâches");

    let tasks = app.driver.find_all(By::Css("#tasks .task-item")).await?;
    assert!(
        !tasks.is_empty(),
        "the seeded task list should not be empty"
    );
    assert!(tasks[0].is_displayed().await?);

    app.shutdown().await
}
