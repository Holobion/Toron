use super::bridge::{load_bridge, RawDatabase};
use crate::sync::{
    ConnectionStatus, DatabaseError, LocalDatabase, LocalSchema, QueueStatus, SqlStatement,
    QUEUE_STATUS_QUERY,
};
use dioxus::prelude::*;
use js_sys::{Array, Function, Promise};
use std::{future::Future, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::future_to_promise;

/// The folder of the bundled PowerSync bridge and worker, served as an asset (see `powersync_bridge/`).
const BRIDGE_FOLDER: Asset = asset!("/assets/powersync", AssetOptions::folder());

/// A stop function returned by a watch: calling it ends the subscription.
pub struct Subscription {
    stop: Function,
    _callbacks: Vec<Closure<dyn FnMut(JsValue)>>,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let _ = self.stop.call0(&JsValue::NULL);
    }
}

/// The local SQLite database of one user, kept in the browser's private file system by the
/// PowerSync web SDK and called through the JavaScript bridge.
#[derive(Clone)]
pub struct WebDatabase {
    raw: Rc<RawDatabase>,
}

fn message_of(error: &JsValue) -> String {
    error
        .dyn_ref::<js_sys::Error>()
        .map(|error| String::from(error.message()))
        .or_else(|| error.as_string())
        .unwrap_or_else(|| "unknown error".to_owned())
}

fn rejected(error: JsValue) -> DatabaseError {
    DatabaseError::Rejected {
        reason: message_of(&error),
    }
}

impl WebDatabase {
    /// Opens (creating it when needed) the database stored under `file_name`, with `schema`.
    ///
    /// Returns [`DatabaseError::Unavailable`] when the bridge cannot be loaded or the browser
    /// refuses the storage.
    pub async fn open(file_name: &str, schema: &LocalSchema) -> Result<Self, DatabaseError> {
        let folder = BRIDGE_FOLDER.to_string();
        let bridge = load_bridge(&format!("{folder}/bridge.js"))
            .await
            .map_err(|_| DatabaseError::Unavailable)?;
        let worker_url = format!("{folder}/worker/worker.js");
        let raw = bridge
            .open_database(file_name, &schema.to_json(), &absolute(&worker_url))
            .await
            .map_err(|_| DatabaseError::Unavailable)?;
        Ok(Self { raw: Rc::new(raw) })
    }

    /// Calls `on_rows` with the rows of `query` (as a JSON array) now and whenever one of `tables`
    /// changes, and `on_error` when the query fails. Stops when the returned handle is dropped.
    pub fn watch(
        &self,
        query: &SqlStatement,
        tables: &[&str],
        mut on_rows: impl FnMut(String) + 'static,
        mut on_error: impl FnMut(String) + 'static,
    ) -> Subscription {
        let on_rows = Closure::<dyn FnMut(JsValue)>::new(move |rows: JsValue| {
            if let Some(json) = rows.as_string() {
                on_rows(json);
            }
        });
        let on_error = Closure::<dyn FnMut(JsValue)>::new(move |error: JsValue| {
            on_error(message_of(&error));
        });
        let table_names: Array = tables
            .iter()
            .map(|table| JsValue::from_str(table))
            .collect();
        let stop = self.raw.watch(
            query.sql,
            &query.params_json(),
            &table_names,
            on_rows.as_ref().unchecked_ref(),
            on_error.as_ref().unchecked_ref(),
        );
        Subscription {
            stop,
            _callbacks: vec![on_rows, on_error],
        }
    }

    /// Calls `on_status` with the connection status now and whenever it changes. Stops when the
    /// returned handle is dropped.
    pub fn watch_status(
        &self,
        mut on_status: impl FnMut(ConnectionStatus) + 'static,
    ) -> Subscription {
        let callback = Closure::<dyn FnMut(JsValue)>::new(move |status: JsValue| {
            if let Some(status) = status
                .as_string()
                .and_then(|json| serde_json::from_str(&json).ok())
            {
                on_status(status);
            }
        });
        let stop = self.raw.watch_status(callback.as_ref().unchecked_ref());
        Subscription {
            stop,
            _callbacks: vec![callback],
        }
    }

    /// Watches the upload queue and the recorded failures.
    pub fn watch_queue(&self, mut on_queue: impl FnMut(QueueStatus) + 'static) -> Subscription {
        self.watch(
            &SqlStatement::new(QUEUE_STATUS_QUERY, Vec::new()),
            &["ps_crud", "upload_failures"],
            move |json| {
                if let Some(queue) = serde_json::from_str::<Vec<QueueStatus>>(&json)
                    .ok()
                    .and_then(|rows| rows.into_iter().next())
                {
                    on_queue(queue);
                }
            },
            |_| {},
        )
    }

    /// Connects to the PowerSync service at `endpoint` and syncs in the background.
    /// `fetch_token` returns the bearer token (or nothing when there is none), and
    /// `upload` sends one transaction of local changes (as a JSON array) to the backend and fails
    /// to have it retried.
    ///
    /// Returns [`DatabaseError::Unavailable`] when the connection cannot be set up.
    pub async fn connect<T, U>(
        &self,
        endpoint: &str,
        fetch_token: impl Fn() -> T + 'static,
        upload: impl Fn(String) -> U + 'static,
        retry_delay_ms: u32,
    ) -> Result<(), DatabaseError>
    where
        T: Future<Output = Option<String>> + 'static,
        U: Future<Output = Result<(), ()>> + 'static,
    {
        let fetch_token = Closure::<dyn Fn() -> Promise>::new(move || {
            let token = fetch_token();
            future_to_promise(
                async move { Ok(token.await.map_or(JsValue::UNDEFINED, JsValue::from)) },
            )
        });
        let upload = Closure::<dyn Fn(String) -> Promise>::new(move |json: String| {
            let outcome = upload(json);
            future_to_promise(async move {
                outcome
                    .await
                    .map(|()| JsValue::UNDEFINED)
                    .map_err(|()| JsValue::from_str("upload failed, retrying later"))
            })
        });
        let result = self
            .raw
            .connect(
                endpoint,
                fetch_token.as_ref().unchecked_ref(),
                upload.as_ref().unchecked_ref(),
                f64::from(retry_delay_ms),
            )
            .await;
        // The SDK keeps calling both closures for as long as it stays connected.
        fetch_token.forget();
        upload.forget();
        result.map_err(|_| DatabaseError::Unavailable)
    }

    /// Stops syncing; local data is kept.
    pub async fn disconnect(&self) {
        let _ = self.raw.disconnect().await;
    }

    /// Stops syncing and closes the database.
    pub async fn close(&self) {
        let _ = self.raw.close().await;
    }
}

/// Makes `path` absolute against the page, as workers need a full URL.
fn absolute(path: &str) -> String {
    web_sys::window()
        .and_then(|window| window.location().origin().ok())
        .map_or_else(|| path.to_owned(), |origin| format!("{origin}{path}"))
}

impl LocalDatabase for WebDatabase {
    async fn execute_batch(&self, statements: &[SqlStatement]) -> Result<(), DatabaseError> {
        let json = serde_json::to_string(statements).map_err(|_| DatabaseError::InvalidRows)?;
        self.raw.execute_batch(&json).await.map_err(rejected)
    }

    async fn query_json(&self, query: &SqlStatement) -> Result<String, DatabaseError> {
        self.raw
            .query(query.sql, &query.params_json())
            .await
            .map_err(rejected)?
            .as_string()
            .ok_or(DatabaseError::InvalidRows)
    }
}
