//! Reading the answer of the Bot API: ok or a closed refusal, and the wait a flood answer asks for.
//!
//! Pattern: Adapter from the service's answer to the closed refusal codes of the base. The text of the service is NEVER copied into a
//! refusal (it may echo a token or a URL): only the code is kept.

use std::time::Duration;

use fs_core_connections::{Answer, Refusal, RefusalCode};
use fs_module_message_contract::AccountLimits;

/// The answer when the service said `ok`, else the closed refusal of its error code.
pub fn judge(answer: &Answer) -> Result<serde_json::Value, Refusal> {
    let value: serde_json::Value =
        serde_json::from_slice(answer.body()).map_err(|_| Refusal::new(RefusalCode::Failed))?;
    if value.get("ok").and_then(serde_json::Value::as_bool) == Some(true) {
        return Ok(value);
    }
    let code = match value.get("error_code").and_then(serde_json::Value::as_i64) {
        Some(401 | 403) => RefusalCode::Forbidden,
        Some(429) => RefusalCode::NotReady,
        Some(400 | 404) => RefusalCode::BadAddress,
        _ => RefusalCode::Failed,
    };
    Err(Refusal::new(code))
}

/// The wait a flood answer (`retry_after` seconds) asks for, never below the floor of the account; `None` when the answer asks for none.
#[must_use]
pub fn retry_after(answer: &Answer, limits: &AccountLimits) -> Option<Duration> {
    let value: serde_json::Value = serde_json::from_slice(answer.body()).ok()?;
    let seconds = value.get("parameters")?.get("retry_after")?.as_u64()?;
    Some(limits.retry_after(Duration::from_secs(seconds)))
}
