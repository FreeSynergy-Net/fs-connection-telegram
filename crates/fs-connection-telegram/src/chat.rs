//! [`ChatRef`]: the checked name of a chat the bot writes to.
//!
//! Pattern: Value Object, parsed once at the edge. A chat is a number (a user, a group, a channel; groups and channels are negative) or
//! `@name` of a public channel (5 to 32 letters, digits and `_`). Nothing else reaches the body of a request.

/// A chat of Telegram.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatRef {
    /// The number of the chat.
    Id(i64),
    /// The `@name` of a public channel, without the `@`.
    Name(String),
}

impl ChatRef {
    /// Checks the text of a chat.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        if let Ok(id) = text.parse::<i64>() {
            return Some(Self::Id(id));
        }
        let name = text.strip_prefix('@')?;
        let plain = (5..=32).contains(&name.len())
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        plain.then(|| Self::Name(name.to_owned()))
    }

    /// The value for the `chat_id` field of the Bot API.
    #[must_use]
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Self::Id(id) => serde_json::Value::from(*id),
            Self::Name(name) => serde_json::Value::from(format!("@{name}")),
        }
    }
}
