use js_sys::{Promise, Reflect};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen]
extern "C" {
    /// The `LockManager` of the Web Locks API, still unstable in `web-sys`.
    type LockManager;

    #[wasm_bindgen(method, catch)]
    fn request(
        this: &LockManager,
        name: &str,
        options: &JsValue,
        callback: &JsValue,
    ) -> Result<Promise, JsValue>;
}

/// Claims `name` for this page among the tabs of this browser, until the page is closed. Returns
/// whether this page is the first to claim it, and `true` in a browser without the Web Locks API.
pub async fn claim_for_this_page(name: &str) -> bool {
    let Some(locks) = lock_manager() else {
        return true;
    };
    let options = js_sys::Object::new();
    let _ = Reflect::set(&options, &"ifAvailable".into(), &JsValue::TRUE);
    let claimed = Promise::new(&mut |resolve, _| {
        let answer = resolve.clone();
        let on_answer = Closure::once_into_js(move |lock: JsValue| -> Promise {
            let is_first = !lock.is_null();
            let _ = answer.call1(&JsValue::NULL, &is_first.into());
            if is_first {
                held_until_the_page_closes()
            } else {
                Promise::resolve(&JsValue::NULL)
            }
        });
        if locks.request(name, &options, &on_answer).is_err() {
            let _ = resolve.call1(&JsValue::NULL, &JsValue::TRUE);
        }
    });
    JsFuture::from(claimed)
        .await
        .is_ok_and(|is_first| is_first.is_truthy())
}

fn lock_manager() -> Option<LockManager> {
    let navigator = web_sys::window()?.navigator();
    let locks = Reflect::get(&navigator, &"locks".into()).ok()?;
    locks.is_object().then(|| locks.unchecked_into())
}

/// A lock is held until the promise returned by its callback settles: this one never does.
fn held_until_the_page_closes() -> Promise {
    Promise::new(&mut |_, _| {})
}
