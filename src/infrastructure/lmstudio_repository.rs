use crate::domain::chat::{ChatRepository, Message};
use crate::domain::config::ChatConfig;
use crate::domain::error::ChatError;
use futures::{Stream, StreamExt, TryStreamExt};
use leptos::prelude::*;
use serde_json::json;
use std::pin::Pin;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys;

#[derive(Clone)]
pub struct LmStudioRepository {
    config: Signal<ChatConfig>,
}

impl LmStudioRepository {
    pub fn new(config: Signal<ChatConfig>) -> Self {
        Self { config }
    }
}

impl ChatRepository for LmStudioRepository {
    fn get_chat_response(
        &self,
        history: Vec<Message>,
    ) -> Pin<Box<dyn std::future::Future<Output = Result<String, ChatError>>>> {
        let config = self.config.get();

        Box::pin(async move {
            let mut messages = Vec::new();
            messages.push(json!({
                "role": "system",
                "content": config.system_prompt
            }));

            for msg in history {
                messages.push(json!({
                    "role": msg.role,
                    "content": msg.content
                }));
            }

            let body_data = json!({
                "model": config.model,
                "messages": messages,
                "temperature": config.temperature,
                "max_tokens": config.max_tokens,
                "stream": false
            });

            let headers = web_sys::Headers::new().map_err(|_| ChatError::JsonStringifyError)?;
            headers
                .set("Content-Type", "application/json")
                .map_err(|_| ChatError::JsonStringifyError)?;

            let req_body_string =
                serde_json::to_string(&body_data).map_err(|_| ChatError::JsonStringifyError)?;
            let body = JsValue::from_str(&req_body_string);

            let opts = web_sys::RequestInit::new();
            opts.set_method("POST");
            opts.set_headers(&headers);
            opts.set_body(&body);
            opts.set_mode(web_sys::RequestMode::Cors);

            let window = web_sys::window().ok_or(ChatError::JsonStringifyError)?;
            let resp_value = JsFuture::from(window.fetch_with_str_and_init(&config.api_url, &opts))
                .await
                .map_err(|_| ChatError::JsonStringifyError)?;
            let resp: web_sys::Response = resp_value
                .dyn_into()
                .map_err(|_| ChatError::JsonStringifyError)?;

            if !resp.ok() {
                return Err(ChatError::HttpRequestError(resp.status()));
            }

            let json_value =
                JsFuture::from(resp.json().map_err(|_| ChatError::JsonStringifyError)?)
                    .await
                    .map_err(|_| ChatError::JsonStringifyError)?;

            let json_string = js_sys::JSON::stringify(&json_value)
                .map_err(|_| ChatError::JsonStringifyError)?
                .as_string()
                .ok_or(ChatError::JsonStringifyError)?;

            // Parse into ChatCompletionResponse, NOT ResponseMessage directly
            let response_data: crate::domain::chat::ChatCompletionResponse =
                serde_json::from_str(&json_string).map_err(|_| ChatError::JsonStringifyError)?;

            response_data
                .choices
                .first()
                .map(|c| c.message.content.clone())
                .ok_or(ChatError::JsonStringifyError)
        })
    }

    fn stream_chat_response(
        &self,
        history: Vec<Message>,
    ) -> Pin<Box<dyn Stream<Item = Result<String, ChatError>>>> {
        let config = self.config.get();

        Box::pin(
            futures::stream::once(async move {
                let mut messages = Vec::new();
                messages.push(json!({
                    "role": "system",
                    "content": config.system_prompt
                }));

                for msg in history {
                    messages.push(json!({
                        "role": msg.role,
                        "content": msg.content
                    }));
                }

                let body_data = json!({
                    "model": config.model,
                    "messages": messages,
                    "temperature": config.temperature,
                    "max_tokens": config.max_tokens,
                    "stream": true
                });

                let headers = web_sys::Headers::new().map_err(|_| ChatError::JsonStringifyError)?;
                headers
                    .set("Content-Type", "application/json")
                    .map_err(|_| ChatError::JsonStringifyError)?;

                let req_body_string =
                    serde_json::to_string(&body_data).map_err(|_| ChatError::JsonStringifyError)?;
                let body = JsValue::from_str(&req_body_string);

                let opts = web_sys::RequestInit::new();
                opts.set_method("POST");
                opts.set_headers(&headers);
                opts.set_body(&body);
                opts.set_mode(web_sys::RequestMode::Cors);

                let window = web_sys::window().ok_or(ChatError::JsonStringifyError)?;
                let resp_value =
                    JsFuture::from(window.fetch_with_str_and_init(&config.api_url, &opts))
                        .await
                        .map_err(|_| ChatError::JsonStringifyError)?;
                let resp: web_sys::Response = resp_value
                    .dyn_into()
                    .map_err(|_| ChatError::JsonStringifyError)?;

                if !resp.ok() {
                    return Err(ChatError::HttpRequestError(resp.status()));
                }

                let body = resp.body().ok_or(ChatError::JsonStringifyError)?;
                let reader = body
                    .get_reader()
                    .dyn_into::<web_sys::ReadableStreamDefaultReader>()
                    .map_err(|_| ChatError::JsonStringifyError)?;
                Ok(reader)
            })
            .map_ok(|reader| {
                futures::stream::unfold(reader, |reader| async move {
                    let chunk = JsFuture::from(reader.read()).await.ok()?;
                    let done = js_sys::Reflect::get(&chunk, &JsValue::from_str("done"))
                        .ok()?
                        .as_bool()?;

                    if done {
                        return None;
                    }

                    let value = js_sys::Reflect::get(&chunk, &JsValue::from_str("value")).ok()?;
                    let uint8_array = js_sys::Uint8Array::new(&value);
                    let vec = uint8_array.to_vec();
                    let text = String::from_utf8_lossy(&vec).to_string();

                    Some((Ok(text), reader))
                })
            })
            .try_flatten()
            .map(|res| {
                match res {
                    Ok(text) => {
                        // Simple SSE parsing
                        // In a real app, we need a proper buffer for split chunks
                        // For now, assume chunks are reasonably well-formed or simple enough
                        let mut content = String::new();
                        for line in text.lines() {
                            if line.starts_with("data: ") {
                                let data = &line[6..];
                                if data == "[DONE]" {
                                    continue;
                                }
                                if let Ok(json) = serde_json::from_str::<serde_json::Value>(data) {
                                    if let Some(choices) = json.get("choices") {
                                        if let Some(choice) = choices.get(0) {
                                            if let Some(delta) = choice.get("delta") {
                                                if let Some(c) = delta.get("content") {
                                                    if let Some(s) = c.as_str() {
                                                        content.push_str(s);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Ok(content)
                    }
                    Err(e) => Err(e),
                }
            }),
        )
    }
}
