use super::chat::Chat;
use super::help::Help;
use super::settings::Settings;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

#[component]
pub fn HandleRoute() -> impl IntoView {
    view! {
        <Router>
            <main class="flex-col flex-1">
                <Routes fallback=|| view! { <Chat /> }>
                    <Route path=path!("/") view=Chat />
                    <Route path=path!("/settings") view=Settings />
                    <Route path=path!("/help") view=Help />
                </Routes>
            </main>
        </Router>
    }
}
