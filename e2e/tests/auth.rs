use thirtyfour::By;
use toron_e2e::{
    E2eError, TestApp,
    account::{TEST_PASSWORD, post_from_page, sign_out, sign_up, submit_credentials, wait_for},
    page::{create_todo_task, open_and_wait_for},
};

const TASK_ITEM: &str = "#tasks .task-item";

#[tokio::test(flavor = "multi_thread")]
async fn a_user_signs_up_signs_out_and_signs_in_again() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let user = sign_up(&app).await?;
    assert!(app.driver.find_all(By::Css(TASK_ITEM)).await?.is_empty());
    let account = app.driver.find(By::Css(".navbar-email")).await?;
    assert_eq!(account.text().await?, user.email);

    sign_out(&app.driver).await?;
    assert_eq!(app.driver.current_url().await?.path(), "/connexion");
    assert!(app.driver.find_all(By::Css("#sign-out")).await?.is_empty());

    submit_credentials(&app.driver, &user.email, TEST_PASSWORD).await?;
    wait_for(&app.driver, "#tasks h2").await?;
    assert_eq!(app.driver.current_url().await?.path(), "/");
    assert!(app.driver.find_all(By::Css(TASK_ITEM)).await?.is_empty());

    sign_out(&app.driver).await?;
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn signed_out_visitors_are_sent_to_the_sign_in_page() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    open_and_wait_for(
        &app.driver,
        &app.url("/tasks/some-task"),
        By::Css("#sign-in #auth-form"),
        app.startup_timeout(),
    )
    .await?;
    assert_eq!(app.driver.current_url().await?.path(), "/connexion");
    assert!(app.driver.find_all(By::Css("#tasks")).await?.is_empty());

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_password_is_refused_without_saying_why() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let user = sign_up(&app).await?;
    sign_out(&app.driver).await?;

    submit_credentials(&app.driver, &user.email, "pas-le-bon-mot-de-passe").await?;
    wait_for(&app.driver, ".auth-error").await?;
    let error = app.driver.find(By::Css(".auth-error")).await?;
    assert_eq!(
        error.text().await?,
        "Adresse e-mail ou mot de passe incorrect."
    );
    assert_eq!(app.driver.current_url().await?.path(), "/connexion");

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_too_short_password_is_refused_before_sending() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    open_and_wait_for(
        &app.driver,
        &app.url("/inscription"),
        By::Css("#auth-form"),
        app.startup_timeout(),
    )
    .await?;
    submit_credentials(&app.driver, "court@example.org", "court").await?;
    let error = app.driver.find(By::Css(".auth-error")).await?;
    assert_eq!(
        error.text().await?,
        "Le mot de passe doit contenir au moins 12 caractères."
    );

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn one_users_tasks_are_not_shown_to_the_next_user_of_the_device() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    create_todo_task(&app.driver, "Tâche privée").await?;
    assert_eq!(app.driver.find_all(By::Css(TASK_ITEM)).await?.len(), 1);
    sign_out(&app.driver).await?;

    let second = sign_up(&app).await?;
    assert!(
        app.driver.find_all(By::Css(TASK_ITEM)).await?.is_empty(),
        "{} must not see the first user's task",
        second.email
    );

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_reload_keeps_the_user_signed_in_with_a_working_refresh_cookie() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    let user = sign_up(&app).await?;

    app.driver.refresh().await?;
    wait_for(&app.driver, "#tasks h2").await?;

    let account = app.driver.find(By::Css(".navbar-email")).await?;
    assert_eq!(account.text().await?, user.email);
    assert_eq!(post_from_page(&app.driver, "/api/auth/refresh").await?, 200);

    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn signing_out_revokes_the_refresh_cookie() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;

    sign_out(&app.driver).await?;

    assert_eq!(post_from_page(&app.driver, "/api/auth/refresh").await?, 401);
    app.shutdown().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_ended_by_the_server_signs_out_at_the_next_start() -> Result<(), E2eError> {
    let app = TestApp::start().await?;
    sign_up(&app).await?;
    assert_eq!(post_from_page(&app.driver, "/api/auth/logout").await?, 204);

    app.driver.refresh().await?;

    wait_for(&app.driver, "#sign-in #auth-form").await?;
    assert_eq!(app.driver.current_url().await?.path(), "/connexion");
    app.shutdown().await
}
