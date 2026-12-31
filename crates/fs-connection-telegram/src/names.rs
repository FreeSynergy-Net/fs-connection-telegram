//! The words of this connection: the abilities it serves and the profile of its methods.
//!
//! Pattern: Value Objects over the checked `Ability` of the base; the words are data in one place (the profile file), never repeated in
//! code logic. The profile is the closed map the egress door reads: ability to Bot API method, POST only.

use std::collections::BTreeMap;

use fs_core_connections::Ability;

/// The ability that sends one text message.
pub const SEND: &str = "message.send";
/// The ability that fetches what arrived, by long polling.
pub const FETCH: &str = "message.fetch";
/// The ability that looks at the bot (`getMe`).
pub const CHECK: &str = "account.check";

const PROFILE: &str = include_str!("../profile/methods.toml");

/// The closed map of the abilities to the methods of the Bot API.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    methods: BTreeMap<String, String>,
}

impl Profile {
    /// The profile that ships in this package.
    ///
    /// # Panics
    /// Never for the shipped file (a row reads it); a broken file is a bug of the package.
    #[must_use]
    pub fn shipped() -> Self {
        Self::parse(PROFILE).expect("the shipped profile is valid")
    }

    /// Reads a profile from TOML text: ONE table `abilities` of word = method (strings), nothing else. Comments and blank lines are no
    /// entries, an unknown key, a non-string value or a word that is no ability is refused.
    ///
    /// Returns `None` when the text is no valid profile.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let top: toml::Table = text.parse().ok()?;
        if top.len() != 1 {
            return None;
        }
        let table = top.get("abilities")?.as_table()?;
        let mut methods = BTreeMap::new();
        for (word, method) in table {
            Ability::parse(word).ok()?;
            let method = method.as_str()?;
            let plain = !method.is_empty() && method.bytes().all(|b| b.is_ascii_alphanumeric());
            if !plain {
                return None;
            }
            methods.insert(word.clone(), method.to_owned());
        }
        Some(Self { methods })
    }

    /// The method of `ability`, or `None` when the ability is not in the closed map (the door refuses it before any network).
    #[must_use]
    pub fn method_of(&self, ability: &Ability) -> Option<&str> {
        self.methods.get(ability.as_str()).map(String::as_str)
    }

    /// The abilities of the map.
    #[must_use]
    pub fn abilities(&self) -> Vec<Ability> {
        self.methods
            .keys()
            .filter_map(|word| Ability::parse(word).ok())
            .collect()
    }
}
