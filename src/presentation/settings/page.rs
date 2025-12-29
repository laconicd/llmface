use super::appearance::AppearanceSettings;
use super::connection::ConnectionSettings;
use super::model::ModelSettings;
use leptos::prelude::*;

#[component]
pub fn Settings() -> impl IntoView {
    view! {
        <div class="flex absolute inset-0 flex-col w-full h-full bg-base-100">
            <div class="gap-2 px-4 border-b navbar bg-base-100 border-base-200">
                <div class="text-lg font-bold">Settings</div>
            </div>

            <div class="overflow-y-auto flex-1 p-4">
                <div class="mx-auto space-y-10 max-w-2xl">
                    <AppearanceSettings />
                    <ConnectionSettings />
                    <ModelSettings />
                </div>
            </div>
        </div>
    }
}
