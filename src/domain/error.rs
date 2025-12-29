use serde::Serialize;
use thiserror::Error;
use wasm_bindgen::JsValue;

#[derive(Error, Debug, Serialize)]
pub enum ChatError {
    #[error("HTTP request error: status {0}")]
    HttpRequestError(u16),

    // serde_json::Error를 자동으로 ChatError::JsonSerializationError로 변환합니다.
    #[error("Serde JSON serialization/deserialization error {0}")]
    JsonSerializationError(String),

    // js_sys::JSON::stringify().as_string()이 None을 반환했을 때
    #[error("JSON string conversion failed (JsValue to String")]
    JsonStringifyError,

    // JsValue를 담는 catch-all 변형
    // web_sys, js_sys의 메서드 실패 시 발생하는 JsValue를 처리합니다.
    #[error("Web-sys or Js-sys operation error: {0:?}")]
    WebSysError(String),
}

impl From<JsValue> for ChatError {
    fn from(val: JsValue) -> Self {
        ChatError::WebSysError(format!("{:?}", val))
    }
}

// JsValue를 String으로 변환하도록 수정된 serde_json::Error 처리
impl From<serde_json::Error> for ChatError {
    fn from(e: serde_json::Error) -> Self {
        ChatError::JsonSerializationError(e.to_string())
    }
}

// ChatError를 JsValue로 변환하는 트레이트 구현
impl From<ChatError> for JsValue {
    fn from(error: ChatError) -> Self {
        // 1. ChatError 구조체를 JSON 문자열로 변환 (직렬화)
        let json_string = serde_json::to_string(&error)
            // 직렬화 실패 시, 에러 메시지만 포함된 간단한 JsValue 반환
            .unwrap_or_else(|e| format!("Internal error: Failed to serialize ChatError: {:?}", e));

        // 2. JSON 문자열을 JsValue로 변환하여 반환
        JsValue::from_str(&json_string)
    }
}
