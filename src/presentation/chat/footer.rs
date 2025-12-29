use crate::presentation::icons::{SendIcon, StopIcon};
use leptos::prelude::*;

#[component]
fn ProcessMessage(is_loading: ReadSignal<bool>) -> impl IntoView {
    view! {
        <Show when=move || !is_loading.get() fallback=|| view! { <StopIcon /> }>
            <SendIcon />
        </Show>
    }
}

#[component]
pub fn ChatInput(
    chat_input: ReadSignal<String>,
    set_chat_input: WriteSignal<String>,
    is_loading: ReadSignal<bool>,
    on_submit: Box<dyn Fn() + Send + Sync>,
) -> impl IntoView {
    let on_submit = std::rc::Rc::new(on_submit);

    let on_input = move |ev| {
        set_chat_input.set(event_target_value(&ev));
        let target = event_target::<web_sys::HtmlTextAreaElement>(&ev);
        let style = web_sys::HtmlElement::style(&target);
        let _ = style.set_property("height", "auto");
        let scroll_height = target.scroll_height();
        let _ = style.set_property("height", &format!("{}px", scroll_height));
    };

    let on_keydown = {
        let on_submit = on_submit.clone();
        move |ev: web_sys::KeyboardEvent| {
            if ev.key() == "Enter" && !ev.shift_key() {
                ev.prevent_default();
                on_submit();
                let target = event_target::<web_sys::HtmlTextAreaElement>(&ev);
                let style = web_sys::HtmlElement::style(&target);
                let _ = style.set_property("height", "auto");
            }
        }
    };

    let on_click = {
        let on_submit = on_submit.clone();
        move |_| on_submit()
    };

    let disabled = move || !is_loading.get() && chat_input.get().trim().is_empty();

    view! {
        <div class="p-4 border-t border-base-200 bg-base-100">
            <div class="flex gap-2 items-end mx-auto w-full max-w-4xl">
                <div class="relative w-full">
                    <textarea
                        placeholder="Type your message..."
                        class="overflow-y-auto py-3 pr-12 w-full max-h-32 leading-normal shadow-sm resize-none focus:outline-none textarea textarea-bordered textarea-primary min-h-[3rem]"
                        rows="1"
                        on:input=on_input
                        prop:value=chat_input
                        prop:disabled=move || is_loading.get()
                        on:keydown=on_keydown
                    ></textarea>
                    <div class="absolute right-2 bottom-2">
                        <button
                            class="btn btn-circle btn-sm btn-primary"
                            on:click=on_click
                            disabled=disabled
                        >
                            <ProcessMessage is_loading=is_loading />
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}
