use super::icons::WaningIcon;
use leptos::prelude::*;

#[component]
pub fn Help() -> impl IntoView {
    view! {
        <div class="flex absolute inset-0 flex-col w-full h-full bg-base-100">
            <div class="gap-2 px-4 border-b navbar bg-base-100 border-base-200">
                <div class="flex-1">
                    <div class="text-lg font-bold">Help & Support</div>
                </div>
            </div>

            <div class="overflow-y-auto flex-1 p-4">
                <div class="mx-auto space-y-8 max-w-3xl">

                    // About Section
                    <div class="shadow-xl card bg-base-100">
                        <div class="card-body">
                            <h3 class="card-title">
                                <WaningIcon />
                                About LLMFace
                            </h3>
                            <p>
                                "LLMFace is a clean, modern chat interface designed to work seamlessly with local LLM servers like LM Studio. It prioritizes privacy, speed, and a great user experience."
                            </p>
                        </div>
                    </div>

                    // Quick Start Guide
                    <div class="space-y-2">
                        <h3 class="px-2 text-xl font-bold">Quick Start</h3>

                        <div class="shadow-sm collapse collapse-arrow bg-base-100">
                            <input type="radio" name="my-accordion-2" checked="checked" />
                            <div class="text-lg font-medium collapse-title">
                                1. Install & Run LM Studio
                            </div>
                            <div class="collapse-content">
                                <p class="mb-2">
                                    Download LM Studio from
                                    <a
                                        href="https://lmstudio.ai"
                                        target="_blank"
                                        class="m-1 link link-primary"
                                    >
                                        lmstudio.ai
                                    </a>and install it.
                                </p>
                                <p>
                                    Load a model (e.g., Qwen, Llama 3) and go to the
                                    <strong>Local Server</strong>tab.
                                </p>
                            </div>
                        </div>

                        <div class="shadow-sm collapse collapse-arrow bg-base-100">
                            <input type="radio" name="my-accordion-2" />
                            <div class="text-lg font-medium collapse-title">
                                2. Configure Server Settings
                            </div>
                            <div class="collapse-content">
                                <p class="mb-2">
                                    In LM Studio, ensure the server is running on port
                                    <kbd class="kbd kbd-sm">1234</kbd>.
                                </p>
                                <p>
                                    Make sure <strong>Cross-Origin-Resource-Sharing (CORS)</strong>
                                    is enabled in the server settings.
                                </p>
                            </div>
                        </div>

                        <div class="shadow-sm collapse collapse-arrow bg-base-100">
                            <input type="radio" name="my-accordion-2" />
                            <div class="text-lg font-medium collapse-title">3. Connect LLMFace</div>
                            <div class="collapse-content">
                                <p>
                                    Go to the <a href="/settings" class="m-1 link link-primary">
                                        Settings
                                    </a>page in this app.
                                </p>
                                <p>
                                    Enter your API URL (default: <code class="bg-base-200 px-1 rounded">"http://localhost:1234/v1/chat/completions"</code>) and Model ID.
                                </p>
                            </div>
                        </div>
                    </div>

                    // Troubleshooting
                    <div class="space-y-2">
                        <h3 class="px-2 text-xl font-bold">Troubleshooting</h3>

                        <div class="shadow-sm collapse collapse-plus bg-base-100">
                            <input type="checkbox" />
                            <div class="text-lg font-medium collapse-title">
                                Connection Failed / Network Error
                            </div>
                            <div class="collapse-content">
                                <p>This usually happens if:</p>
                                <ul class="mt-2 ml-2 space-y-1 list-disc list-inside">
                                    <li>LM Studio server is not running.</li>
                                    <li>CORS is not enabled in LM Studio.</li>
                                    <li>The API URL in Settings is incorrect.</li>
                                </ul>
                            </div>
                        </div>

                        <div class="shadow-sm collapse collapse-plus bg-base-100">
                            <input type="checkbox" />
                            <div class="text-lg font-medium collapse-title">Model ID Mismatch</div>
                            <div class="collapse-content">
                                <p>
                                    If the chat works but the model behaves strangely, ensure the
                                    <strong>Model ID</strong>
                                    in Settings matches exactly what is loaded in LM Studio.
                                </p>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
