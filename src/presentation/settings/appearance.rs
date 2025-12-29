use crate::domain::config::ChatConfig;
use leptos::prelude::*;

#[component]
pub fn AppearanceSettings() -> impl IntoView {
    let config = use_context::<ReadSignal<ChatConfig>>().expect("ChatConfig signal not found");
    let set_config = use_context::<WriteSignal<ChatConfig>>().expect("ChatConfig setter not found");

    view! {
        <div class="shadow-xl card bg-base-100">
            <div class="p-0 card-body">
                <ul class="w-full menu rounded-box">
                    <li class="py-2 px-4 text-sm font-semibold tracking-wider uppercase menu-title text-base-content/60">
                        Appearance
                    </li>
                    <li>
                        <div class="flex gap-4 items-center py-3">
                            <div class="avatar placeholder">
                                <div class="w-10 rounded-full bg-neutral/10 text-neutral">
                                    <svg
                                        xmlns="http://www.w3.org/2000/svg"
                                        fill="none"
                                        viewBox="0 0 24 24"
                                        stroke-width="1.5"
                                        stroke="currentColor"
                                        class="w-6 h-5"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M21.752 15.002A9.72 9.72 0 0 1 18 15.75c-5.385 0-9.75-4.365-9.75-9.75 0-1.33.266-2.597.748-3.752A9.753 9.753 0 0 0 3 11.25C3 16.635 7.365 21 12.75 21a9.753 9.753 0 0 0 9.002-5.998Z"
                                        />
                                    </svg>
                                </div>
                            </div>
                            <div class="flex-1">
                                <div class="font-medium">Dark Mode</div>
                                <div class="text-sm text-base-content/60">
                                    Toggle application theme
                                </div>
                            </div>
                            <input
                                type="checkbox"
                                class="toggle toggle-primary"
                                prop:checked=move || config.get().theme == "dark"
                                on:change=move |ev| {
                                    let checked = event_target_checked(&ev);
                                    set_config
                                        .update(|c| {
                                            c.theme = if checked {
                                                "dark".to_string()
                                            } else {
                                                "light".to_string()
                                            };
                                        });
                                }
                            />
                        </div>
                    </li>
                </ul>
            </div>
        </div>
    }
}
