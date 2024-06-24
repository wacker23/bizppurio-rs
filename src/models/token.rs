use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Token {
    #[allow(dead_code)]
    #[serde(rename = "accesstoken")]
    pub access_token: String,
    #[allow(dead_code)]
    #[serde(rename = "type")]
    pub authorized_type: String,
    #[allow(dead_code)]
    pub expired: String
}