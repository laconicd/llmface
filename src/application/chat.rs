use crate::domain::chat::*;
use crate::domain::error::ChatError;
use std::pin::Pin;

pub async fn process_chat_message(
    repo: &(impl ChatRepository + ?Sized),
    history: Vec<Message>,
) -> Result<String, ChatError> {
    let content = repo.get_chat_response(history).await?;

    Ok(content)
}

pub fn process_chat_message_stream(
    repo: &(impl ChatRepository + ?Sized),
    history: Vec<Message>,
) -> Pin<Box<dyn futures::Stream<Item = Result<String, ChatError>>>> {
    repo.stream_chat_response(history)
}
