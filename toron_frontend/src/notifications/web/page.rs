use std::time::Duration;
use web_sys::VisibilityState;

/// Returns whether the page is on screen, rather than in a background tab or a minimized window.
pub fn is_page_visible() -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .is_some_and(|document| document.visibility_state() == VisibilityState::Visible)
}

/// Returns a random duration shorter than `longest`, different on each device.
pub fn random_up_to(longest: Duration) -> Duration {
    longest.mul_f64(js_sys::Math::random())
}
