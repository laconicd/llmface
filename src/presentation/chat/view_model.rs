use crate::domain::chat::Message;

#[derive(Clone, PartialEq, Debug)]
pub struct ChatMessageViewModel {
    pub id: String, // Composite key for rendering
    pub content: String,
    pub is_user: bool,
    pub sender_name: String,
    pub bubble_class: String,
    pub alignment_class: String,
    pub index: usize,
}

impl ChatMessageViewModel {
    pub fn new(message: &Message, index: usize) -> Self {
        let is_user = message.role == "user";
        let content = message.content.clone();

        // Generate a somewhat unique ID for rendering optimization (key)
        // In a real app, messages should have IDs. Here we use role+content hash or similar.
        // For now, we'll use a simple combination, but ideally the Domain Message should have an ID.
        // Since we don't have IDs, we'll rely on content for now, or generate one if we had index.
        // We'll leave ID generation to the caller or just use content for now as the key logic in `For` uses it.
        let id = format!("{}-{}-{}", index, message.role, content);

        let (sender_name, bubble_class, alignment_class) = if is_user {
            (
                "You".to_string(),
                "chat-bubble-primary".to_string(),
                "chat-end".to_string(),
            )
        } else {
            (
                "Assistant".to_string(),
                "chat-bubble-secondary".to_string(),
                "chat-start".to_string(),
            )
        };

        Self {
            id,
            content,
            is_user,
            sender_name,
            bubble_class,
            alignment_class,
            index,
        }
    }
}
