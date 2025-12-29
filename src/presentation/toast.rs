use leptos::prelude::*;
use std::time::Duration;
use web_sys::js_sys;

#[derive(Clone, Debug, PartialEq)]
pub struct ToastMessage {
    pub id: u64,
    pub message: String,
    pub level: ToastLevel,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToastLevel {
    Info,
    Success,
    Warning,
    Error,
}

#[component]
pub fn Toast() -> impl IntoView {
    let toasts = use_context::<ReadSignal<Vec<ToastMessage>>>().expect("Toast signal not found");

    view! {
        <div class="toast toast-end">
            <For
                each=move || toasts.get()
                key=|toast| toast.id
                children=move |toast| {
                    let alert_class = match toast.level {
                        ToastLevel::Info => "alert-info",
                        ToastLevel::Success => "alert-success",
                        ToastLevel::Warning => "alert-warning",
                        ToastLevel::Error => "alert-error",
                    };
                    view! {
                        <div class=format!("alert {}", alert_class)>
                            <span>{toast.message}</span>
                        </div>
                    }
                }
            />
        </div>
    }
}

pub fn use_toast() -> impl Fn(String, ToastLevel) + Clone + Copy + 'static {
    let set_toasts =
        use_context::<WriteSignal<Vec<ToastMessage>>>().expect("Toast setter not found");

    move |message: String, level: ToastLevel| {
        let id = js_sys::Date::now() as u64;
        let toast = ToastMessage { id, message, level };

        set_toasts.update(|t| t.push(toast.clone()));

        // Auto remove after 3 seconds
        set_timeout(
            move || {
                set_toasts.update(|t| t.retain(|x| x.id != id));
            },
            Duration::from_secs(3),
        );
    }
}
