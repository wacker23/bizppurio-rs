use serde::Serialize;

pub enum MessageBody {
    SMS(String),
    LMS(String, String),
    MMS(String, String)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageType {
    SMS,
    MMS,
    LMS,
    AT,
    AI,
    RCS
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ResendFirstType {
    SMS,
    MMS,
    LMS,
    AT,
    AI,
    RCS
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ResendSecondType {
    SMS,
    MMS
}