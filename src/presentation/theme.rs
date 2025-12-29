use crate::domain::config::ChatConfig;
use leptos::prelude::*;

pub fn use_theme() {
    let config = use_context::<ReadSignal<ChatConfig>>().expect("ChatConfig signal not found");

    Effect::new(move |_| {
        let theme = config.get().theme;

        if let Some(window) = web_sys::window()
            && let Some(document) = window.document()
            && let Some(html) = document.document_element()
        {
            let _ = html.set_attribute("data-theme", &theme);
        }
    });
}
