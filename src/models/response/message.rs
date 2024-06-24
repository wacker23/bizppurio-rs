use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Message {
    #[allow(dead_code)]
    pub code: i32,
    #[allow(dead_code)]
    pub description: String,
    #[allow(dead_code)]
    #[serde(rename = "refkey")]
    pub ref_key: String,
    #[allow(dead_code)]
    #[serde(rename = "messagekey")]
    pub message_key: Option<String>
}