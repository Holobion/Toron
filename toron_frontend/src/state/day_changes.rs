use super::TaskStore;

/// Keeps [`TaskStore::today`] current while the app stays open past midnight. Never returns.
#[cfg(target_arch = "wasm32")]
pub async fn follow(store: TaskStore) {
    use std::time::Duration;
    const CHECK_INTERVAL: Duration = Duration::from_secs(30);
    loop {
        crate::sync::sleep(CHECK_INTERVAL).await;
        store.refresh_today();
    }
}

/// Native builds do not follow the calendar yet.
#[cfg(not(target_arch = "wasm32"))]
pub async fn follow(_store: TaskStore) {
    std::future::pending::<()>().await;
}
