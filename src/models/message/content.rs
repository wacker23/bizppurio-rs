use serde::Serialize;
use super::{
    LmsMessage,
    MmsMessage,
    SmsMessage
};

#[derive(Debug, Serialize)]
pub struct Content {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms: Option<SmsMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lms: Option<LmsMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mms: Option<MmsMessage>,
}