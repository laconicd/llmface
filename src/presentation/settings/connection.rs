use crate::domain::config::ChatConfig;
use leptos::prelude::*;

#[component]
pub fn ConnectionSettings() -> impl IntoView {
    let config = use_context::<ReadSignal<ChatConfig>>().expect("ChatConfig signal not found");
    let set_config = use_context::<WriteSignal<ChatConfig>>().expect("ChatConfig setter not found");

    view! {
        <div class="shadow-xl card bg-base-100">
            <div class="p-0 card-body">
                <ul class="w-full menu rounded-box">
                    <li class="py-2 px-4 text-sm font-semibold tracking-wider uppercase menu-title text-base-content/60">
                        Connection
                    </li>
                    <li>
                        <div class="flex flex-col gap-4 py-3 sm:flex-row sm:items-center">
                            <div class="hidden sm:inline-flex avatar placeholder">
                                <div class="w-10 rounded-full bg-primary/10 text-primary">
                                    <svg
                                        xmlns="http://www.w3.org/2000/svg"
                                        fill="none"
                                        viewBox="0 0 24 24"
                                        stroke-width="1.5"
                                        stroke="currentColor"
                                        class="w-6 h-6"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M5.25 14.25h13.5m-13.5 0a3 3 0 0 1-3-3m3 3a3 3 0 1 0 0 6h13.5a3 3 0 1 0 0-6m-16.5-3a3 3 0 0 1 3-3h13.5a3 3 0 0 1 3 3m-19.5 0a4.5 4.5 0 0 1 .9-2.7L5.737 5.1a3.375 3.375 0 0 1 2.7-1.35h7.126c1.062 0 2.062.5 2.7 1.35l2.587 3.45a4.5 4.5 0 0 1 .9 2.7m0 0a3 3 0 0 1-3 3m0 3h.008v.008h-.008v-.008Zm0-6h.008v.008h-.008v-.008Zm-3 6h.008v.008h-.008v-.008Zm0-6h.008v.008h-.008v-.008Z"
                                        />
                                    </svg>
                                </div>
                            </div>
                            <div class="w-full form-control">
                                <label class="label">
                                    <span class="font-medium label-text">API URL</span>
                                </label>
                                <input
                                    type="text"
                                    class="w-full input input-bordered"
                                    placeholder="http://localhost:1234/v1/chat/completions"
                                    prop:value=move || config.get().api_url
                                    on:input=move |ev| {
                                        let val = event_target_value(&ev);
                                        set_config.update(|c| c.api_url = val);
                                    }
                                />
                            </div>
                        </div>
                    </li>
                    <li>
                        <div class="flex flex-col gap-4 py-3 sm:flex-row sm:items-center">
                            <div class="hidden sm:inline-flex avatar placeholder">
                                <div class="w-10 rounded-full bg-secondary/10 text-secondary">
                                    <svg
                                        xmlns="http://www.w3.org/2000/svg"
                                        fill="none"
                                        viewBox="0 0 24 24"
                                        stroke-width="1.5"
                                        stroke="currentColor"
                                        class="w-6 h-6"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M9.813 15.904 9 18.75l-.813-2.846a4.5 4.5 0 0 0-3.09-3.09L2.25 12l2.846-.813a4.5 4.5 0 0 0 3.09-3.09L9 5.25l.813 2.846a4.5 4.5 0 0 0 3.09 3.09L15.75 12l-2.846.813a4.5 4.5 0 0 0-3.09 3.09ZM18.259 8.715 18 9.75l-.259-1.035a3.375 3.375 0 0 0-2.455-2.456L14.25 6l1.036-.259a3.375 3.375 0 0 0 2.455-2.456L18 2.25l.259 1.035a3.375 3.375 0 0 0 2.456 2.456L21.75 6l-1.035.259a3.375 3.375 0 0 0-2.456 2.456ZM16.894 20.567 16.5 21.75l-.394-1.183a2.25 2.25 0 0 0-1.423-1.423L13.5 18.75l1.183-.394a2.25 2.25 0 0 0 1.423-1.423l.394-1.183.394 1.183a2.25 2.25 0 0 0 1.423 1.423l1.183.394-1.183.394a2.25 2.25 0 0 0-1.423 1.423Z"
                                        />
                                    </svg>
                                </div>
                            </div>
                            <div class="w-full form-control">
                                <label class="label">
                                    <span class="font-medium label-text">Model ID</span>
                                </label>
                                <input
                                    type="text"
                                    class="w-full input input-bordered"
                                    placeholder="qwen3-0.6b-mlx"
                                    prop:value=move || config.get().model
                                    on:input=move |ev| {
                                        let val = event_target_value(&ev);
                                        set_config.update(|c| c.model = val);
                                    }
                                />
                            </div>
                        </div>
                    </li>
                </ul>
            </div>
        </div>
    }
}
