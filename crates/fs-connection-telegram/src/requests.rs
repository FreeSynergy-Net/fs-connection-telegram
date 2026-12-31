//! The requests of the abilities: what the caller hands in, and the JSON body of the Bot API that goes to the door.
//!
//! Pattern: Adapter. The caller's body is a small JSON of known fields only; the body that goes out is made from those fields alone, so a
//! caller can never choose a method, a path, a host or any other field of the Bot API. The wait of a fetch is clamped to the limits of
//! the account.

use std::time::Duration;

use fs_core_connections::{Refusal, RefusalCode};
use fs_module_message_contract::{AccountLimits, FetchWait};
use serde_json::{Value, json};

use crate::ChatRef;

fn refused(code: RefusalCode) -> Refusal {
    Refusal::new(code)
}

fn fields(body: &[u8]) -> Result<Value, Refusal> {
    serde_json::from_slice(body).map_err(|_| refused(RefusalCode::BadAddress))
}

/// The Bot API body of `message.send`: the caller's `{"chat": "<id or @name>", "text": "<1..limit characters>"}`.
pub fn send_body(body: &[u8], limits: &AccountLimits) -> Result<Vec<u8>, Refusal> {
    let value = fields(body)?;
    let chat = value
        .get("chat")
        .and_then(Value::as_str)
        .and_then(ChatRef::parse)
        .ok_or_else(|| refused(RefusalCode::BadAddress))?;
    let text = value
        .get("text")
        .and_then(Value::as_str)
        .ok_or_else(|| refused(RefusalCode::BadAddress))?;
    if text.is_empty() {
        return Err(refused(RefusalCode::BadAddress));
    }
    if text.chars().count() > limits.max_text_chars() {
        return Err(refused(RefusalCode::TooLarge));
    }
    Ok(json!({ "chat_id": chat.to_json(), "text": text })
        .to_string()
        .into_bytes())
}

/// The Bot API body of `message.fetch`: the caller's `{"after": <id of the last update handled, optional>, "wait_seconds": <seconds, optional>}`. Long
/// polling only; the wait is cut down to the limit of the account.
pub fn fetch_body(body: &[u8], limits: &AccountLimits) -> Result<Vec<u8>, Refusal> {
    let value = fields(body)?;
    let asked = Duration::from_secs(
        value
            .get("wait_seconds")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    );
    let wait = FetchWait::bounded(asked, limits);
    let mut out = json!({
        "timeout": wait.duration().as_secs(),
        "limit": limits.max_items_per_fetch(),
        "allowed_updates": ["message"],
    });
    // Telegram returns the updates with an id of at least `offset`: the update named by `after` is handled already, so ask from the next.
    if let Some(after) = value.get("after").and_then(Value::as_i64) {
        out["offset"] = Value::from(after.saturating_add(1));
    }
    Ok(out.to_string().into_bytes())
}

/// The Bot API body of `account.check`: nothing.
#[must_use]
pub fn check_body() -> Vec<u8> {
    b"{}".to_vec()
}
