use super::view_model::ChatMessageViewModel;
use crate::presentation::icons::{CopyIcon, DeleteIcon, RegenerateIcon};
use leptos::{html, prelude::*};
use web_sys;

#[component]
fn MessageActions(
    vm: ChatMessageViewModel,
    on_regenerate: Callback<()>,
    on_delete: Callback<usize>,
    on_edit: Callback<(usize, String)>,
    is_last: Signal<bool>,
) -> impl IntoView {
    let copy_on_click = move |content: String| {
        move |_| {
            if let Some(window) = web_sys::window() {
                let clipboard = window.navigator().clipboard();
                let _ = clipboard.write_text(&content);
            }
        }
    };

    let delete_on_click = move |index: usize| {
        move |_| {
            on_delete.run(index);
        }
    };

    let regenerate_on_click = move || {
        move |_| {
            on_regenerate.run(());
        }
    };

    let edit_on_click = move |index: usize, content: String| {
        move |_| {
            on_edit.run((index, content.clone()));
        }
    };

    let content_for_edit = vm.content.clone();
    let content_for_copy = vm.content.clone();

    view! {
        <div class="flex absolute right-0 -bottom-8 gap-2 opacity-0 transition-opacity group-hover:opacity-100">
            <Show when=move || vm.is_user fallback=|| view! {}.into_any()>
                <button
                    class="btn btn-sm btn-ghost text-base-content/50"
                    title="Edit"
                    on:click=edit_on_click(vm.index, content_for_edit.clone())
                >
                    <crate::presentation::icons::EditIcon />
                </button>
            </Show>
            <button
                class="btn btn-sm btn-ghost text-base-content/50"
                title="Copy"
                on:click=copy_on_click(content_for_copy.clone())
            >
                <CopyIcon />
            </button>
            <button
                class="btn btn-sm btn-ghost text-base-content/50"
                title="Delete"
                on:click=delete_on_click(vm.index)
            >
                <DeleteIcon />
            </button>
            <Show when=move || is_last.get() fallback=|| view! {}.into_any()>
                <button
                    class="btn btn-sm btn-ghost text-base-content/50"
                    title="Regenerate"
                    on:click=regenerate_on_click()
                >
                    <RegenerateIcon />
                </button>
            </Show>
        </div>
    }
}

#[component]
fn ChatMessageItem(
    vm: ChatMessageViewModel,
    on_regenerate: Callback<()>,
    on_delete: Callback<usize>,
    on_edit: Callback<(usize, String)>,
    is_last: Signal<bool>,
    is_loading: Signal<bool>,
) -> impl IntoView {
    let bubble_ref = NodeRef::<html::Div>::new();
    let is_assistant = !vm.is_user;

    Effect::new(move |_| {
        if let Some(div) = bubble_ref.get() {
            if is_loading.get() && is_last.get() && is_assistant {
                div.set_scroll_top(div.scroll_height());
            }
        }
    });

    view! {
        <div class="chat" class:chat-end=vm.is_user class:chat-start=!vm.is_user>
            <div class="invisible w-0 chat-image avatar"></div>
            <div class="mb-1 text-xs opacity-50 chat-header">{vm.sender_name.clone()}</div>
            <div
                node_ref=bubble_ref
                class=move || {
                    let is_streaming = is_loading.get() && is_last.get() && is_assistant;
                    let mut classes = format!(
                        "chat-bubble relative group max-w-1/2 leading-relaxed {}",
                        vm.bubble_class,
                    );
                    if is_streaming {
                        classes
                            .push_str(
                                " max-h-96 overflow-y-auto [&::-webkit-scrollbar]:hidden [-ms-overflow-style:none] [scrollbar-width:none]",
                            );
                    }
                    classes
                }
            >
                {
                    let vm_content_fallback = vm.clone();
                    view! {
                        <div class="flex flex-col gap-1">
                            <div class="whitespace-pre-wrap">{vm_content_fallback.content.clone()}</div>
                            <Show
                                when=move || is_loading.get() && is_last.get()
                                fallback=|| view! {}
                            >
                                <span class="loading loading-dots loading-sm text-base-content/50"></span>
                            </Show>
                        </div>
                    }
                }
                <MessageActions
                    vm=vm.clone()
                    on_regenerate=on_regenerate
                    on_delete=on_delete
                    on_edit=on_edit
                    is_last=is_last
                />
            </div>
        </div>
    }
}

#[component]
pub fn ChatHistoryDisplay(
    messages: Signal<Vec<ChatMessageViewModel>>,
    is_loading: ReadSignal<bool>,
    on_regenerate: Callback<()>,
    on_delete: Callback<usize>,
    on_edit: Callback<(usize, String)>,
) -> impl IntoView {
    view! {
        <div class="pb-4 mx-auto space-y-10 w-full max-w-4xl">
            <For
                each=move || messages.get()
                key=|vm| vm.id.clone()
                children=move |vm| {
                    let vm_id = vm.id.clone();
                    let vm_for_is_last = vm.clone();
                    let is_last = Signal::derive(move || {
                        let history_len = messages.get().len();
                        history_len > 0
                            && messages.get().last().map(|m| m.id == vm_id).unwrap_or(false)
                            && !vm_for_is_last.is_user
                    });

                    view! {
                        <ChatMessageItem
                            vm=vm
                            on_regenerate=on_regenerate
                            on_delete=on_delete
                            on_edit=on_edit
                            is_last=is_last
                            is_loading=Signal::from(is_loading)
                        />
                    }
                }
            />
        </div>
    }
}

#[component]
pub fn NoMessagesYetPrompt() -> impl IntoView {
    view! {
        <div class="h-full hero min-h-[50vh]">
            <div class="text-center hero-content">
                <div class="max-w-md">
                    <h1 class="text-3xl font-bold">Start a conversation</h1>
                    <p class="py-6 text-base-content/70">
                        "Say hello to your local AI assistant! I'm ready to help you with your tasks."
                    </p>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn ChatMessageList(
    messages: Signal<Vec<ChatMessageViewModel>>,
    is_loading: ReadSignal<bool>,
    on_regenerate: Callback<()>,
    on_delete: Callback<usize>,
    on_edit: Callback<(usize, String)>,
    chat_input: Signal<String>,
) -> impl IntoView {
    let chat_container_ref = NodeRef::<html::Div>::new();

    Effect::new(move |_| {
        messages.track(); // Track changes to chat history
        let loading = is_loading.get();

        if let Some(div) = chat_container_ref.get() {
            if loading {
                // During loading, auto-scroll if close to bottom or initially
                // For now, simpler logic: just scroll to bottom if new message added
                div.set_scroll_top(div.scroll_height());
            } else {
                // When loading finishes, wait a tick for DOM to update (collapse bubble) then scroll
                let div = div.clone();
                set_timeout(
                    move || {
                        div.set_scroll_top(div.scroll_height());
                    },
                    std::time::Duration::from_millis(50),
                );
            }
        }
    });

    view! {
        <div class="overflow-y-auto flex-1 p-4 space-y-4 min-h-0" node_ref=chat_container_ref>
            <Show
                when=move || !messages.get().is_empty() || !chat_input.get().is_empty()
                fallback=|| view! { <NoMessagesYetPrompt /> }
            >
                <ChatHistoryDisplay
                    messages=messages
                    is_loading=is_loading
                    on_regenerate=on_regenerate
                    on_delete=on_delete
                    on_edit=on_edit
                />
            </Show>
        </div>
    }
}
