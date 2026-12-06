//! Raw `wasm-bindgen` bindings to `powersync_bridge/src/bridge.js`. Every value is a string or a
//! callback: the typed layer is [`super::WebDatabase`].

use wasm_bindgen::prelude::*;

#[wasm_bindgen(
    inline_js = "export function load_bridge(url) { return import(/* @vite-ignore */ url); }"
)]
extern "C" {
    #[wasm_bindgen(catch)]
    pub async fn load_bridge(url: &str) -> Result<BridgeModule, JsValue>;
}

#[wasm_bindgen]
extern "C" {
    /// The loaded `bridge.js` module.
    pub type BridgeModule;

    #[wasm_bindgen(method, catch, js_name = openDatabase)]
    pub async fn open_database(
        this: &BridgeModule,
        file_name: &str,
        schema_json: &str,
        worker_url: &str,
    ) -> Result<RawDatabase, JsValue>;

    /// A `ToronDatabase` of the bridge.
    #[derive(Clone)]
    pub type RawDatabase;

    #[wasm_bindgen(method, catch, js_name = executeBatch)]
    pub async fn execute_batch(this: &RawDatabase, statements_json: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    pub async fn query(
        this: &RawDatabase,
        sql: &str,
        params_json: &str,
    ) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(method)]
    pub fn watch(
        this: &RawDatabase,
        sql: &str,
        params_json: &str,
        tables: &js_sys::Array,
        on_rows: &js_sys::Function,
        on_error: &js_sys::Function,
    ) -> js_sys::Function;

    #[wasm_bindgen(method, js_name = watchStatus)]
    pub fn watch_status(this: &RawDatabase, on_status: &js_sys::Function) -> js_sys::Function;

    #[wasm_bindgen(method, catch)]
    pub async fn connect(
        this: &RawDatabase,
        endpoint: &str,
        fetch_token: &js_sys::Function,
        upload_transaction: &js_sys::Function,
        retry_delay_ms: f64,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    pub async fn disconnect(this: &RawDatabase) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    pub async fn close(this: &RawDatabase) -> Result<(), JsValue>;
}
