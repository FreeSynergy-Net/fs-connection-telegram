# Open work – fs-connection-telegram

- [ ] The `ability -> method` map is data shipped in `crates/fs-connection-telegram/profile/methods.toml`; the egress door of the connection module must read it (closed map, POST, unknown ability refused before the network, the token joined from the lease). The door and the `retry_after` of a flood answer (the base `Refusal` carries only a code today) are cards of the base.
- [ ] The split rule `split_text` is used by the `MessageProvider` adapter (several sends for a long text); `call` itself refuses a text over the limit.
- [ ] Head 3: `Limits` and `Names` as data from the start (floors: stricter only; `retry_after` is a floor), read once at construction.
- [ ] Wire the real egress door of the connection module; no tag and no release before this is done.
- [ ] After the message-provider contract is released: the `MessageProvider` adapter in its own head.
- [ ] Unconfirmed facts to settle before they are relied on: bots per account, a bot creating groups, a captcha at BotFather.
- [ ] 31.12. Before the land head and before the door reads the profile: `Profile::shipped` parses `profile/methods.toml` with a TOML parser into a map (unknown keys refused), not line by line; add a row that comments and headers are no entries.
