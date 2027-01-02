use crate::{
    connection::LocalView,
    labels::{form_error_label, probe_error_label},
};
use serde::Serialize;

/// The application's own page. It asks for its content with [`crate::ipc::PageMessage::Ready`].
pub const LOCAL_PAGE: &str = include_str!("../assets/local_page.html");

#[derive(Serialize)]
#[serde(tag = "view", rename_all = "snake_case")]
enum PageContent<'a> {
    Form {
        address: &'a str,
        error: Option<&'static str>,
        can_cancel: bool,
    },
    Connecting {
        address: &'a str,
    },
    Unavailable {
        address: &'a str,
        error: &'static str,
    },
}

/// Returns the script that makes the page show `view`.
///
/// Returns a [`serde_json::Error`] when the content cannot be written as JSON.
pub fn show_script(view: &LocalView) -> Result<String, serde_json::Error> {
    let content = match view {
        LocalView::Form {
            address,
            error,
            can_cancel,
        } => PageContent::Form {
            address,
            error: error.map(form_error_label),
            can_cancel: *can_cancel,
        },
        LocalView::Connecting { server } => PageContent::Connecting {
            address: server.as_str(),
        },
        LocalView::Unavailable { server, reason } => PageContent::Unavailable {
            address: server.as_str(),
            error: probe_error_label(*reason),
        },
    };
    serde_json::to_string(&content).map(|json| format!("show({json})"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_text_stays_a_json_string() {
        let view = LocalView::Form {
            address: r#""});alert(1);//"#.to_owned(),
            error: None,
            can_cancel: true,
        };
        assert_eq!(
            show_script(&view).expect("json"),
            r#"show({"view":"form","address":"\"});alert(1);//","error":null,"can_cancel":true})"#
        );
    }
}
