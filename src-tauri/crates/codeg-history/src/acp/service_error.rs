//! A service error envelope, read down to the message it carries.
//!
//! codex keeps a provider's error body verbatim as a turn error's message. For
//! some failures, an HTTP 400 for a model the account cannot use for one, that
//! body is a JSON envelope:
//!
//! ```text
//! {"type":"error","status":400,"error":{"type":"invalid_request_error","message":"…"}}
//! ```
//!
//! codex-acp 2.1.1 (#572) reads the message out of it for the `sessionFailure`
//! title, but still forwards the raw JSON as a failed compaction's `error`,
//! which the compaction card shows (live: a compaction whose model request
//! gets that 400 reaches codeg as a readable banner beside a card reading the
//! JSON). [`readable_service_error_message`] is the adapter's
//! `readableServiceErrorMessage`, rule for rule and with JavaScript's idea of
//! a blank message, so the card reads the sentence the banner does. One input
//! it cannot follow: a body escaping a lone surrogate (`"\ud800"`), which
//! `JSON.parse` takes and serde_json refuses, so that body stays as written.
//!
//! codex-acp 2.3.0 (#668) adds one rule ahead of the envelope: an
//! `invalid_encrypted_content` error reads as a sentence explaining it
//! ([`INVALID_ENCRYPTED_CONTENT_MESSAGE`]). codex resends the encrypted
//! reasoning of earlier turns, which only the provider (or account) that
//! encrypted it can read, so a thread whose provider changed fails every turn
//! with it. The adapter puts the sentence on the `sessionFailure` title only;
//! the same rule here gives it to the line a reloaded failed turn draws and to
//! a failed compaction's card.
//!
//! codex-acp 2.4.0 (#697) adds one more rule, ahead of both: a ChatGPT login
//! looks its workspace up on chatgpt.com before each model request, and when
//! that lookup gets no answer the turn fails with one of two bare texts
//! ([`WORKSPACE_ROUTING_UNAVAILABLE_MESSAGES`]). They read as a sentence that
//! says so, with the original text kept at its end.

use serde_json::Value;

use crate::acp::js_text::is_js_blank;

/// An approval reviewer is a separate execution gate, not a main-session limit.
/// Never use this code to automatically replay an approval-rejected action.
pub const APPROVAL_REVIEW_TURN_LIMIT_CODE: &str = "approval_review_turn_limit_exceeded";

pub const APPROVAL_REVIEW_TURN_LIMIT_MESSAGE: &str =
    "Execution was blocked because the approval service reached its model-turn limit. \
The command was not executed; this is not a repository-permission error. \
Restore the approval service, then explicitly review the action before retrying.";

/// codex-acp 2.3.0's `INVALID_ENCRYPTED_CONTENT_MESSAGE`, word for word.
pub const INVALID_ENCRYPTED_CONTENT_MESSAGE: &str =
    "The current provider can't read this thread's earlier reasoning, \
which another provider or account encrypted. This happens after the provider changes in a thread. \
Switch back to the previous provider or start a new thread.";

/// The provider error code the explanation is for.
const INVALID_ENCRYPTED_CONTENT_CODE: &str = "invalid_encrypted_content";

/// Codex's stream transport failure: the response closed before the model
/// finished. It arrives as plain text with no JSON error code, so the
/// prefix is the only stable carrier we can match.
pub const STREAM_DISCONNECTED_CODE: &str = "stream_disconnected_before_completion";
const STREAM_DISCONNECTED_PREFIX: &str = "stream disconnected before completion";

/// A generic upstream rate limit, as opposed to the session's model-turn
/// limit. The latter is matched by its own advice text and must never be
/// confused with this one: turn-limit recovery can compact the session,
/// while a rate limit can only wait and retry in place.
pub const RATE_LIMIT_EXCEEDED_CODE: &str = "rate_limit_exceeded";
const RATE_LIMIT_TEXT_PREFIX: &str = "rate limit exceeded";
const RATE_LIMIT_CODES: &[&str] = &[RATE_LIMIT_EXCEEDED_CODE, "rate_limit_error"];

/// Provider codes that mean a generic rate limit, normalised to
/// [`RATE_LIMIT_EXCEEDED_CODE`] by the recovery worker's intake.
pub fn is_rate_limit_code(code: &str) -> bool {
    RATE_LIMIT_CODES
        .iter()
        .any(|known| code.eq_ignore_ascii_case(known))
}

/// codex-acp 2.4.0's `ACCOUNT_READ_UNAVAILABLE_MESSAGES`: the whole error text
/// of a workspace lookup that got no answer from the ChatGPT backend. Matched
/// exactly, as the adapter's `Set.has` does.
const WORKSPACE_ROUTING_UNAVAILABLE_MESSAGES: &[&str] = &[
    "workspace routing discovery failed",
    "workspace routing discovery timed out",
];

/// codex-acp 2.4.0's `workspaceRoutingUnavailableMessage`, word for word.
fn workspace_routing_unavailable_message(text: &str) -> String {
    format!(
        "Codex can't reach chatgpt.com to look up your ChatGPT workspace. \
Check your network connection and any proxy, VPN, or firewall that blocks chatgpt.com, then try again. \
({text})"
    )
}

/// The error types the adapter recognizes. Any other type is not the envelope.
const SERVICE_ERROR_TYPES: &[&str] = &[
    "invalid_request_error",
    "server_error",
    "rate_limit_error",
    "insufficient_quota",
    "authentication_error",
    "permission_error",
    "not_found_error",
    "conflict_error",
    "overloaded_error",
];

