use thirtyfour::{By, Key};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    page::{create_todo_task, select_filter},
};

const TASK_ITEM: &str = "#tasks .task-item";

#[tokio::test(flavor = "multi_thread")]
async fn the_home_list_puts_doing_tasks_first_and_filters_by_status() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    create_todo_task(&app.driver, "Préparer la première tâche").await?;
    app.driver
        .find(By::Css(".quick-capture-button"))
        .await?
        .click()
        .await?;
    app.driver
        .find(By::Css(".quick-capture-input"))
        .await?
        .send_keys("Deuxième tâche" + Key::Enter)
        .await?;

    let captured = app.driver.find(By::Css(TASK_ITEM)).await?;
    assert!(captured.text().await?.contains("Deuxième tâche"));
    captured.click().await?;
    let advance = app.driver.find(By::Css(".task-detail-advance")).await?;
    assert_eq!(advance.text().await?, "Planifier");
    advance.click().await?;
    app.driver
        .find(By::Css(".task-detail-advance"))
        .await?
        .click()
        .await?;
    app.driver
        .find(By::Css(".task-detail-back"))
        .await?
        .click()
        .await?;
    select_filter(&app.driver, "À faire et en cours").await?;

    let items = app.driver.find_all(By::Css(TASK_ITEM)).await?;
    assert_eq!(items.len(), 2, "doing and todo tasks are both active");
    let first = items[0].text().await?;
    assert!(
        first.contains("Deuxième tâche") && first.contains("En cours"),
        "the doing task comes first: {first}"
    );

    items[0].focus().await?;
    items[0].send_keys(Key::Down).await?;
    let focused = app.driver.active_element().await?;
    assert!(
        focused.text().await?.contains("Préparer la première tâche"),
        "the arrow key moves the focus to the next task"
    );

    select_filter(&app.driver, "Backlog").await?;
    let empty = app.driver.find(By::Css(".task-list-empty")).await?;
    assert_eq!(empty.text().await?, "Le backlog est vide.");

    select_filter(&app.driver, "Terminées").await?;
    let empty = app.driver.find(By::Css(".task-list-empty")).await?;
    assert_eq!(empty.text().await?, "Aucune tâche terminée pour le moment.");

    app.shutdown().await
}
