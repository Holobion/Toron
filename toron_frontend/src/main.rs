// The dioxus prelude contains a ton of common items used in dioxus apps. It's a good idea to import wherever you
// need dioxus
use dioxus::prelude::*;

use components::{Navbar, RequireSession, RequireSignedOut};
use models::TaskId;
use state::provide_session_store;
use views::{Home, Planning, SignIn, SignUp, TaskPage};

/// Define reusable UI components for the application.
mod components;
/// Define the frontend domain models.
mod models;
/// Define how reminders are shown by the browser.
mod notifications;
/// Define persistence ports and implementations.
mod repositories;
/// Define application use cases.
mod services;
/// Define the state shared by all views.
mod state;
/// Define the key-value storage used to persist data locally.
mod storage;
/// Define the local PowerSync database and the synchronization of local changes.
mod sync;
/// Define the views module that contains the application routes.
mod views;

/// The application's internal routes.
#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Navbar)]
        #[layout(RequireSignedOut)]
            #[route("/connexion")]
            SignIn {},
            #[route("/inscription")]
            SignUp {},
        #[end_layout]
        #[layout(RequireSession)]
            #[route("/")]
            Home {},
            #[route("/planification")]
            Planning {},
            #[route("/tasks/:id")]
            TaskPage { id: TaskId },
}

// We can import assets in dioxus with the `asset!` macro. This macro takes a path to an asset relative to the crate root.
// The macro returns an `Asset` type that will display as the path to the asset in the browser or a local path in desktop bundles.
const FAVICON: Asset = asset!("/assets/favicon.ico");
// The asset macro also minifies some assets like CSS and JS to make bundled smaller
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const PLANNING_CSS: Asset = asset!("/assets/styling/planning.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
const COMPONENTS_THEME_CSS: Asset = asset!("/assets/dx-components-theme.css");

fn main() {
    // The `launch` function is the main entry point for a dioxus app. It takes a component and renders it with the platform feature
    // you have enabled
    dioxus::launch(App);
}

/// The root application component.
#[component]
fn App() -> Element {
    let sessions = provide_session_store();
    use_future(move || async move { sessions.restore().await });
    rsx! {
        // we are using the `document::Link` component to add a link to our favicon and main CSS file into the head of our app.
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: PLANNING_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: COMPONENTS_THEME_CSS }
        // The router component renders the route enum we defined above. It will handle synchronization of the URL and render
        // the layouts and components for the active route.
        Router::<Route> {}
    }
}
