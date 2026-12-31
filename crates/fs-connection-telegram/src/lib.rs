//! `fs-connection-telegram`: the Telegram connection of FreeSynergy (a bot).
//!
//! [`TelegramConnection`] implements the `Connection` of `fs-core-connections` for a Telegram bot: `account.check`, `message.send` and
//! `message.fetch` (long polling). It builds plain JSON and hands it to the one egress door; it holds no HTTP client, no token and no
//! address. The closed map of abilities to Bot API methods ships as data ([`Profile`]). The token never appears in an error or a log:
//! refusals are closed codes.
//!
//! Pattern: Facade: this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::missing_errors_doc)]

mod answer;
mod chat;
mod connection;
mod names;
mod requests;
mod split;

pub use answer::{judge, retry_after};
pub use chat::ChatRef;
pub use connection::TelegramConnection;
pub use names::{CHECK, FETCH, Profile, SEND};
pub use requests::{check_body, fetch_body, send_body};
pub use split::split_text;