/// The message of a known service error envelope, the explanation of an
/// `invalid_encrypted_content` error or of an unreachable workspace lookup, or
/// `None` for any other text, which then stays as it is.
///
/// Strict on purpose, like the adapter: a key beyond `type`/`status`/`error`
/// (or beyond `type`/`message`/`code`/`param` inside `error`), a status that is
/// not a whole number from 400 to 599, an unknown error type, a non-string
/// `code`/`param`, or a blank message all mean the text is something else, and
/// custom JSON a provider wrote is never cut down to one field of it. The
/// encrypted-content check comes first and reads any JSON, as the adapter's
/// does: its gateway shapes carry keys the envelope rule refuses.
pub fn readable_service_error_message(text: &str) -> Option<String> {
    if agent_error_code(text).as_deref() == Some(APPROVAL_REVIEW_TURN_LIMIT_CODE) {
        return Some(APPROVAL_REVIEW_TURN_LIMIT_MESSAGE.to_string());
    }
    if WORKSPACE_ROUTING_UNAVAILABLE_MESSAGES.contains(&text) {
        return Some(workspace_routing_unavailable_message(text));
    }
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return None;
    };
    if is_invalid_encrypted_content_error(&value) {
        return Some(INVALID_ENCRYPTED_CONTENT_MESSAGE.to_string());
    }
    let Value::Object(envelope) = value else {
        return None;
    };
    if envelope
        .keys()
        .any(|key| !matches!(key.as_str(), "type" | "status" | "error"))
        || envelope.get("type").and_then(Value::as_str) != Some("error")
    {
        return None;
    }
    // A JSON number, whole (`400.0` is), in the error range.
    let status = envelope.get("status")?.as_f64()?;
    if status.fract() != 0.0 || !(400.0..=599.0).contains(&status) {
        return None;
    }
    let Value::Object(error) = envelope.get("error")? else {
        return None;
    };
    if error
        .keys()
        .any(|key| !matches!(key.as_str(), "type" | "message" | "code" | "param"))
        || !error
            .get("type")
            .and_then(Value::as_str)
            .is_some_and(|kind| SERVICE_ERROR_TYPES.contains(&kind))
        || ["code", "param"].iter().any(|key| {
            error
                .get(*key)
                .is_some_and(|v| !v.is_null() && !v.is_string())
        })
    {
        return None;
    }
    let message = error.get("message")?.as_str()?;
    (!is_js_blank(message)).then(|| message.to_string())
}

/// The adapter's `isInvalidEncryptedContentError`: a provider error
/// `{"error": {"code": "invalid_encrypted_content", …}}` (bare, or inside
/// codex's service envelope), or a gateway's error that carries it in
/// `error.metadata` — as `provider_error_code`, or inside the provider's raw
/// body, a JSON string in `metadata.raw` that is read the same way.
fn is_invalid_encrypted_content_error(value: &Value) -> bool {
    let Some(Value::Object(error)) = value.as_object().and_then(|object| object.get("error"))
    else {
        return false;
    };
    if error.get("code").and_then(Value::as_str) == Some(INVALID_ENCRYPTED_CONTENT_CODE) {
        return true;
    }
    let Some(Value::Object(metadata)) = error.get("metadata") else {
        return false;
    };
    metadata.get("provider_error_code").and_then(Value::as_str)
        == Some(INVALID_ENCRYPTED_CONTENT_CODE)
        || metadata
            .get("raw")
            .and_then(Value::as_str)
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
            .is_some_and(|raw| is_invalid_encrypted_content_error(&raw))
}

/// The provider error code carried by an agent's error text, if any.
///
/// Deliberately as lenient as [`is_invalid_encrypted_content_error`] is about
/// its one code: the raw text a provider wrote is not a strict service envelope
/// (a gateway may drop `status`/`type` entirely), so only the shape that holds
/// the code matters. Reads `error.code`, a gateway's
/// `error.metadata.provider_error_code`, and a provider body embedded as a
/// JSON string in `error.metadata.raw`, including ACP message/data wrappers.
/// Also recognizes the exact limit advice when an adapter unwraps its message.
/// Other non-JSON text, missing/non-string codes and empty codes return `None`. This is what lets a turn-level
/// error (e.g. `session_turn_limit_exceeded`) travel as a structured code on
/// `AcpEvent::Error` instead of being buried in the message.
pub fn agent_error_code(text: &str) -> Option<String> {
    agent_error_code_in_text(text, 8)
}

fn agent_error_code_in_text(text: &str, remaining: usize) -> Option<String> {
    if remaining == 0 {
        return None;
    }
    if is_approval_review_turn_limit(text) {
        return Some(APPROVAL_REVIEW_TURN_LIMIT_CODE.to_string());
    }
    if let Ok(value) = serde_json::from_str::<Value>(text) {
        return agent_error_code_in_value(&value, remaining - 1);
    }
    // ACP's Display can prefix the body and append another JSON value.
    // Read one value, not the whole suffix, so metadata cannot hide the code.
    // A value that carries no code must not stop the search either: codex
    // appends its retry metadata (`codexErrorInfo`, `turnId`, …) as JSON to
    // a provider error whose actionable advice is in the text before it.
    if let Some(start) = text.find('{') {
        if let Some(Ok(value)) = serde_json::Deserializer::from_str(&text[start..])
            .into_iter::<Value>()
            .next()
        {
            if let Some(code) = agent_error_code_in_value(&value, remaining - 1) {
                return Some(code);
            }
        }
    }
    if is_stream_disconnect_error(text) {
        return Some(STREAM_DISCONNECTED_CODE.to_string());
    }
    if has_session_turn_limit_advice(text) {
        return Some("session_turn_limit_exceeded".to_string());
    }
    is_rate_limit_error_text(text).then(|| RATE_LIMIT_EXCEEDED_CODE.to_string())
}

/// Only the execution runtime's fail-closed rejection qualifies. A command
/// printing a log/fixture starts with its ordinary execution-result envelope,
/// not this prefix; quoted tool/user data is not an error carrier either.
pub fn is_approval_review_turn_limit(text: &str) -> bool {
    let text = text.trim();
    let text = text.strip_prefix("ACP protocol error: ").unwrap_or(text);
    let text = text.strip_prefix("Internal error: ").unwrap_or(text);
    ["exec_command", "shell_command"]
        .iter()
        .any(|tool| text.starts_with(&format!("{tool} failed: CreateProcess {{ message:")))
        && text.contains("Rejected(")
        && text.contains("This action was rejected due to unacceptable risk.")
        && text.contains("Reason: Automatic approval review failed:")
        && has_session_turn_limit_advice(text)
}

