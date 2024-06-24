use std::fmt;
use std::fmt::Formatter;

#[derive(Debug)]
pub enum APIResult {
    Success,
    InvalidMessage,
    NotRegisteredIP,
    InvalidBasicAuthentication,
    InvalidAccessToken,
    InvalidIP,
    InvalidAccount,
    InvalidBearerAuthentication,
    NoAccountExists,
    InvalidAccountPassword,
    ExceededAccessLimit,
    AccountPaused,
    NonMatchingAccessIP,
    MessageDoesNotExist,
    IsProcessingMessage,
    FailedToSendMessage,
    NonExistentResource,
    TooManyConnections,
    Unknown
}

impl From<i32> for APIResult {
    fn from(code: i32) -> Self {
        match code {
            1000 => APIResult::Success,
            2000 => APIResult::InvalidMessage,
            3000 => APIResult::NotRegisteredIP,
            3001 => APIResult::InvalidBasicAuthentication,
            3002 => APIResult::InvalidAccessToken,
            3003 => APIResult::InvalidIP,
            3004 => APIResult::InvalidAccount,
            3005 => APIResult::InvalidBearerAuthentication,
            3006 => APIResult::NoAccountExists,
            3007 => APIResult::InvalidAccountPassword,
            3008 => APIResult::ExceededAccessLimit,
            3009 => APIResult::AccountPaused,
            3010 => APIResult::NonMatchingAccessIP,
            3012 => APIResult::MessageDoesNotExist,
            3013 => APIResult::IsProcessingMessage,
            5000 => APIResult::FailedToSendMessage,
            5001 => APIResult::NonExistentResource,
            5004 => APIResult::TooManyConnections,
            _ => APIResult::Unknown
        }
    }
}

impl fmt::Display for APIResult {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                APIResult::Success => "성공",
                APIResult::InvalidMessage => "메시지가 유효하지 않음",
                APIResult::NotRegisteredIP => "비즈뿌리오 계정에 접속 허용 아이피가 등록되어있지 않음",
                APIResult::InvalidBasicAuthentication => "유효하지 않은 Basic Authentication",
                APIResult::InvalidAccessToken => "토큰이 유효하지 않음",
                APIResult::InvalidIP => "아이피가 유효하지 않음",
                APIResult::InvalidAccount => "계정이 유효하지 않음",
                APIResult::InvalidBearerAuthentication => "유효하지 않은 Bearer Authentication",
                APIResult::NoAccountExists => "존재하지 않은 비즈뿌리오 계정",
                APIResult::InvalidAccountPassword => "유효하지 않은 비즈뿌리오 계정 암호",
                APIResult::ExceededAccessLimit => "허용 접속 수 초과",
                APIResult::AccountPaused => "사용 중지된 비즈뿌리오 계정",
                APIResult::NonMatchingAccessIP => "접근 허용 IP 불일치",
                APIResult::MessageDoesNotExist => "존재하지 않은 메시지",
                APIResult::IsProcessingMessage => "완료 처리 되지 않은 메시지",
                APIResult::FailedToSendMessage => "발송 결과 재 요청 실패",
                APIResult::NonExistentResource => "잘못된 요청 URI 리소스",
                APIResult::TooManyConnections => "너무 많은 커넥션",
                _ => "알 수 없는 오류"
            }
        )
    }
}