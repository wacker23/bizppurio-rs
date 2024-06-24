use serde::Serialize;
use super::types::{ResendFirstType, ResendSecondType};

#[derive(Debug, Serialize)]
pub struct Resend {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<ResendFirstType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<ResendSecondType>,
}