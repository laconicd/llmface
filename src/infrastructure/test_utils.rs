use crate::domain::chat::{ChatCompletionRequest, Message};
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(module = "/src/js/mock-fetch.js")]
extern "C" {
    pub fn mockFetchInit();
    pub fn mockFetchRestore();
}

pub const COMPLITION_PATH: &str = "http://localhost:1234/v1/chat/completions";

pub fn dummy_request() -> ChatCompletionRequest {
    ChatCompletionRequest {
        model: "qwen3-0.6b-mlx".to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: "hi".to_string(),
        }],
    }
}
