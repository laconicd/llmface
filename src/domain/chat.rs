use serde::{Deserialize, Serialize};

// 요청 본문을 위한 구조체

#[derive(Serialize, Clone)]
pub struct ChatCompletionRequest {
    pub model: String,
    pub messages: Vec<Message>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Message {
    pub role: String,
    pub content: String,
}

// 응답 본문을 위한 구조체

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<Choice>,
}

use crate::domain::error::ChatError;
use std::future::Future;
use std::pin::Pin;

pub trait ChatRepository {
    fn get_chat_response(
        &self,
        history: Vec<Message>,
    ) -> Pin<Box<dyn Future<Output = Result<String, ChatError>>>>;

    fn stream_chat_response(
        &self,
        history: Vec<Message>,
    ) -> Pin<Box<dyn futures::Stream<Item = Result<String, ChatError>>>>;
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Choice {
    pub message: ResponseMessage,
    pub finish_reason: Option<String>,
    pub index: u32,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct ResponseMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Headers {
    #[serde(rename = "Content-Type")]
    pub content_type: String,
}
