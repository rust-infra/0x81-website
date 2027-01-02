//! Telegram Mini App `initData` validation.

use chrono::Utc;
use hmac::{Hmac, Mac};
use sha2::Sha256;

use super::{AppError, TelegramInitUser};

type HmacSha256 = Hmac<Sha256>;

pub fn validate_telegram_init_data(
    bot_token: &str,
    init_data: &str,
) -> Result<TelegramInitUser, AppError> {
    if init_data.is_empty() {
        return Err(AppError::BadRequest("Empty initData".into()));
    }

    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut hash: Option<String> = None;
    for item in init_data.split('&') {
        let Some(eq) = item.find('=') else { continue };
        let key = &item[..eq];
        let value = item[eq + 1..].to_owned();
        if key == "hash" {
            hash = Some(value);
        } else {
            pairs.push((key.to_owned(), value));
        }
    }

    let hash = hash.ok_or_else(|| AppError::BadRequest("initData missing hash".into()))?;
    pairs.sort_by(|a, b| a.0.cmp(&b.0));
    let data_check_string = pairs
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("\n");

    let mut mac = HmacSha256::new_from_slice(bot_token.as_bytes())
        .map_err(|_| AppError::Internal("HMAC init failed".into()))?;
    mac.update(b"WebAppData");
    let secret_key = mac.finalize().into_bytes();

    let mut mac2 = HmacSha256::new_from_slice(&secret_key)
        .map_err(|_| AppError::Internal("HMAC init failed".into()))?;
    mac2.update(data_check_string.as_bytes());
    let expected = hex::decode(&hash).map_err(|_| AppError::BadRequest("invalid hash".into()))?;
    mac2.verify_slice(&expected)
        .map_err(|_| AppError::BadRequest("initData hash mismatch".into()))?;

    if let Some((_, auth_date)) = pairs.iter().find(|(key, _)| key == "auth_date")
        && let Ok(timestamp) = auth_date.parse::<i64>()
    {
        let now = Utc::now().timestamp();
        if (now - timestamp).abs() > 24 * 3600 {
            return Err(AppError::BadRequest("initData expired".into()));
        }
    }

    let user_json = pairs
        .iter()
        .find(|(key, _)| key == "user")
        .map(|(_, value)| percent_decode(value))
        .ok_or_else(|| AppError::BadRequest("initData missing user".into()))?;
    serde_json::from_str(&user_json)
        .map_err(|_| AppError::BadRequest("initData user parse failed".into()))
}

fn percent_decode(input: &str) -> String {
    fn hex_val(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex_val(bytes[index + 1]), hex_val(bytes[index + 2]))
        {
            out.push(high * 16 + low);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_init_data(bot_token: &str, user_json: &str, auth_date: i64) -> String {
        let mut mac = HmacSha256::new_from_slice(bot_token.as_bytes()).expect("hmac");
        mac.update(b"WebAppData");
        let secret = mac.finalize().into_bytes();
        let check = format!("auth_date={auth_date}\nuser={user_json}");
        let mut mac2 = HmacSha256::new_from_slice(&secret).expect("hmac");
        mac2.update(check.as_bytes());
        let hash = hex::encode(mac2.finalize().into_bytes());
        format!("auth_date={auth_date}&user={user_json}&hash={hash}")
    }

    #[test]
    fn accepts_valid_init_data() {
        let user = r#"{"id":123456789,"first_name":"Test","username":"tester"}"#;
        let init = build_init_data("123456:TESTTOKEN", user, Utc::now().timestamp());
        let parsed = validate_telegram_init_data("123456:TESTTOKEN", &init).expect("valid");
        assert_eq!(parsed.id, 123456789);
        assert_eq!(parsed.first_name.as_deref(), Some("Test"));
    }

    #[test]
    fn rejects_tampered_and_expired_init_data() {
        let user = r#"{"id":123456789,"first_name":"Test"}"#;
        let init = build_init_data("123456:TESTTOKEN", user, Utc::now().timestamp());
        let tampered = init.replace("Test", "Evil");
        assert!(validate_telegram_init_data("123456:TESTTOKEN", &tampered).is_err());

        let expired = build_init_data(
            "123456:TESTTOKEN",
            user,
            Utc::now().timestamp() - 2 * 24 * 3600,
        );
        assert!(validate_telegram_init_data("123456:TESTTOKEN", &expired).is_err());
    }
}
