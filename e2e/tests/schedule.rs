use thirtyfour::{By, WebDriver};
use toron_e2e::{
    E2eError, TestApp,
    account::{sign_up, wait_for},
    page::{capture_task, fill_field, select_filter, task_containing, wait_until_saved},
};

async fn click(driver: &WebDriver, css: &str) -> Result<(), E2eError> {
    driver.find(By::Css(css)).await?.click().await?;
    Ok(())
}

async fn detail_schedule(driver: &WebDriver) -> Result<String, E2eError> {
    Ok(driver
        .find(By::Css(".task-detail-schedule"))
        .await?
        .text()
        .await?)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_capture_takes_an_optional_time_or_date() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;

    for (title, date, time, label) in [
        (
            "Appeler le garage",
            None,
            Some("23:59"),
            "aujourd'hui à 23:59",
        ),
        (
            "Rendre le dossier",
            Some("2099-01-08"),
            None,
            "pour le jeu. 8 janv. 2099",
        ),
        (
            "Voir le dentiste",
            Some("2099-01-08"),
            Some("09:30"),
            "jeu. 8 janv. 2099 à 09:30",
        ),
    ] {
        capture_task(&app.driver, title, date, time).await?;
        select_filter(&app.driver, "Backlog").await?;
        let item = app.driver.find(task_containing(title)).await?;
        let text = item.text().await?;
        assert!(text.contains(label), "{title}: {text}");
    }

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn the_schedule_is_edited_on_the_task_page_and_kept() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    capture_task(&app.driver, "Atelier", None, None).await?;
    app.driver
        .find(task_containing("Atelier"))
        .await?
        .click()
        .await?;
    assert_eq!(detail_schedule(&app.driver).await?, "Quand : sans date");

    click(&app.driver, ".task-detail-edit").await?;
    fill_field(&app.driver, ".schedule-kind", "window").await?;
    fill_field(&app.driver, ".schedule-start", "2099-01-08T14:00").await?;
    fill_field(&app.driver, ".schedule-end", "2099-01-08T13:00").await?;
    click(&app.driver, ".task-edit-save").await?;
    let alert = app.driver.find(By::Css(".task-edit-error")).await?;
    assert_eq!(alert.text().await?, "La fin doit être après le début.");

    fill_field(&app.driver, ".schedule-end", "2099-01-08T15:30").await?;
    click(&app.driver, ".task-edit-save").await?;
    let expected = "Quand : jeu. 8 janv. 2099, 14:00 – 15:30";
    assert_eq!(detail_schedule(&app.driver).await?, expected);

    wait_until_saved(&app.driver).await?;
    app.driver.refresh().await?;
    wait_for(&app.driver, ".task-detail-schedule").await?;
    assert_eq!(detail_schedule(&app.driver).await?, expected);

    app.shutdown().await
}
