use super::icons::{ChatIcon, HelpIcon, SettingIcon};
use leptos::prelude::*;

#[component]
pub fn Navigation() -> impl IntoView {
    view! {
        <div class="flex flex-col justify-center w-20 h-full border-r border-base-200 bg-base-100">
            <ul class="gap-2 p-2 w-full menu menu-lg bg-base-100">
                <li>
                    <a
                        href="/"
                        class="flex justify-center items-center tooltip tooltip-left aspect-square"
                        data-tip="Chat"
                    >
                        <ChatIcon />
                    </a>
                </li>
                <li>
                    <a
                        href="/settings"
                        class="flex justify-center items-center tooltip tooltip-left aspect-square"
                        data-tip="Settings"
                    >
                        <SettingIcon />
                    </a>
                </li>
                <li>
                    <a
                        href="/help"
                        class="flex justify-center items-center tooltip tooltip-left aspect-square"
                        data-tip="Help"
                    >
                        <HelpIcon />
                    </a>
                </li>
            </ul>
        </div>
    }
}