/// Agent-label and transport prefixes codeg/codex-acp put in front of a raw
/// provider message must not hide the error we are matching.
fn is_stream_disconnect_error(text: &str) -> bool {
    let text = text.trim();
    let text = text.strip_prefix("ACP protocol error: ").unwrap_or(text);
    let text = text.strip_prefix("Internal error: ").unwrap_or(text);
    let text = text.strip_prefix("Codex: ").unwrap_or(text);
    let text = text.strip_prefix("Codex：").unwrap_or(text);
    text.to_ascii_lowercase()
        .starts_with(STREAM_DISCONNECTED_PREFIX)
}

/// A bare "rate limit exceeded: …" from an upstream relay. Adapters and the
/// ACP transport put their own prefixes in front of the provider's words;
/// none of them may hide the match. The prefix is deliberately specific: a
/// `"This conversation has reached a rate limit"` advice is turn-limit
/// wording, not a generic rate limit, and stays unrecognised here.
fn is_rate_limit_error_text(text: &str) -> bool {
    let text = text.trim();
    let text = text.strip_prefix("ACP protocol error: ").unwrap_or(text);
    let text = text.strip_prefix("Internal error: ").unwrap_or(text);
    let text = text.strip_prefix("Codex: ").unwrap_or(text);
    let text = text.strip_prefix("Codex：").unwrap_or(text);
    let text = text.strip_prefix("429: ").unwrap_or(text);
    text.to_ascii_lowercase()
        .starts_with(RATE_LIMIT_TEXT_PREFIX)
}

fn has_session_turn_limit_advice(text: &str) -> bool {
    // Some relays refuse a turn at a context-size threshold instead of a
    // turn count. Require the explicit handoff, not a context warning alone.
    static CONTEXT_HANDOFF: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r"当前会话上下文已接近 *[1-9][0-9]*[Kk] *上限[，,] *请(?:直接)?新开(?:一个)?会话继续",
        )
        .expect("valid context limit advice pattern")
    });
    // Match the provider's specific limit advice, never /compact alone.
    let has_turn_count = |prefix: &str, suffix: &str| {
        text.split_once(prefix)
            .and_then(|(_, rest)| rest.split_once(suffix))
            .is_some_and(|(count, _)| count.parse::<u64>().is_ok_and(|count| count > 0))
    };
    (text.contains("/compact")
        && text.contains("/new")
        && (has_turn_count("This conversation has reached ", " model turns.")
            || has_turn_count("当前会话模型已回复 ", " 轮，达到上限。")))
        // Some relays surface the model-turn limit with a plain "start a new
        // session" instruction and no /compact advice at all, e.g.
        // "当前会话已达 100 轮上限，请新开会话继续（前面已完成对话不受影响）".
        || (has_turn_count("当前会话已达 ", " 轮上限") && text.contains("新开会话"))
        || CONTEXT_HANDOFF.is_match(text)
}

/// A provider error *type* that gateways sometimes put into `error.code` while
/// leaving the actionable detail in `error.message`. It is not a specific
/// error code and must not shadow an explicit turn-limit advice in the message.
fn is_generic_provider_error_type(code: &str) -> bool {
    matches!(code, "invalid_request_error" | "server_error" | "api_error")
}

