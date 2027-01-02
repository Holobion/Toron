use std::time::Duration;
use thirtyfour::{By, WebDriver, prelude::ElementQueryable};
use toron_e2e::{
    E2eError, TestApp,
    account::{TEST_PASSWORD, sign_up, submit_credentials, wait_for},
    network::set_offline,
    page::{capture_task, fill_field, select_filter, task_containing, wait_until_saved},
};

const SYNC_TIMEOUT: Duration = Duration::from_secs(45);
const POLL: Duration = Duration::from_millis(300);

async fn wait_for_task(driver: &WebDriver, title: &str) -> Result<(), E2eError> {
    driver
        .query(task_containing(title))
        .wait(SYNC_TIMEOUT, POLL)
        .first()
        .await?;
    Ok(())
}

async fn wait_for_xpath(driver: &WebDriver, xpath: &str) -> Result<(), E2eError> {
    driver
        .query(By::XPath(xpath))
        .wait(SYNC_TIMEOUT, POLL)
        .first()
        .await?;
    Ok(())
}

async fn wait_for_indicator(driver: &WebDriver, state: &str) -> Result<(), E2eError> {
    driver
        .query(By::Css(format!("#sync-indicator[data-state={state}]")))
        .wait(SYNC_TIMEOUT, POLL)
        .first()
        .await?;
    Ok(())
}

async fn sign_in(driver: &WebDriver, url: &str, email: &str) -> Result<(), E2eError> {
    driver.goto(url).await?;
    wait_for(driver, "#auth-form input[name=email]").await?;
    submit_credentials(driver, email, TEST_PASSWORD).await?;
    wait_for(driver, "#tasks h2").await
}

/// Signs up on the first device and signs in as the same user on a second one.
async fn two_devices(app: &TestApp) -> Result<WebDriver, E2eError> {
    let user = sign_up(app).await?;
    let second = app.second_session().await?;
    sign_in(&second, &app.url("/connexion"), &user.email).await?;
    Ok(second)
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn a_change_on_one_device_shows_on_the_other() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let second = two_devices(&app).await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;

    capture_task(&app.driver, "Venue du premier appareil", None, None).await?;

    select_filter(&second, "Backlog").await?;
    wait_for_task(&second, "Venue du premier appareil").await?;
    wait_until_saved(&app.driver).await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;

    second.quit().await?;
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn changes_made_offline_are_uploaded_when_the_connection_returns() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let second = two_devices(&app).await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;

    set_offline(&app.driver, true).await?;
    wait_for_indicator(&app.driver, "offline").await?;
    capture_task(&app.driver, "Écrite hors ligne", None, None).await?;
    select_filter(&app.driver, "Backlog").await?;
    wait_for_task(&app.driver, "Écrite hors ligne").await?;
    wait_for_xpath(
        &app.driver,
        "//*[@id='sync-indicator' and contains(., '1 modification en attente')]",
    )
    .await?;
    wait_for_xpath(
        &app.driver,
        "//*[contains(@class, 'task-item') and contains(., 'Écrite hors ligne') and contains(., 'en attente de synchronisation')]",
    )
    .await?;

    select_filter(&second, "Backlog").await?;
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert!(
        second
            .find_all(task_containing("Écrite hors ligne"))
            .await?
            .is_empty(),
        "the other device sees nothing while the first is offline"
    );

    set_offline(&app.driver, false).await?;
    wait_for_task(&second, "Écrite hors ligne").await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;
    wait_for_xpath(
        &app.driver,
        "//*[contains(@class, 'task-item') and contains(., 'Écrite hors ligne') and contains(., 'synchronisée')]",
    )
    .await?;

    second.quit().await?;
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn the_schedule_and_priority_of_a_task_reach_the_other_device_and_back()
-> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let second = two_devices(&app).await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;

    capture_task(
        &app.driver,
        "Rendez-vous",
        Some("2099-01-08"),
        Some("14:00"),
    )
    .await?;
    select_filter(&second, "Backlog").await?;
    wait_for_task(&second, "jeu. 8 janv. 2099 à 14:00").await?;

    second
        .find(task_containing("Rendez-vous"))
        .await?
        .click()
        .await?;
    second
        .find(By::Css(".task-detail-edit"))
        .await?
        .click()
        .await?;
    fill_field(&second, ".schedule-kind", "whenever").await?;
    fill_field(&second, ".priority-select", "p1").await?;
    second
        .find(By::Css(".task-edit-save"))
        .await?
        .click()
        .await?;
    app.driver
        .query(By::XPath(
            "//*[contains(@class, 'task-item') and contains(., 'Rendez-vous') and contains(., 'P1') and not(contains(., '2099'))]",
        ))
        .wait(SYNC_TIMEOUT, POLL)
        .first()
        .await?;

    second.quit().await?;
    app.shutdown().await
}
