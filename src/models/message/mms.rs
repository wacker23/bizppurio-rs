use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Message {
    pub subject: String,
    pub message: String
}