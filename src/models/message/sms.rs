use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Message {
    pub message: String
}