use crate::presentation::icons::DeleteIcon;
use leptos::prelude::*;

#[component]
pub fn ChatHeader(on_clear: Callback<()>) -> impl IntoView {
    view! {
        <div class="gap-2 px-4 border-b navbar bg-base-100 border-base-200">
            <div class="flex-1 text-lg font-bold">Chat</div>
            <div class="flex-none">
                <div class="dropdown dropdown-end">
                    <div tabindex="0" role="button" class="m-1 btn btn-square btn-ghost">
                        <crate::presentation::icons::MoreVerticalIcon />
                    </div>
                    <ul
                        tabindex="0"
                        class="p-2 w-52 shadow menu dropdown-content z-[1] bg-base-100 rounded-box"
                    >
                        <li>
                            <button class="text-error" on:click=move |_| on_clear.run(())>
                                <DeleteIcon />
                                Clear Chat
                            </button>
                        </li>
                    </ul>
                </div>
            </div>
        </div>
    }
}
