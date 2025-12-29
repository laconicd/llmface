use crate::domain::chat::ChatRepository;
use crate::domain::config::ChatConfig;
use crate::infrastructure::lmstudio_repository::LmStudioRepository;
use crate::presentation::toast::{Toast, ToastMessage};
use crate::presentation::{nav::Navigation, router::HandleRoute};

use leptos::prelude::*;
use serde::{de::DeserializeOwned, Serialize};
use std::sync::Arc;


fn get_from_local_storage<T: DeserializeOwned>(key: &str) -> Option<T> {
    let storage = window().local_storage().ok()??;
    let serialized = storage.get_item(key).ok()??;
    serde_json::from_str(&serialized).ok()
}

fn set_in_local_storage<T: Serialize>(key: &str, value: &T) -> Result<(), String> {
    let storage = window()
        .local_storage()
        .ok()
        .flatten()
        .ok_or("No local storage".to_string())?;
    let serialized = serde_json::to_string(value).map_err(|e| format!("Serialization error: {:?}", e))?;
    storage.set_item(key, &serialized).map_err(|e| format!("Storage error: {:?}", e))?;
    Ok(())
}


#[component]
pub fn App() -> impl IntoView {
    // Load config from storage or default
    let initial_config = get_from_local_storage("chat_config").unwrap_or_else(ChatConfig::default);
    let (config, set_config) = signal(initial_config);
    provide_context(config);
    provide_context(set_config);

    // Persist config changes
    Effect::new(move |_| {
        let _ = set_in_local_storage("chat_config", &config.get());
    });

    let (toasts, set_toasts) = signal(Vec::<ToastMessage>::new());
    provide_context(toasts);
    provide_context(set_toasts);

    // Load history from storage or empty
    let initial_history =
        get_from_local_storage("chat_history").unwrap_or_else(|| Vec::<crate::domain::chat::Message>::new());
    let (chat_history, set_chat_history) = signal(initial_history);
    provide_context(chat_history);
    provide_context(set_chat_history);

    // Persist history changes
    Effect::new(move |_| {
        let _ = set_in_local_storage("chat_history", &chat_history.get());
    });

    // Theme Effect
    crate::presentation::theme::use_theme();

    let repo = LmStudioRepository::new(config.into());
    provide_context(Arc::new(repo) as Arc<dyn ChatRepository + Send + Sync>);

    view! {
        <div class="h-screen drawer drawer-end drawer-open">
            <input id="my-drawer-2" type="checkbox" class="drawer-toggle" />
            <div class="flex flex-col h-screen drawer-content">
                // Page content here
                <div class="overflow-hidden relative flex-1">
                    <HandleRoute />
                    <Toast />
                </div>
            </div>
            <div class="z-40 drawer-side">
                <label for="my-drawer-2" aria-label="close sidebar" class="drawer-overlay"></label>
                <Navigation />
            </div>
        </div>
    }
}
