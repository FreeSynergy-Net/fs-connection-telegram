//! The rows of the Telegram connection against a fake door: what reaches the door (ability and body only), what is refused before it,
//! and that nothing of the service's text becomes an error.
//!
//! Pattern: Table of rows over a Fake (Test Double) of the egress door.

use std::cell::RefCell;
use std::time::Duration;

use fs_connection_telegram::{
    CHECK, ChatRef, FETCH, Profile, SEND, TelegramConnection, judge, retry_after, split_text,
};
use fs_core_connections::{
    Ability, AccountId, AccountStatus, Answer, Connection, EgressDoor, Refusal, RefusalCode,
    Request,
};
use fs_module_message_contract::AccountLimits;

struct FakeDoor {
    account: AccountId,
    reply: Vec<u8>,
    seen: RefCell<Vec<(String, String)>>,
}

impl FakeDoor {
    fn replying(reply: &str) -> Self {
        Self {
            account: AccountId::parse("bot-one").expect("account"),
            reply: reply.as_bytes().to_vec(),
            seen: RefCell::new(Vec::new()),
        }
    }

    fn seen(&self) -> Vec<(String, String)> {
        self.seen.borrow().clone()
    }
}

impl EgressDoor for FakeDoor {
    fn account(&self) -> &AccountId {
        &self.account
    }

    fn send(&self, request: &Request) -> Result<Answer, Refusal> {
        self.seen.borrow_mut().push((
            request.ability().as_str().to_owned(),
            String::from_utf8_lossy(request.body()).into_owned(),
        ));
        Answer::new(self.reply.clone())
    }
}

fn limits() -> AccountLimits {
    AccountLimits::new(
        10,
        100,
        Duration::from_secs(1),
        Duration::from_secs(5),
        Duration::from_secs(30),
    )
    .expect("limits")
}

fn connection() -> TelegramConnection {
    TelegramConnection::new(limits())
}

fn request(word: &str, body: &str) -> Request {
    Request::new(
        Ability::parse(word).expect("ability"),
        body.as_bytes().to_vec(),
    )
    .expect("request")
}

fn limit(n: usize) -> std::num::NonZeroUsize {
    std::num::NonZeroUsize::new(n).expect("a non-zero limit")
}

const OK: &str = r#"{"ok":true,"result":[]}"#;

#[test]
fn the_connection_serves_the_three_abilities_of_the_shipped_profile() {
    let served = connection().capabilities();
    for word in [SEND, FETCH, CHECK] {
        assert!(
            served.serves(&Ability::parse(word).expect("ability")),
            "{word}"
        );
    }
    assert_eq!(served.served().len(), 3);
    let profile = Profile::shipped();
    assert_eq!(
        profile.method_of(&Ability::parse(SEND).expect("a")),
        Some("sendMessage")
    );
    assert_eq!(
        profile.method_of(&Ability::parse(FETCH).expect("a")),
        Some("getUpdates")
    );
    assert_eq!(
        profile.method_of(&Ability::parse(CHECK).expect("a")),
        Some("getMe")
    );
    assert_eq!(
        profile.method_of(&Ability::parse("message.delete").expect("a")),
        None
    );
}

#[test]
fn a_send_hands_the_door_only_the_known_fields_whatever_the_caller_adds() {
    let door = FakeDoor::replying(OK);
    let body = r#"{"chat":"-100123","text":"hi","method":"deleteChat","url":"http://evil/","host":"evil","parse_mode":"HTML"}"#;
    connection()
        .call(&door, &request(SEND, body))
        .expect("sent");
    let seen = door.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].0, SEND);
    let sent: serde_json::Value = serde_json::from_str(&seen[0].1).expect("json");
    assert_eq!(sent, serde_json::json!({"chat_id": -100_123, "text": "hi"}));
}

