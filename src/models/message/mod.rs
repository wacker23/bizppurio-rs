mod content;
mod sms;
mod lms;
mod mms;
mod resend;
mod types;

pub use content::Content;

pub use sms::Message as SmsMessage;
pub use lms::Message as LmsMessage;
pub use mms::Message as MmsMessage;

pub use types::{
    MessageBody,
    MessageType as Type,
    ResendFirstType,
    ResendSecondType
};

pub use resend::{
    Resend
};

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Message {
    #[allow(dead_code)]
    pub account: String,
    #[allow(dead_code)]
    #[serde(rename = "type")]
    pub message_type: Type,
    #[allow(dead_code)]
    pub from: String,
    #[allow(dead_code)]
    pub to: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[allow(dead_code)]
    pub content: Content,
    #[allow(dead_code)]
    #[serde(rename = "refkey")]
    pub ref_key: String,
    #[serde(skip_serializing_if = "Option::is_none", rename = "userinfo")]
    pub user_info: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resend: Option<Resend>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "recontent")]
    pub re_content: Option<Content>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "resellercode")]
    pub re_seller_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "sendtime")]
    pub send_time: Option<String>,
}
