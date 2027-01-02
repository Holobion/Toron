use std::time::Duration;
use thirtyfour::{WebDriver, prelude::ElementQueryable};
use tokio::time::sleep;
use toron_e2e::{
    E2eError, TestApp,
    account::{sign_up, wait_for},
    clock::set_local_hour,
    devices::{two_devices, wait_for_indicator, wait_for_task, wait_for_xpath},
    notifications::{
        Answer, answer_permission, click_latest_notification, record_notifications,
        shown_notifications, wait_for_notifications,
    },
    page::{
        browser_day, browser_time, capture_task, click, task_containing, texts, wait_until_saved,
    },
};

/// Longer than an open page takes to show a reminder that is due.
const LONG_ENOUGH_TO_BE_SHOWN: Duration = Duration::from_secs(20);

/// Captures a task planned for the current minute.
async fn capture_for_now(driver: &WebDriver, title: &str) -> Result<(), E2eError> {
    let (day, time) = (browser_day(driver, 0).await?, browser_time(driver).await?);
    capture_task(driver, title, Some(&day), Some(&time)).await?;
    driver.query(task_containing(title)).first().await?;
    wait_until_saved(driver).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_is_reminded_at_its_time_once_allowed() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    record_notifications(driver).await?;
    set_local_hour(driver, 10).await?;
    sign_up(&app).await?;
    assert!(
        texts(driver, ".reminder-settings span").await?[0].contains("ouvert dans un onglet"),
        "the limit is said before the user is asked"
    );
    capture_for_now(driver, "Appeler Léa").await?;
    answer_permission(driver, Answer::Allow).await?;
    click(driver, ".reminder-enable").await?;
    wait_for_xpath(driver, "//*[contains(., 'Rappels activés')]").await?;
    assert!(texts(driver, ".reminder-enable").await?.is_empty());

    let shown = wait_for_notifications(driver, 1).await?;
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].title, "Appeler Léa");
    assert!(shown[0].body.starts_with("Prévue à 10:"), "{shown:?}");

    click_latest_notification(driver).await?;
    wait_for(driver, ".task-detail-back").await?;
    assert!(driver.current_url().await?.path().starts_with("/tasks/"));

    wait_until_saved(driver).await?;
    driver.refresh().await?;
    wait_for(driver, ".task-detail-back").await?;
    sleep(LONG_ENOUGH_TO_BE_SHOWN).await;
    assert_eq!(shown_notifications(driver).await?, shown, "shown only once");
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn the_evening_reminder_leads_to_the_ritual() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    record_notifications(driver).await?;
    set_local_hour(driver, 19).await?;
    sign_up(&app).await?;
    answer_permission(driver, Answer::Allow).await?;
    capture_task(driver, "Ranger le garage", None, None).await?;
    driver
        .query(task_containing("Ranger le garage"))
        .first()
        .await?;

    let shown = wait_for_notifications(driver, 1).await?;
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].title, "Prépare ta journée de demain");
    assert!(shown[0].body.starts_with("1 tâche sans date"), "{shown:?}");
    click_latest_notification(driver).await?;
    wait_for(driver, "#planning section").await?;
    assert_eq!(driver.current_url().await?.path(), "/planification");
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refusal_leaves_the_app_usable() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    record_notifications(driver).await?;
    set_local_hour(driver, 10).await?;
    sign_up(&app).await?;
    answer_permission(driver, Answer::Refuse).await?;
    click(driver, ".reminder-enable").await?;
    wait_for_xpath(driver, "//*[contains(., 'Rappels bloqués')]").await?;
    capture_for_now(driver, "Sans rappel").await?;
    sleep(LONG_ENOUGH_TO_BE_SHOWN).await;
    assert!(shown_notifications(driver).await?.is_empty());
    assert!(texts(driver, "[role=alert]").await?.is_empty());
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn two_tabs_show_a_reminder_once() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    record_notifications(driver).await?;
    set_local_hour(driver, 10).await?;
    sign_up(&app).await?;
    capture_for_now(driver, "Une seule fois").await?;

    let first = driver.window().await?;
    let second = driver.new_tab().await?;
    driver.switch_to_window(second).await?;
    record_notifications(driver).await?;
    set_local_hour(driver, 10).await?;
    driver.goto(&app.url("/")).await?;
    wait_for_task(driver, "Une seule fois").await?;
    answer_permission(driver, Answer::Allow).await?;
    driver.switch_to_window(first).await?;

    wait_for_notifications(driver, 1).await?;
    sleep(LONG_ENOUGH_TO_BE_SHOWN).await;
    assert_eq!(shown_notifications(driver).await?.len(), 1);
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn a_reminder_shown_on_one_device_is_not_shown_on_the_other() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let driver = &app.driver;
    record_notifications(driver).await?;
    set_local_hour(driver, 10).await?;
    let second = two_devices(&app).await?;
    record_notifications(&second).await?;
    set_local_hour(&second, 10).await?;
    wait_for_indicator(driver, "up-to-date").await?;
    answer_permission(driver, Answer::Allow).await?;
    capture_for_now(driver, "Un seul appareil").await?;
    assert_eq!(wait_for_notifications(driver, 1).await?.len(), 1);
    wait_for_indicator(driver, "up-to-date").await?;

    answer_permission(&second, Answer::Allow).await?;
    second.refresh().await?;
    wait_for_task(&second, "Un seul appareil").await?;
    sleep(LONG_ENOUGH_TO_BE_SHOWN).await;
    assert!(shown_notifications(&second).await?.is_empty());

    second.quit().await?;
    app.shutdown().await
}