fn agent_error_code_in_value(value: &Value, remaining: usize) -> Option<String> {
    if remaining == 0 {
        return None;
    }
    if let Some(text) = value.as_str() {
        return agent_error_code_in_text(text, remaining - 1);
    }
    let error = value.get("error").unwrap_or(value);
    // A gateway may label the outer request as a main-session limit even
    // though its actual message is an execution-approval rejection. Preserve
    // that safety boundary before considering an outer code or auto-recovery.
    for carrier in [
        error.get("message"),
        error.get("data"),
        error.get("details"),
        error
            .get("metadata")
            .and_then(|metadata| metadata.get("raw")),
    ]
    .into_iter()
    .flatten()
    {
        if agent_error_code_in_value(carrier, remaining - 1).as_deref()
            == Some(APPROVAL_REVIEW_TURN_LIMIT_CODE)
        {
            return Some(APPROVAL_REVIEW_TURN_LIMIT_CODE.to_string());
        }
    }
    if let Some(code) = error.get("code").and_then(Value::as_str) {
        if !code.is_empty() {
            // Gateways sometimes put a generic provider error *type* here
            // (`invalid_request_error`) while the real turn-limit signal is in
            // `error.message`. Do not let that generic value shadow the advice.
            if is_generic_provider_error_type(code)
                && [error.get("message"), error.get("data"), error.get("details")]
                    .into_iter()
                    .flatten()
                    .any(|carrier| {
                        agent_error_code_in_value(carrier, remaining - 1).as_deref()
                            == Some("session_turn_limit_exceeded")
                    })
            {
                return Some("session_turn_limit_exceeded".to_string());
            }
            return Some(
                if is_rate_limit_code(code) {
                    RATE_LIMIT_EXCEEDED_CODE
                } else {
                    code
                }
                .to_string(),
            );
        }
    }
    // A gateway may name a generic rate limit by HTTP 429, by a provider
    // code, or by the service-error type instead of our canonical code.
    let is_429 = |field: Option<&Value>| {
        field.and_then(Value::as_i64) == Some(429) || field.and_then(Value::as_str) == Some("429")
    };
    if is_429(value.get("status"))
        || is_429(error.get("status"))
        || is_429(error.get("code"))
        || error
            .get("code")
            .and_then(Value::as_str)
            .is_some_and(is_rate_limit_code)
        || error
            .get("type")
            .and_then(Value::as_str)
            .is_some_and(is_rate_limit_code)
    {
        return Some(RATE_LIMIT_EXCEEDED_CODE.to_string());
    }
    if let Some(metadata) = error.get("metadata") {
        if metadata
            .get("provider_error_code")
            .and_then(Value::as_str)
            .is_some_and(is_rate_limit_code)
        {
            return Some(RATE_LIMIT_EXCEEDED_CODE.to_string());
        }
        if let Some(code) = metadata.get("provider_error_code").and_then(Value::as_str) {
            if !code.is_empty() {
                return Some(code.to_string());
            }
        }
        if let Some(code) = metadata
            .get("raw")
            .and_then(|raw| agent_error_code_in_value(raw, remaining - 1))
        {
            return Some(code);
        }
    }
    // Only follow error carriers, never arbitrary fields that could hold a
    // quoted error from an unrelated tool result or user message.
    ["error", "message", "data", "details"]
        .into_iter()
        .find_map(|key| {
            value
                .get(key)
                .and_then(|nested| agent_error_code_in_value(nested, remaining - 1))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // codex-acp 2.1.1's own cases (`src/__tests__/ServiceErrorMessage.test.ts`).

    const MESSAGE: &str = "The model is not supported with this account.";

    fn envelope() -> Value {
        json!({"type": "error", "status": 400, "error": {"type": "invalid_request_error", "message": MESSAGE}})
    }

    fn with(mut value: Value, path: &[&str], field: Value) -> Value {
        let mut target = &mut value;
        for key in &path[..path.len() - 1] {
            target = target.get_mut(*key).expect("path exists");
        }
        target[path[path.len() - 1]] = field;
        value
    }

    #[test]
    fn reads_every_known_envelope_type() {
        for kind in SERVICE_ERROR_TYPES {
            let text = with(envelope(), &["error", "type"], json!(kind)).to_string();
            assert_eq!(
                readable_service_error_message(&text).as_deref(),
                Some(MESSAGE),
                "{kind}"
            );
        }
    }

    #[test]
    fn reads_the_optional_standard_fields() {
        for (code, param) in [
            (json!("unsupported_model"), json!("model")),
            (Value::Null, Value::Null),
        ] {
            let text = with(
                with(envelope(), &["error", "code"], code),
                &["error", "param"],
                param,
            )
            .to_string();
            assert_eq!(
                readable_service_error_message(&text).as_deref(),
                Some(MESSAGE)
            );
        }
    }

    #[test]
    fn leaves_every_other_text_alone() {
        let mut cases: Vec<String> = [
            "Plain error text",
            "",
            "{not json}",
            "null",
            "[]",
            "\"json string\"",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        cases.push(json!({"error": {"message": MESSAGE}}).to_string());
        cases.push(with(envelope(), &["custom"], json!(true)).to_string());
        cases.push(with(envelope(), &["type"], json!("custom")).to_string());
        cases.push(with(envelope(), &["status"], json!("400")).to_string());
        for status in [json!(200), json!(399), json!(600), json!(400.5)] {
            cases.push(with(envelope(), &["status"], status).to_string());
        }
        cases.push(with(envelope(), &["error", "type"], json!("custom_error")).to_string());
        cases.push(with(envelope(), &["error", "custom"], json!(true)).to_string());
        cases.push(with(envelope(), &["error", "code"], json!(123)).to_string());
        cases.push(with(envelope(), &["error", "param"], json!({"name": "model"})).to_string());
        cases.push(with(envelope(), &["error", "type"], json!(123)).to_string());
        cases.push(with(envelope(), &["error", "message"], json!("")).to_string());
        cases.push(with(envelope(), &["error", "message"], json!("  ")).to_string());
        cases.push(with(envelope(), &["error", "message"], json!(123)).to_string());
        for text in cases {
            assert_eq!(readable_service_error_message(&text), None, "{text}");
        }
    }

    // codeg's own cases.

    /// JSON writes a whole status as `400.0` just as validly as `400`, and the
    /// adapter's `Number.isInteger` takes both.
    #[test]
    fn a_whole_status_written_as_a_float_is_still_whole() {
        let text = r#"{"type":"error","status":400.0,"error":{"type":"invalid_request_error","message":"m"}}"#;
        assert_eq!(readable_service_error_message(text).as_deref(), Some("m"));
    }

    /// The live body: codex hands the body on with whatever spacing the server
    /// used, and the message keeps its own.
    #[test]
    fn reads_the_body_codex_handed_on_live() {
        let text = "{\"type\": \"error\", \"status\": 400, \"error\": {\"type\": \"invalid_request_error\", \"message\": \"The 'fake-model' model is not supported when using Codex with a ChatGPT account.\"}}";
        assert_eq!(
            readable_service_error_message(text).as_deref(),
            Some(
                "The 'fake-model' model is not supported when using Codex with a ChatGPT account."
            )
        );
    }

    /// claude's API error body has no `status` and carries a `request_id`; it is
    /// not this envelope and is never cut down.
    #[test]
    fn an_anthropic_error_body_is_not_the_envelope() {
        let text = r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"},"request_id":"req_1"}"#;
        assert_eq!(readable_service_error_message(text), None);
    }

    /// Inputs run through codex-acp 2.1.1's own `readableServiceErrorMessage`
    /// under Node 24, each with what it returned (`None` where it returned the
    /// text unchanged). The one input it reads and this cannot is the body
    /// escaping a lone surrogate, listed as `None` (see the module docs).
    const ADAPTER_READ: &[(&str, Option<&str>)] = &[
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The model is not supported.\"}}", Some("The model is not supported.")),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The model is not supported.\",\"code\":\"c\",\"param\":\"p\"}}", Some("The model is not supported.")),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The model is not supported.\",\"code\":null,\"param\":null}}", Some("The model is not supported.")),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The model is not supported.\",\"code\":1}}", None),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The model is not supported.\",\"param\":{}}}", None),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The model is not supported.\",\"extra\":1}}", None),
        ("{\"type\":\"error\",\"status\":400.0,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", Some("m")),
        ("{\"type\":\"error\",\"status\":4e2,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", Some("m")),
        ("{\"type\":\"error\",\"status\":-0,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", None),
        ("{\"type\":\"error\",\"status\":1e400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", None),
        ("{\"type\":\"error\",\"status\":599.9999999999999,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", None),
        ("{\"type\":\"error\",\"status\":599.99999999999999999,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", None),
        ("{\"type\":\"error\",\"status\":399.99999999999999999,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", Some("m")),
        ("{\"type\":\"error\",\"status\":599,\"error\":{\"type\":\"overloaded_error\",\"message\":\"m\"}}", Some("m")),
        ("{\"type\":\"error\",\"status\":true,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", None),
        ("{\"type\":\"error\",\"status\":400,\"error\":null}", None),
        ("{\"type\":\"error\",\"status\":400,\"error\":[]}", None),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"a\",\"message\":\"b\"}}", Some("b")),
        ("{\"type\":\"error\",\"type\":\"x\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", None),
        ("{\"type\":\"x\",\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", Some("m")),
        ("  {\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}\n", Some("m")),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"\\u0085\"}}", Some("\u{85}")),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"\\ufeff\"}}", None),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\" \\u3000x \"}}", Some(" \u{3000}x ")),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"\\ud800\",\"message\":\"m\"}}", None),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"insufficient_quota\",\"message\":\"q\"}}", Some("q")),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"usage_limit_reached\",\"message\":\"q\"}}", None),
        ("{\"type\":\"error\",\"status\":\"400\",\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", None),
        ("unexpected status 400 Bad Request: {\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\"}}", None),
        ("", None),
        ("null", None),
        ("[]", None),
        ("\"s\"", None),
        ("{}", None),
    ];

    #[test]
    fn reads_exactly_what_the_adapter_reads() {
        for (text, want) in ADAPTER_READ {
            assert_eq!(
                readable_service_error_message(text).as_deref(),
                *want,
                "{text:?}"
            );
        }
    }

    // codex-acp 2.3.0's own encrypted-content cases
    // (`src/__tests__/ServiceErrorMessage.test.ts`, #668).

    fn provider_error(code: &str) -> Value {
        json!({
            "message": "The encrypted content for item rs_1 could not be verified. Reason: Encrypted content could not be decrypted or parsed.",
            "type": "invalid_request_error",
            "param": null,
            "code": code,
        })
    }

    /// The explanation, as the adapter's snapshot file
    /// (`data/service-error-invalid-encrypted-content.txt`) spells it.
    #[test]
    fn the_explanation_is_the_adapters_word_for_word() {
        assert_eq!(
            INVALID_ENCRYPTED_CONTENT_MESSAGE,
            "The current provider can't read this thread's earlier reasoning, which another provider or account encrypted. This happens after the provider changes in a thread. Switch back to the previous provider or start a new thread."
        );
    }

    #[test]
    fn explains_encrypted_content_from_another_provider() {
        let error = provider_error("invalid_encrypted_content");
        let raw = serde_json::to_string_pretty(&json!({"error": error})).unwrap();
        let cases = [
            ("the provider error", json!({"error": error})),
            (
                "the Codex service envelope",
                json!({"type": "error", "status": 400, "error": error}),
            ),
            (
                "a gateway error with the raw provider error",
                json!({
                    "error": {"message": "Provider returned error", "code": 400, "metadata": {"raw": raw}},
                    "user_id": "org_1",
                }),
            ),
            (
                "a gateway error with the provider error code",
                json!({
                    "error": {
                        "message": "Provider returned error",
                        "code": 400,
                        "metadata": {"provider_name": "Azure", "is_byok": false, "provider_error_code": "invalid_encrypted_content"},
                    },
                }),
            ),
        ];
        for (name, value) in cases {
            assert_eq!(
                readable_service_error_message(&value.to_string()).as_deref(),
                Some(INVALID_ENCRYPTED_CONTENT_MESSAGE),
                "{name}"
            );
        }
    }

    #[test]
    fn keeps_other_provider_errors_verbatim() {
        let cases = [
            json!({"error": provider_error("other_code")}),
            json!({"error": {"message": "Provider returned error", "metadata": {"raw": "{not json}"}}}),
            json!({"error": {"message": "Provider returned error", "metadata": {"raw": json!({"error": {"code": "other_code"}}).to_string()}}}),
        ];
        for value in cases {
            let text = value.to_string();
            assert_eq!(readable_service_error_message(&text), None, "{text}");
        }
    }

    /// Inputs run through codex-acp 2.3.0's own `readableServiceErrorMessage`
    /// under Node 24 (the adapter's cases, then codeg's edges), each with
    /// what it returned (`None` where it returned the text unchanged).
    /// `EXPLAINED` stands for [`INVALID_ENCRYPTED_CONTENT_MESSAGE`], which
    /// the adapter returned verbatim in each such row.
    const ADAPTER_EXPLAINS: &[(&str, Option<&str>)] = &[
        ("{\"error\":{\"message\":\"The encrypted content for item rs_1 could not be verified. Reason: Encrypted content could not be decrypted or parsed.\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":\"invalid_encrypted_content\"}}", Some(EXPLAINED)),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"message\":\"The encrypted content for item rs_1 could not be verified. Reason: Encrypted content could not be decrypted or parsed.\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":\"invalid_encrypted_content\"}}", Some(EXPLAINED)),
        ("{\"error\":{\"message\":\"Provider returned error\",\"code\":400,\"metadata\":{\"raw\":\"{\\n  \\\"error\\\": {\\n    \\\"message\\\": \\\"The encrypted content for item rs_1 could not be verified. Reason: Encrypted content could not be decrypted or parsed.\\\",\\n    \\\"type\\\": \\\"invalid_request_error\\\",\\n    \\\"param\\\": null,\\n    \\\"code\\\": \\\"invalid_encrypted_content\\\"\\n  }\\n}\"}},\"user_id\":\"org_1\"}", Some(EXPLAINED)),
        ("{\"error\":{\"message\":\"Provider returned error\",\"code\":400,\"metadata\":{\"provider_name\":\"Azure\",\"is_byok\":false,\"provider_error_code\":\"invalid_encrypted_content\"}}}", Some(EXPLAINED)),
        ("{\"error\":{\"message\":\"The encrypted content for item rs_1 could not be verified. Reason: Encrypted content could not be decrypted or parsed.\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":\"other_code\"}}", None),
        ("{\"error\":{\"message\":\"Provider returned error\",\"metadata\":{\"raw\":\"{not json}\"}}}", None),
        ("{\"error\":{\"message\":\"Provider returned error\",\"metadata\":{\"raw\":\"{\\\"error\\\":{\\\"code\\\":\\\"other_code\\\"}}\"}}}", None),
        ("{\"error\":{\"code\":\"invalid_encrypted_content\"}}", Some(EXPLAINED)),
        ("{\"error\":{\"code\":\"Invalid_Encrypted_Content\"}}", None),
        ("{\"error\":{\"code\":\" invalid_encrypted_content\"}}", None),
        ("{\"error\":{\"code\":[\"invalid_encrypted_content\"]}}", None),
        ("{\"error\":[{\"code\":\"invalid_encrypted_content\"}]}", None),
        ("[{\"error\":{\"code\":\"invalid_encrypted_content\"}}]", None),
        ("{\"error\":null}", None),
        ("{\"error\":\"invalid_encrypted_content\"}", None),
        ("{\"code\":\"invalid_encrypted_content\"}", None),
        ("{\"error\":{\"metadata\":[\"invalid_encrypted_content\"]}}", None),
        ("{\"error\":{\"metadata\":{\"provider_error_code\":[\"invalid_encrypted_content\"]}}}", None),
        ("{\"error\":{\"metadata\":{\"raw\":{\"error\":{\"code\":\"invalid_encrypted_content\"}}}}}", None),
        ("{\"error\":{\"metadata\":{\"raw\":\"{\\\"error\\\":{\\\"metadata\\\":{\\\"raw\\\":\\\"{\\\\\\\"error\\\\\\\":{\\\\\\\"code\\\\\\\":\\\\\\\"invalid_encrypted_content\\\\\\\"}}\\\"}}}\"}}}", Some(EXPLAINED)),
        ("{\"error\":{\"metadata\":{\"raw\":\"{\\\"error\\\":{\\\"metadata\\\":{\\\"provider_error_code\\\":\\\"invalid_encrypted_content\\\"}}}\"}}}", Some(EXPLAINED)),
        ("{\"error\":{\"metadata\":{\"raw\":\"[{\\\"error\\\":{\\\"code\\\":\\\"invalid_encrypted_content\\\"}}]\"}}}", None),
        ("{\"error\":{\"code\":\"other\",\"code\":\"invalid_encrypted_content\"}}", Some(EXPLAINED)),
        ("{\"error\":{\"code\":\"invalid_encrypted_content\",\"code\":\"other\"}}", None),
        ("  {\"error\":{\"code\":\"invalid_encrypted_content\"}}\n", Some(EXPLAINED)),
        ("unexpected status 400 Bad Request: {\"error\":{\"code\":\"invalid_encrypted_content\"}}", None),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\",\"code\":\"invalid_encrypted_content\"}}", Some(EXPLAINED)),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"m\",\"code\":\"c\"}}", Some("m")),
    ];

    const EXPLAINED: &str = INVALID_ENCRYPTED_CONTENT_MESSAGE;

    #[test]
    fn explains_exactly_what_the_adapter_explains() {
        for (text, want) in ADAPTER_EXPLAINS {
            assert_eq!(
                readable_service_error_message(text).as_deref(),
                *want,
                "{text:?}"
            );
        }
    }

    /// Inputs run through codex-acp 2.4.0's own `readableServiceErrorMessage`
    /// under Node 24.18 (#697), each with what it returned (`None` where it
    /// returned the text unchanged): only the whole bare text matches, and an
    /// envelope carrying it as its message reads down to the bare text.
    const ADAPTER_EXPLAINS_ROUTING: &[(&str, Option<&str>)] = &[
        ("workspace routing discovery failed", Some("Codex can't reach chatgpt.com to look up your ChatGPT workspace. Check your network connection and any proxy, VPN, or firewall that blocks chatgpt.com, then try again. (workspace routing discovery failed)")),
        ("workspace routing discovery timed out", Some("Codex can't reach chatgpt.com to look up your ChatGPT workspace. Check your network connection and any proxy, VPN, or firewall that blocks chatgpt.com, then try again. (workspace routing discovery timed out)")),
        (" workspace routing discovery failed", None),
        ("workspace routing discovery failed\n", None),
        ("Workspace routing discovery failed", None),
        ("workspace routing discovery unauthorized (401)", None),
        ("workspace routing discovery", None),
        ("\"workspace routing discovery failed\"", None),
        ("{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"workspace routing discovery failed\"}}", Some("workspace routing discovery failed")),
    ];

    #[test]
    fn explains_an_unreachable_workspace_lookup_as_the_adapter_does() {
        for (text, want) in ADAPTER_EXPLAINS_ROUTING {
            assert_eq!(
                readable_service_error_message(text).as_deref(),
                *want,
                "{text:?}"
            );
        }
    }

    /// "Blank" is JavaScript's `trim()`: U+0085 is not whitespace there and
    /// U+FEFF is, the other way round from Rust's.
    #[test]
    fn a_blank_message_is_blank_the_way_javascript_trims() {
        let text =
            |message: &str| with(envelope(), &["error", "message"], json!(message)).to_string();
        assert_eq!(
            readable_service_error_message(&text("\u{85}")).as_deref(),
            Some("\u{85}")
        );
        assert_eq!(readable_service_error_message(&text("\u{FEFF}")), None);
    }

    #[test]
    fn agent_error_code_recognizes_the_message_after_the_adapter_unwraps_it() {
        for message in [
            "This conversation has reached 100 model turns. Run /compact to continue with a summarized context, or /new to start a new session.",
            "当前会话模型已回复 100 轮，达到上限。Codex 请输入 /compact 压缩上下文后继续，或输入 /new 新开会话；其他客户端请新建对话。",
        ] {
            assert_eq!(agent_error_code(message).as_deref(), Some("session_turn_limit_exceeded"));
            let wrapped = json!({"message": message}).to_string();
            assert_eq!(agent_error_code(&wrapped).as_deref(), Some("session_turn_limit_exceeded"));
            assert_eq!(agent_error_code(&json!({"toolResult": message}).to_string()), None);
        }
        for unrelated in [
            "Run /compact to reduce context usage.",
            "This conversation has reached a rate limit. Run /compact or /new.",
            "The request exceeded the context window.",
        ] {
            assert_eq!(agent_error_code(unrelated), None);
        }
    }

    #[test]
    fn stream_disconnect_is_recognized_as_a_stable_code() {
        const MESSAGE: &str =
            "stream disconnected before completion: stream closed before response.completed";
        for text in [
            MESSAGE.to_string(),
            format!("  {MESSAGE}  "),
            format!("Codex: {MESSAGE}"),
            format!("Codex：{MESSAGE}"),
            format!("ACP protocol error: {MESSAGE}"),
            json!({"message": MESSAGE}).to_string(),
            json!({"error": {"message": MESSAGE}}).to_string(),
        ] {
            assert_eq!(
                agent_error_code(&text).as_deref(),
                Some(STREAM_DISCONNECTED_CODE),
                "{text:?}"
            );
        }
        for unrelated in [
            "the stream was disconnected before completion",
            "stream closed before response.completed",
            "the request exceeded the context window",
        ] {
            assert_eq!(agent_error_code(unrelated), None, "{unrelated:?}");
        }
    }

    #[test]
    fn rate_limit_is_recognized_as_a_stable_code() {
        const MESSAGE: &str =
            "rate limit exceeded: Upstream rate limit exceeded, please retry later";
        for text in [
            MESSAGE.to_string(),
            format!("  {MESSAGE}  "),
            "Rate limit exceeded. Try again later.".to_string(),
            format!("Codex: {MESSAGE}"),
            format!("Codex：{MESSAGE}"),
            format!("Internal error: {MESSAGE}"),
            format!("ACP protocol error: {MESSAGE}"),
            format!("429: {MESSAGE}"),
            json!({"message": MESSAGE}).to_string(),
            json!({"error": {"message": MESSAGE}}).to_string(),
        ] {
            assert_eq!(
                agent_error_code(&text).as_deref(),
                Some(RATE_LIMIT_EXCEEDED_CODE),
                "{text:?}"
            );
        }
        for unrelated in [
            // Turn-limit advice is a different recovery path.
            "This conversation has reached a rate limit. Run /compact or /new.",
            "the request exceeded the context window",
            "quota exceeded",
        ] {
            assert_eq!(agent_error_code(unrelated), None, "{unrelated:?}");
        }
    }

    #[test]
    fn agent_error_code_reads_rate_limit_codes_and_http_429() {
        for body in [
            json!({"error": {"code": "rate_limit_exceeded"}}),
            json!({"error": {"code": "rate_limit_error"}}),
            json!({"error": {"type": "rate_limit_error", "message": "slow down"}}),
            json!({"status": 429, "error": {"message": "slow down"}}),
            json!({"error": {"status": 429, "message": "slow down"}}),
            json!({"error": {"code": 429, "message": "slow down"}}),
            json!({"error": {"metadata": {"provider_error_code": "rate_limit_error"}}}),
            json!({"error": {"metadata": {"raw": "{\"error\":{\"code\":429}}"}}}),
            json!({"message": "Internal error: rate limit exceeded: upstream"}),
        ] {
            assert_eq!(
                agent_error_code(&body.to_string()).as_deref(),
                Some(RATE_LIMIT_EXCEEDED_CODE),
                "{body:?}"
            );
        }
        assert!(is_rate_limit_code("RATE_LIMIT_ERROR"));
        assert!(!is_rate_limit_code("session_turn_limit_exceeded"));
    }

    #[test]
    fn agent_error_code_reads_acp_wrapped_provider_errors() {
        let body = json!({"error": {
            "code": "session_turn_limit_exceeded",
            "message": "This conversation has reached 100 model turns. Run /compact to continue.",
            "type": "invalid_request_error",
        }})
        .to_string();
        let cases = [
            json!({"message": body}).to_string(),
            json!({"data": body}).to_string(),
            json!({"error": {"message": body}}).to_string(),
            json!(body).to_string(),
            format!("Internal error: {body}: {{\"requestId\":\"test\"}}"),
        ];
        for text in cases {
            assert_eq!(
                agent_error_code(&text).as_deref(),
                Some("session_turn_limit_exceeded"),
                "{text:?}"
            );
        }
    }

    #[test]
    fn agent_error_code_reads_the_code_wherever_the_gateway_puts_it() {
        let cases: &[(&str, Option<&str>)] = &[
            (
                r#"{"error":{"code":"session_turn_limit_exceeded","message":"100 turns","type":"invalid_request_error"}}"#,
                Some("session_turn_limit_exceeded"),
            ),
            (
                r#"{"type":"error","status":400,"error":{"type":"invalid_request_error","code":"session_turn_limit_exceeded","message":"100 turns"}}"#,
                Some("session_turn_limit_exceeded"),
            ),
            (
                r#"{"error":{"metadata":{"provider_error_code":"session_turn_limit_exceeded"}}}"#,
                Some("session_turn_limit_exceeded"),
            ),
            (
                r#"{"error":{"metadata":{"raw":"{\"error\":{\"code\":\"session_turn_limit_exceeded\"}}"}}}"#,
                Some("session_turn_limit_exceeded"),
            ),
            (r#"{"error":{"code":null}}"#, None),
            (r#"{"error":{"code":""}}"#, None),
            ("not JSON at all", None),
            (r#"{"message":"no error object"}"#, None),
        ];
        for (text, want) in cases {
            assert_eq!(agent_error_code(text).as_deref(), *want, "{text:?}");
        }
    }

    #[test]
    fn approval_review_limit_is_not_a_main_session_limit() {
        let rejection =
            include_str!("../../../../tests/fixtures/codex/approval-review-turn-limit.txt").trim();
        let cases = [
            rejection.to_string(),
            format!("ACP protocol error: {rejection}"),
            format!("Internal error: {rejection}"),
            json!(rejection).to_string(),
            json!({"message": rejection}).to_string(),
            json!({"error": {"message": rejection}}).to_string(),
            json!({"error": {"code": "session_turn_limit_exceeded", "message": rejection}}).to_string(),
            json!({"error": {"code": "session_turn_limit_exceeded", "metadata": {"raw": rejection}}})
                .to_string(),
            format!(
                "Internal error: {}: {{\"requestId\":\"test\"}}",
                json!({"data": rejection})
            ),
        ];
        for text in cases {
            assert_eq!(
                agent_error_code(&text).as_deref(),
                Some("approval_review_turn_limit_exceeded"),
                "approval refusal must not enter ordinary auto-continuation: {text}"
            );
        }
    }

    /// codex appends its retry metadata as pretty JSON to a provider error.
    /// That value carries no `error.code`, so it must not hide the turn-limit
    /// advice that sits in the text before it — otherwise the main-session
    /// recovery worker never sees the code and the turn is left to fail.
    #[test]
    fn appended_retry_metadata_does_not_hide_turn_limit_advice() {
        const RELAY: &str = "unexpected status 502 Bad Gateway: All route credentials failed for codex: omniai: 当前会话模型已回复 100 轮，达到上限。Codex 请输入 /compact 压缩上下文后继续，或输入 /new 新开会话；其他客户端请新建对话。This conversation has reached 100 model turns. Run /compact to continue with a summarized context, or /new to start a new session., url: http://127.0.0.1:29527/v1/responses";
        let with_metadata = format!(
            "{RELAY}: {{\n  \"codexErrorInfo\": {{\n    \"httpStatusCode\": 502\n  }},\n  \"turnId\": \"turn-1\"\n}}"
        );
        assert_eq!(
            agent_error_code(RELAY).as_deref(),
            Some("session_turn_limit_exceeded")
        );
        assert_eq!(
            agent_error_code(&with_metadata).as_deref(),
            Some("session_turn_limit_exceeded")
        );
        // A code inside the appended JSON still wins over the text advice.
        let with_code = format!("{RELAY}: {{\"error\":{{\"code\":\"custom_code\"}}}}");
        assert_eq!(agent_error_code(&with_code).as_deref(), Some("custom_code"));
    }

    /// Some relays report the model-turn limit with a plain "start a new
    /// session" instruction (no `/compact` advice) and put the generic provider
    /// error type `invalid_request_error` in `error.code`. Both the code and
    /// the advice must not hide the limit from the recovery worker.
    #[test]
    fn generic_invalid_request_error_does_not_hide_new_session_turn_limit_advice() {
        const ADVICE: &str = "当前会话已达 100 轮上限，请新开会话继续（前面已完成对话不受影响）";
        let body = json!({
            "error": {
                "code": "invalid_request_error",
                "message": ADVICE,
                "type": "invalid_request_error",
            }
        })
        .to_string();
        for text in [
            ADVICE.to_string(),
            body.clone(),
            format!("semantic_response_transient 失败消息：{body}"),
            format!("ACP protocol error: {body}: {{\"requestId\":\"test\"}}"),
            json!({"message": body}).to_string(),
        ] {
            assert_eq!(
                agent_error_code(&text).as_deref(),
                Some("session_turn_limit_exceeded"),
                "{text:?}"
            );
        }
        // A specific code still wins over the new-session advice.
        let with_code = json!({"error": {"code": "custom_code", "message": ADVICE}}).to_string();
        assert_eq!(agent_error_code(&with_code).as_deref(), Some("custom_code"));
        // Unrelated invalid_request_error without limit advice stays generic.
        let unrelated = json!({"error": {"code": "invalid_request_error", "message": "bad param"}})
            .to_string();
        assert_eq!(agent_error_code(&unrelated).as_deref(), Some("invalid_request_error"));
    }

    #[test]
    fn context_limit_with_explicit_new_session_advice_reaches_turn_limit_recovery() {
        const ADVICE: &str = "当前会话上下文已接近 250K 上限，请直接新开一个会话继续（此前已完成的轮次会自动保留计入通过率）";
        let relay = format!(
            "unexpected status 502 Bad Gateway: All route credentials failed for codex: pirten: {ADVICE}, url: http://127.0.0.1:29527/v1/responses"
        );
        for text in [
            ADVICE.to_string(),
            relay.clone(),
            format!(r#"{relay}: {{"codexErrorInfo":"other","turnId":"t"}}"#),
            json!({"error": {"code": "invalid_request_error", "message": relay}}).to_string(),
            "当前会话上下文已接近 128K 上限，请新开会话继续".to_string(),
        ] {
            assert_eq!(
                agent_error_code(&text).as_deref(),
                Some("session_turn_limit_exceeded"),
                "{text}"
            );
        }
        for unrelated in [
            "当前会话上下文已接近 250K 上限，请压缩上下文后继续".to_string(),
            "当前会话上下文已接近 0K 上限，请直接新开一个会话继续".to_string(),
            "unexpected status 502 Bad Gateway: tls handshake eof".to_string(),
            json!({"toolResult": ADVICE}).to_string(),
        ] {
            assert_eq!(agent_error_code(&unrelated), None, "{unrelated}");
        }
        let specific = json!({"error": {"code": "custom_code", "message": ADVICE}});
        assert_eq!(
            agent_error_code(&specific.to_string()).as_deref(),
            Some("custom_code")
        );
    }

    #[test]
    fn approval_review_limit_has_an_actionable_explanation() {
        let rejection =
            include_str!("../../../../tests/fixtures/codex/approval-review-turn-limit.txt").trim();
        for text in [
            rejection.to_string(),
            json!({"error": {"message": rejection}}).to_string(),
        ] {
            let message = readable_service_error_message(&text)
                .expect("a review-service limit must not read as missing repository permissions");
            assert!(message.contains("approval service"), "{message}");
            assert!(message.contains("not executed"), "{message}");
        }
    }

    #[test]
    fn quoted_review_failures_and_real_permission_denials_are_not_main_turn_limits() {
        let rejection =
            include_str!("../../../../tests/fixtures/codex/approval-review-turn-limit.txt").trim();
        for text in [
            json!({"toolResult": rejection}).to_string(),
            "exec_command failed: CreateProcess { message: \"Access is denied. (os error 5)\" }"
                .to_string(),
            "This action was rejected due to unacceptable risk. The user declined execution."
                .to_string(),
            "Automatic approval review failed: temporary network failure.".to_string(),
        ] {
            assert_eq!(agent_error_code(&text), None, "{text}");
        }
    }
}
