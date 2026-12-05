use thirtyfour::{By, Key};
use toron_e2e::{E2eError, TestApp, page::open_and_wait_for};

const ADD_BUTTON: &str = ".quick-capture-button";
const INPUT: &str = ".quick-capture-input";
const TASK_ITEMS: &str = "#tasks .task-item";

#[tokio::test(flavor = "multi_thread")]
async fn a_captured_task_appears_in_the_list() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let add_button = open_and_wait_for(
        &app.driver,
        &app.url("/"),
        By::Css(ADD_BUTTON),
        app.startup_timeout(),
    )
    .await?;
    let initial_count = app.driver.find_all(By::Css(TASK_ITEMS)).await?.len();

    add_button.click().await?;
    let input = app.driver.find(By::Css(INPUT)).await?;
    input.send_keys("Écrire le rapport" + Key::Enter).await?;

    let tasks = app.driver.find_all(By::Css(TASK_ITEMS)).await?;
    assert_eq!(tasks.len(), initial_count + 1);
    let titles = task_texts(&tasks).await?;
    assert!(
        titles
            .iter()
            .any(|title| title.contains("Écrire le rapport"))
    );
    assert!(
        app.driver.find_all(By::Css(INPUT)).await?.is_empty(),
        "the form closes after adding"
    );
    assert!(
        !app.driver.find_all(By::Css(ADD_BUTTON)).await?.is_empty(),
        "the add button is back"
    );

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn an_empty_title_is_rejected_with_a_message() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let add_button = open_and_wait_for(
        &app.driver,
        &app.url("/"),
        By::Css(ADD_BUTTON),
        app.startup_timeout(),
    )
    .await?;
    let initial_count = app.driver.find_all(By::Css(TASK_ITEMS)).await?.len();

    add_button.click().await?;
    let input = app.driver.find(By::Css(INPUT)).await?;
    input.send_keys("   " + Key::Enter).await?;

    let alert = app.driver.find(By::Css(".quick-capture-error")).await?;
    assert_eq!(alert.text().await?, "Le titre ne peut pas être vide.");
    assert_eq!(
        app.driver.find_all(By::Css(TASK_ITEMS)).await?.len(),
        initial_count,
        "no task is created"
    );

    app.shutdown().await
}

async fn task_texts(tasks: &[thirtyfour::WebElement]) -> Result<Vec<String>, E2eError> {
    let mut titles = Vec::with_capacity(tasks.len());
    for task in tasks {
        titles.push(task.text().await?);
    }
    Ok(titles)
}
