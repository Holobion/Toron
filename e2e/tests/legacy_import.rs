use std::time::Duration;
use thirtyfour::{By, prelude::ElementQueryable};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    page::{select_filter, wait_until_saved},
};

const TASK_ID: &str = "3c1f1f0e-0d0b-4c53-9f6e-1d1b0f3a7a11";
const ENTRY_ID: &str = "7a2b6c5d-1e2f-4a3b-8c4d-5e6f7a8b9c0d";

/// Saves one task and one activity entry the way the first versions of the app did.
async fn seed_old_browser_data(app: &TestApp) -> Result<(), E2eError> {
    let script = format!(
        "localStorage.setItem('toron.tasks.v1', JSON.stringify([{{id:'{TASK_ID}',title:'Tâche d\\'avant',description:'',status:'todo',created_at:1000,updated_at:1000,deleted_at:null,sync_status:'pending'}}]));
         localStorage.setItem('toron.contributions.v1', JSON.stringify([{{id:'{ENTRY_ID}',task_id:'{TASK_ID}',content:'Entrée d\\'avant',created_at:1000,updated_at:1000,deleted_at:null,sync_status:'pending'}}]));"
    );
    app.driver.execute(script, vec![]).await?;
    Ok(())
}

async fn open_home_with_old_data(app: &TestApp) -> Result<(), E2eError> {
    sign_up(app).await?;
    seed_old_browser_data(app).await?;
    wait_until_saved(&app.driver).await?;
    app.driver.refresh().await?;
    app.driver
        .query(By::Css(".legacy-import"))
        .wait(Duration::from_secs(20), Duration::from_millis(200))
        .first()
        .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn old_browser_data_can_be_imported_once() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    open_home_with_old_data(&app).await?;
    let offer = app
        .driver
        .find(By::Css(".legacy-import"))
        .await?
        .text()
        .await?;
    assert!(offer.contains("1 tâche et 1 entrée"), "the offer: {offer}");

    app.driver
        .find(By::Css(".legacy-import-accept"))
        .await?
        .click()
        .await?;

    assert!(
        app.driver
            .find_all(By::Css(".legacy-import"))
            .await?
            .is_empty()
    );
    select_filter(&app.driver, "À faire et en cours").await?;
    let items = app.driver.find_all(By::Css("#tasks .task-item")).await?;
    assert_eq!(items.len(), 1);
    assert!(items[0].text().await?.contains("Tâche d'avant"));
    items[0].click().await?;
    let entry = app
        .driver
        .query(By::Css(".activity-content"))
        .wait(Duration::from_secs(10), Duration::from_millis(200))
        .first()
        .await?;
    assert_eq!(entry.text().await?, "Entrée d'avant");

    wait_until_saved(&app.driver).await?;
    app.driver.refresh().await?;
    app.driver
        .query(By::Css(".activity-content"))
        .wait(Duration::from_secs(20), Duration::from_millis(200))
        .first()
        .await?;
    app.driver.goto(app.url("/")).await?;
    app.driver
        .query(By::Css("#tasks h2"))
        .wait(Duration::from_secs(20), Duration::from_millis(200))
        .first()
        .await?;
    assert!(
        app.driver
            .find_all(By::Css(".legacy-import"))
            .await?
            .is_empty(),
        "the offer is not made again"
    );

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn declining_the_offer_imports_nothing() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    open_home_with_old_data(&app).await?;

    app.driver
        .find(By::Css(".legacy-import-decline"))
        .await?
        .click()
        .await?;

    assert!(
        app.driver
            .find_all(By::Css(".legacy-import"))
            .await?
            .is_empty()
    );
    select_filter(&app.driver, "À faire et en cours").await?;
    assert!(
        app.driver
            .find_all(By::Css("#tasks .task-item"))
            .await?
            .is_empty()
    );

    app.shutdown().await
}
