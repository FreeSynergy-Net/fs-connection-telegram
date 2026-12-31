//! [`TelegramConnection`]: the `Connection` of the base for a Telegram bot.
//!
//! Pattern: Adapter + Template (the base trait with fail-closed defaults; only what this kind serves is overridden). Long polling only,
//! no webhook, no listener of its own. Every request goes through the door the module minted; the kind never sees the token, the
//! address or the method: the door maps the ability to the method with the shipped profile and joins the token from the lease. A
//! refusal is a closed code, never text of the service.

use fs_core_connections::{
    Ability, AccountStatus, Answer, Capabilities, Connection, EgressDoor, Refusal, RefusalCode,
    Request,
};
use fs_module_message_contract::AccountLimits;

use crate::answer::judge;
use crate::names::{CHECK, FETCH, Profile, SEND};
use crate::requests::{check_body, fetch_body, send_body};

/// A Telegram bot account, with the limits of its profile.
#[derive(Clone, Debug)]
pub struct TelegramConnection {
    limits: AccountLimits,
}

impl TelegramConnection {
    /// The connection with these limits (data, read once).
    #[must_use]
    pub const fn new(limits: AccountLimits) -> Self {
        Self { limits }
    }

    /// The limits of the account.
    #[must_use]
    pub const fn limits(&self) -> &AccountLimits {
        &self.limits
    }
}

fn ability(word: &str) -> Ability {
    Ability::parse(word).expect("a word of this crate is a valid ability")
}

impl Connection for TelegramConnection {
    fn check(&self, door: &dyn EgressDoor) -> Result<AccountStatus, Refusal> {
        let request = Request::new(ability(CHECK), check_body())?;
        match door.send(&request).and_then(|answer| judge(&answer)) {
            Ok(_) => Ok(AccountStatus::Ready),
            Err(refusal) if refusal.code() == RefusalCode::Forbidden => Ok(AccountStatus::Revoked),
            Err(refusal) => Err(refusal),
        }
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::new(Profile::shipped().abilities())
    }

    fn call(&self, door: &dyn EgressDoor, request: &Request) -> Result<Answer, Refusal> {
        let body = match request.ability().as_str() {
            SEND => send_body(request.body(), &self.limits)?,
            FETCH => fetch_body(request.body(), &self.limits)?,
            _ => return Err(Refusal::new(RefusalCode::Unsupported)),
        };
        let answer = door.send(&Request::new(request.ability().clone(), body)?)?;
        judge(&answer)?;
        Ok(answer)
    }
}