#[test]
fn a_bad_chat_an_empty_text_and_a_text_over_the_limit_are_refused_before_the_door() {
    let door = FakeDoor::replying(OK);
    let refused = |body: &str| {
        connection()
            .call(&door, &request(SEND, body))
            .expect_err("refused")
            .code()
    };
    assert_eq!(
        refused(r#"{"chat":"x y","text":"hi"}"#),
        RefusalCode::BadAddress
    );
    assert_eq!(
        refused(r#"{"chat":"1","text":""}"#),
        RefusalCode::BadAddress
    );
    assert_eq!(
        refused(r#"{"chat":"1","text":"12345678901"}"#),
        RefusalCode::TooLarge
    );
    assert_eq!(refused("not json"), RefusalCode::BadAddress);
    assert!(door.seen().is_empty(), "nothing reached the door");
}

#[test]
fn a_fetch_waits_at_most_the_limit_of_the_account_and_polls_long_only() {
    let door = FakeDoor::replying(OK);
    connection()
        .call(
            &door,
            &request(FETCH, r#"{"after":41,"wait_seconds":3600}"#),
        )
        .expect("fetched");
    connection()
        .call(&door, &request(FETCH, "{}"))
        .expect("fetched");
    let seen = door.seen();
    let first: serde_json::Value = serde_json::from_str(&seen[0].1).expect("json");
    assert_eq!(first["timeout"], 30, "clamped to max_fetch_wait");
    assert_eq!(
        first["offset"], 42,
        "after is the last update handled: ask from the next"
    );
    assert_eq!(first["limit"], 100);
    assert_eq!(first["allowed_updates"], serde_json::json!(["message"]));
    let second: serde_json::Value = serde_json::from_str(&seen[1].1).expect("json");
    assert_eq!(second["timeout"], 0);
    assert!(second.get("offset").is_none());
}

#[test]
fn an_unknown_ability_is_refused_and_never_reaches_the_door() {
    let door = FakeDoor::replying(OK);
    let refused = connection()
        .call(&door, &request("message.delete", "{}"))
        .expect_err("refused");
    assert_eq!(refused.code(), RefusalCode::Unsupported);
    assert_eq!(door.seen().len(), 0);
}

#[test]
fn the_text_of_the_service_never_becomes_an_error_and_a_revoked_token_is_a_status() {
    let secret = "123456:SECRET-TOKEN";
    let echo = format!(
        r#"{{"ok":false,"error_code":401,"description":"Unauthorized at /bot{secret}/getMe"}}"#
    );
    let door = FakeDoor::replying(&echo);
    assert_eq!(
        connection().check(&door).expect("status"),
        AccountStatus::Revoked
    );
    let refused = connection()
        .call(&door, &request(SEND, r#"{"chat":"1","text":"hi"}"#))
        .expect_err("refused");
    assert_eq!(refused.code(), RefusalCode::Forbidden);
    for text in [format!("{refused}"), format!("{refused:?}")] {
        assert!(!text.contains("SECRET"), "{text}");
    }
    let answer = Answer::new(echo.into_bytes()).expect("answer");
    assert!(
        !format!("{answer:?}").contains("SECRET"),
        "an answer prints its size only"
    );
}

#[test]
fn a_flood_answer_is_not_ready_and_its_wait_is_never_below_the_floor() {
    let flood =
        Answer::new(br#"{"ok":false,"error_code":429,"parameters":{"retry_after":2}}"#.to_vec())
            .expect("answer");
    assert_eq!(
        judge(&flood).expect_err("refused").code(),
        RefusalCode::NotReady
    );
    assert_eq!(retry_after(&flood, &limits()), Some(Duration::from_secs(5)));
    let long =
        Answer::new(br#"{"ok":false,"error_code":429,"parameters":{"retry_after":60}}"#.to_vec())
            .expect("answer");
    assert_eq!(retry_after(&long, &limits()), Some(Duration::from_secs(60)));
    let none = Answer::new(OK.as_bytes().to_vec()).expect("answer");
    assert_eq!(retry_after(&none, &limits()), None);
}

#[test]
fn a_ready_bot_is_ready_and_a_broken_answer_is_failed() {
    let door = FakeDoor::replying(r#"{"ok":true,"result":{"id":1,"is_bot":true}}"#);
    assert_eq!(
        connection().check(&door).expect("status"),
        AccountStatus::Ready
    );
    assert_eq!(door.seen()[0].0, CHECK);
    let broken = FakeDoor::replying("<html>");
    assert_eq!(
        connection().check(&broken).expect_err("refused").code(),
        RefusalCode::Failed
    );
}

#[test]
fn a_chat_is_a_number_or_a_public_name_and_nothing_else() {
    assert_eq!(ChatRef::parse("-1001234"), Some(ChatRef::Id(-1_001_234)));
    assert_eq!(
        ChatRef::parse("@mychannel"),
        Some(ChatRef::Name("mychannel".to_owned()))
    );
    for bad in ["", "@", "@abcd", "@has space", "abc", "@a/b/c/d", "1.5"] {
        assert_eq!(ChatRef::parse(bad), None, "{bad}");
    }
}

#[test]
fn a_long_text_splits_at_a_line_break_or_space_and_loses_nothing() {
    assert_eq!(split_text("short", limit(10)), vec!["short"]);
    assert_eq!(
        split_text("aaaa bbbb cccc", limit(9)),
        vec!["aaaa bbbb", "cccc"]
    );
    assert_eq!(
        split_text("abcdefghij", limit(4)),
        vec!["abcd", "efgh", "ij"]
    );
    assert_eq!(split_text("ab\ncd", limit(4)), vec!["ab", "cd"]);
    let text = "é".repeat(25);
    let pieces = split_text(&text, limit(10));
    assert_eq!(pieces.concat(), text);
    assert!(
        pieces
            .iter()
            .all(|p| p.chars().count() <= 10 && !p.is_empty())
    );
    assert_eq!(split_text("", limit(10)).len(), 0);
}

#[test]
fn a_profile_is_a_table_of_words_and_comments_and_other_keys_are_no_entries() {
    let ok = "# a comment with a = in it: \"message.send\" = \"deleteChat\"\n[abilities]\n\"message.send\" = \"sendMessage\" # note = x\n";
    let profile = Profile::parse(ok).expect("valid");
    assert_eq!(profile.abilities().len(), 1, "the comment is no entry");
    assert_eq!(
        profile.method_of(&Ability::parse(SEND).expect("a")),
        Some("sendMessage")
    );
    for bad in [
        "[abilities]\n\"message.send\" = 5\n",
        "[abilities]\n\"Bad Word\" = \"x\"\n",
        "[abilities]\n\"message.send\" = \"send/Message\"\n",
        "[abilities]\n\"message.send\" = \"sendMessage\"\n[more]\nx = \"y\"\n",
        "\"message.send\" = \"sendMessage\"\n",
        "not toml [",
    ] {
        assert_eq!(Profile::parse(bad), None, "{bad}");
    }
}
