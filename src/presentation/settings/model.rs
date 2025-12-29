use crate::domain::config::ChatConfig;
use leptos::prelude::*;

#[component]
pub fn ModelSettings() -> impl IntoView {
    let config = use_context::<ReadSignal<ChatConfig>>().expect("ChatConfig signal not found");
    let set_config = use_context::<WriteSignal<ChatConfig>>().expect("ChatConfig setter not found");

    view! {
        <div class="shadow-xl card bg-base-100">
            <div class="p-0 card-body">
                <ul class="w-full menu rounded-box">
                    <li class="py-2 px-4 text-sm font-semibold tracking-wider uppercase menu-title text-base-content/60">
                        Model Configuration
                    </li>
                    <li>
                        <div class="py-3 w-full form-control">
                            <label class="label">
                                <span class="font-medium label-text">System Prompt</span>
                            </label>
                            <textarea
                                class="w-full h-24 textarea textarea-bordered"
                                placeholder="You are a helpful assistant."
                                prop:value=move || config.get().system_prompt
                                on:input=move |ev| {
                                    let val = event_target_value(&ev);
                                    set_config.update(|c| c.system_prompt = val);
                                }
                            ></textarea>
                        </div>
                    </li>
                    <li>
                        <div class="flex flex-col gap-4 py-3 sm:flex-row sm:items-center">
                            <div class="flex flex-col flex-1">
                                <span class="font-medium">Temperature</span>
                                <span class="text-xs text-base-content/60">
                                    Controls randomness: Lower is more deterministic, higher is more creative.
                                </span>
                            </div>
                            <div class="flex gap-2 items-center">
                                <input
                                    type="range"
                                    min="0"
                                    max="1"
                                    step="0.1"
                                    class="w-32 sm:w-48 range range-primary"
                                    prop:value=move || config.get().temperature
                                    on:input=move |ev| {
                                        let val = event_target_value(&ev).parse().unwrap_or(0.7);
                                        set_config.update(|c| c.temperature = val);
                                    }
                                />
                                <span class="w-12 badge badge-neutral">
                                    {move || config.get().temperature}
                                </span>
                            </div>
                        </div>
                    </li>
                    <li>
                        <div class="flex gap-4 items-center py-3">
                            <div class="flex flex-col flex-1">
                                <span class="font-medium">Max Tokens</span>
                                <span class="text-xs text-base-content/60">
                                    Maximum length of the generated response.
                                </span>
                            </div>
                            <input
                                type="number"
                                class="w-24 input input-bordered input-sm"
                                prop:value=move || config.get().max_tokens
                                on:input=move |ev| {
                                    let val = event_target_value(&ev).parse().unwrap_or(1000);
                                    set_config.update(|c| c.max_tokens = val);
                                }
                            />
                        </div>
                    </li>
                </ul>
            </div>
        </div>
    }
}
