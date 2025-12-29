use super::footer::ChatInput;
use super::header::ChatHeader;
use super::messages::ChatMessageList;
use super::view_model::ChatMessageViewModel;
use crate::domain::chat::Message;
use leptos::prelude::*;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn Chat() -> impl IntoView {
    let chat_history =
        use_context::<ReadSignal<Vec<Message>>>().expect("ChatHistory signal not found");
    let set_chat_history =
        use_context::<WriteSignal<Vec<Message>>>().expect("ChatHistory setter not found");
    let (chat_input, set_chat_input) = signal("".to_string());

    let (is_loading, set_is_loading) = signal(false);

    // Derive ViewModels from ChatHistory and Config
    let view_models = Memo::new(move |_| {
        let history = chat_history.get();
        history
            .iter()
            .enumerate()
            .map(|(index, msg)| ChatMessageViewModel::new(msg, index))
            .collect::<Vec<_>>()
    });

    let delete_message = move |index: usize| {
        set_chat_history.update(|history| {
            if index < history.len() {
                history.remove(index);
            }
        });
    };

    let handle_stream = move |repo: std::sync::Arc<
        dyn crate::domain::chat::ChatRepository + Send + Sync,
    >,
                              history: Vec<Message>| {
        let toast = crate::presentation::toast::use_toast();
        spawn_local(async move {
            let mut stream = crate::application::chat::process_chat_message_stream(&*repo, history);

            // Add initial empty assistant message
            let assistant_message = Message {
                role: "assistant".to_string(),
                content: "".to_string(),
            };
            set_chat_history.update(|history| history.push(assistant_message));

            use futures::StreamExt;
            while let Some(result) = stream.next().await {
                if !is_loading.get() {
                    break;
                }
                match result {
                    Ok(chunk) => {
                        set_chat_history.update(|history| {
                            if let Some(last) = history.last_mut() {
                                if last.role == "assistant" {
                                    last.content.push_str(&chunk);
                                }
                            }
                        });
                    }
                    Err(e) => {
                        let error_message = format!("Error: {:?}", e);
                        web_sys::console::log_1(&JsValue::from_str(&error_message));
                        toast(error_message, crate::presentation::toast::ToastLevel::Error);
                    }
                }
            }
            set_is_loading.set(false);
        });
    };

    let send_chat_message = move || {
        if is_loading.get() {
            set_is_loading.set(false);
            return;
        }

        let input = chat_input.get();
        if input.is_empty() {
            return;
        }

        set_chat_input.set("".to_string()); // Clear input immediately
        set_is_loading.set(true);

        let user_message = Message {
            role: "user".to_string(),
            content: input.clone(),
        };
        set_chat_history.update(|history| history.push(user_message.clone()));

        let repo =
            use_context::<std::sync::Arc<dyn crate::domain::chat::ChatRepository + Send + Sync>>()
                .expect("ChatRepository not found");

        let mut history = chat_history.get();
        history.push(user_message.clone());

        handle_stream(repo, history);
    };

    let regenerate_last_message = move || {
        // Logic to regenerate: remove last message and re-send request with previous history
        set_chat_history.update(|h| {
            h.pop();
        });
        set_is_loading.set(true);
        let repo =
            use_context::<std::sync::Arc<dyn crate::domain::chat::ChatRepository + Send + Sync>>()
                .expect("ChatRepository not found");
        let history = chat_history.get();

        handle_stream(repo, history);
    };

    let edit_message = move |index: usize, content: String| {
        set_chat_input.set(content);
        set_chat_history.update(|history| {
            if index < history.len() {
                history.truncate(index);
            }
        });
    };

    view! {
        <div class="flex absolute inset-0 flex-col w-full h-full bg-base-100">
            <ChatHeader on_clear=Callback::new(move |_| set_chat_history.set(vec![])) />
            <ChatMessageList
                messages=view_models.into()
                is_loading=is_loading
                on_regenerate=Callback::from(move || regenerate_last_message())
                on_delete=Callback::new(move |index| delete_message(index))
                on_edit=Callback::new(move |(index, content)| edit_message(index, content))
                chat_input=chat_input.into()
            />
            <ChatInput
                chat_input=chat_input
                set_chat_input=set_chat_input
                is_loading=is_loading
                on_submit=Box::new(send_chat_message)
            />
        </div>
    }
}
