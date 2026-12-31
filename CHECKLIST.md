# Open work – fs-connection-telegram

- [ ] Head 2: `Connection` of `fs-core-connections` over the fake door of the base kit: `check` (`getMe`), `capabilities`, `send` (text 1 to 4096 characters, split rule, `retry_after` honoured), `fetch` (long polling cursor); rows: the token is never in an error text, a log line or a URL that is logged (the door logs host and method only).
- [ ] Head 3: `Limits` and `Names` as data from the start (floors: stricter only; `retry_after` is a floor), read once at construction.
- [ ] Wire the real egress door of the connection module; no tag and no release before this is done.
- [ ] After the message-provider contract is released: the `MessageProvider` adapter in its own head.
- [ ] Unconfirmed facts to settle before they are relied on: bots per account, a bot creating groups, a captcha at BotFather.
- [ ] 31.12. Head 2: add the two CI callers (check, windows) together with the Cargo workspace, pinned to the tool main of that day (callers without a Cargo.toml make the first main red).
