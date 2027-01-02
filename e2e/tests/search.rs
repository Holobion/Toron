use thirtyfour::{By, Key, WebDriver, prelude::ElementQueryable};
use toron_e2e::{
    E2eError, TestApp,
    account::sign_up,
    devices::{two_devices, wait_for_indicator, wait_for_xpath},
    network::set_offline,
    page::{
        capture_task, click, open_and_wait_for, select_filter, task_containing, texts,
        wait_until_saved,
    },
};

/// Replaces the text of the search field with `typed`, key by key.
async fn search(driver: &WebDriver, typed: &str) -> Result<(), E2eError> {
    let field = driver.query(By::Css(".search-input")).first().await?;
    field.send_keys(Key::Escape + "").await?;
    field.send_keys(typed).await?;
    Ok(())
}

/// Opens the task titled `title` from a list.
async fn open_task(driver: &WebDriver, title: &str) -> Result<(), E2eError> {
    let task = driver.query(task_containing(title)).first().await?;
    task.click().await?;
    Ok(())
}

async fn wait_for_entry(driver: &WebDriver, content: &str) -> Result<(), E2eError> {
    driver
        .query(By::XPath(format!(
            "//li[@class='activity-entry' and contains(., \"{content}\")]"
        )))
        .first()
        .await?;
    Ok(())
}

async fn add_entry(driver: &WebDriver, content: &str) -> Result<(), E2eError> {
    driver
        .query(By::Css(".activity-input"))
        .first()
        .await?
        .send_keys(content)
        .await?;
    click(driver, ".activity-add").await?;
    wait_for_entry(driver, content).await
}

#[tokio::test(flavor = "multi_thread")]
async fn finds_tasks_by_title_and_activity_even_offline() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let driver = &app.driver;
    for title in ["Réserver l'hôtel", "Acheter des œufs", "Apprendre le C++"] {
        capture_task(driver, title, None, None).await?;
        driver.query(task_containing(title)).first().await?;
    }
    open_task(driver, "Réserver").await?;
    add_entry(driver, "Appelé la réception").await?;
    click(driver, ".task-detail-back").await?;

    for (typed, expected) in [
        ("HOTEL", "Réserver l'hôtel"),
        ("oeufs", "Acheter des œufs"),
        ("c++", "Apprendre le C++"),
        ("hotel reception", "Réserver l'hôtel"),
    ] {
        search(driver, typed).await?;
        assert_eq!(
            texts(driver, ".search-open .task-title").await?,
            [expected],
            "{typed}"
        );
    }
    assert_eq!(texts(driver, ".search-excerpt mark").await?, ["réception"]);

    search(driver, "% OR \"").await?;
    assert_eq!(
        texts(driver, ".search-empty").await?,
        ["Aucune tâche ne correspond."]
    );

    wait_until_saved(driver).await?;
    set_offline(driver, true).await?;
    search(driver, "reception").await?;
    open_task(driver, "Réserver").await?;
    wait_for_entry(driver, "Appelé la réception").await?;
    click(driver, ".task-detail-back").await?;
    assert_eq!(
        texts(driver, ".search-open .task-title").await?,
        ["Réserver l'hôtel"],
        "the results are still there when coming back"
    );
    set_offline(driver, false).await?;

    click(driver, ".search-clear").await?;
    assert!(texts(driver, ".search-results").await?.is_empty());
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn finished_and_abandoned_tasks_are_apart_and_deleted_ones_absent() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    let driver = &app.driver;
    for title in ["Devis ouvert", "Devis fini", "Devis laissé", "Devis effacé"] {
        capture_task(driver, title, None, None).await?;
        driver.query(task_containing(title)).first().await?;
    }
    open_task(driver, "Devis laissé").await?;
    click(driver, ".task-abandon").await?;
    driver.query(By::Css(".task-resume")).first().await?;
    click(driver, ".task-detail-back").await?;
    open_task(driver, "Devis effacé").await?;
    add_entry(driver, "Relance du devis").await?;
    click(driver, ".task-delete").await?;
    click(driver, ".task-delete-confirm").await?;

    search(driver, "devis").await?;
    driver
        .query(By::Css("input[aria-label='Terminer Devis fini']"))
        .first()
        .await?
        .click()
        .await?;
    driver
        .query(By::Css(".search-closed .task-done"))
        .first()
        .await?;
    assert_eq!(
        texts(driver, ".search-open .task-title").await?,
        ["Devis ouvert"]
    );
    let mut closed = texts(driver, ".search-closed .task-title").await?;
    closed.sort();
    assert_eq!(closed, ["Devis fini", "Devis laissé"]);

    select_filter(driver, "Terminées").await?;
    assert_eq!(
        texts(driver, ".task-title").await?,
        ["Devis fini"],
        "a filter leaves the search"
    );
    search(driver, "devis").await?;
    capture_task(driver, "Nouvelle idée", None, None).await?;
    driver
        .query(task_containing("Nouvelle idée"))
        .first()
        .await?;

    wait_until_saved(driver).await?;
    open_and_wait_for(
        driver,
        &app.url("/"),
        By::Css(".search-input"),
        app.startup_timeout(),
    )
    .await?;
    search(driver, "relance").await?;
    driver.query(By::Css(".search-empty")).first().await?;
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Compose stack: TORON_E2E_FRONTEND_URL=http://localhost:8000"]
async fn results_follow_what_the_other_device_writes() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let second = two_devices(&app).await?;
    wait_for_indicator(&app.driver, "up-to-date").await?;
    search(&second, "reception").await?;
    capture_task(&app.driver, "Réserver l'hôtel", None, None).await?;
    open_task(&app.driver, "Réserver").await?;
    add_entry(&app.driver, "Appelé la réception").await?;
    wait_for_xpath(
        &second,
        "//ul[@class='search-open']//*[contains(., \"Réserver l'hôtel\")]",
    )
    .await?;
    second.quit().await?;
    app.shutdown().await
}
