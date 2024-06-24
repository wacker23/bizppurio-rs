use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use chrono::{DateTime, Utc};
use super::{
    Content,
    message::Type,
    Message,
    response,
    SmsMessage,
    LmsMessage,
    MmsMessage,
    Body,
    Token
};

#[derive(Debug)]
pub struct Client {
    account_id: String,
    secret: String,
    from: String,
    access_token: Arc<Mutex<Option<String>>>,
    expired: Arc<Mutex<Option<SystemTime>>>
}

impl Client {
    pub fn new(account_id: String, secret: String, from: String) -> Self {
        Client {
            account_id,
            secret,
            from,
            access_token: Arc::new(Mutex::new(None)),
            expired: Arc::new(Mutex::new(None)),
        }
    }

    fn make_request(&self, method: &str, uri: &str) -> reqwest::RequestBuilder {
        let endpoint_url = "https://api.bizppurio.com";

        let method = reqwest::Method::from_bytes(method.as_bytes()).unwrap();
        let client = reqwest::Client::new();
        client.request(method, format!("{endpoint_url}{uri}"))
            .header("Content-Type", "application/json; charset=utf-8")
    }

    async fn get_authorization(&mut self) -> Result<(String, SystemTime), reqwest::Error> {
        use base64::{Engine, prelude::BASE64_STANDARD};

        let auth_key = BASE64_STANDARD.encode(format!("{}:{}", self.account_id, self.secret));

        // request a http
        let client = self.make_request("POST", "/v1/token")
            .header("Authorization", format!("Basic {}", auth_key));
        let response = client.send().await?;
        let data = response.json::<Token>().await?;

        let expiry_time = chrono::NaiveDateTime::parse_from_str(&data.expired, "%Y%m%d%H%M%S")
            .map(|date_time| DateTime::<Utc>::from_naive_utc_and_offset(date_time, Utc).timestamp() as u64)
            .map(|timestamp| UNIX_EPOCH + Duration::from_secs(timestamp))
            .unwrap_or_else(|_| SystemTime::now());

        Ok((data.access_token, expiry_time))
    }

    async fn get_access_token(&mut self) -> String {
        let expiry_time = {
            let guard = self.expired.lock().unwrap();
            *guard
        };

        if expiry_time.map_or(true, |expiry_time| expiry_time <= SystemTime::now()) {
            if let Ok((new_token, new_expiry_time)) = self.get_authorization().await {
                let mut access_token = self.access_token.lock().unwrap();
                let mut expired = self.expired.lock().unwrap();
                *access_token = Some(new_token);
                *expired = Some(new_expiry_time);
            }
        }

        let token = {
            let guard = self.access_token.lock().unwrap();
            guard.clone()
        };
        token.unwrap()
    }

    pub async fn send_to(&mut self, phone_number: &str, payload: Body) -> Result<bool, reqwest::Error> {
        use uuid::Uuid;
        let access_token = self.get_access_token().await;

        // request a http
        let client = self.make_request("POST", "/v3/message")
            .header("Authorization", format!("Bearer {}", access_token));

        let message_id = Uuid::new_v4().to_string().replace('-', "");
        let (message_type, message_content) = match payload {
            Body::SMS(message) => (Type::SMS, Content {
                sms: Some(SmsMessage { message }),
                lms: None,
                mms: None
            }),
            Body::LMS(subject, message) => (Type::LMS, Content {
                sms: None,
                lms: Some(LmsMessage { subject, message }),
                mms: None
            }),
            Body::MMS(subject, message) => (Type::MMS, Content {
                sms: None,
                lms: None,
                mms: Some(MmsMessage { subject, message })
            })
        };
        let message = Message {
            account: self.account_id.clone(),
            message_type,
            from: self.from.clone(),
            to: String::from(phone_number),
            country: None,
            content: message_content,
            ref_key: message_id,
            user_info: None,
            resend: None,
            re_content: None,
            re_seller_code: None,
            send_time: None,
        };

        // send a message
        let res = client
            .json(&message)
            .send().await?;
        let result = res.json::<response::Message>().await?;
        let result_code = response::APIResult::from(result.code);
        let is_success = matches!(result_code, response::APIResult::Success);
        if !is_success {
            println!("{}", format!("{} - {}", result_code, result.description));
        } else {
            println!("{}", format!("{:?}", result));
        }

        Ok(is_success)
    }
}