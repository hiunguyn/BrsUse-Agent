//! Credential and secret scrubbing for page snapshots, console logs, and eval outputs.

use std::sync::LazyLock;

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use regex_lite::{Captures, Regex};
use serde_json::Value;

pub const REDACTED: &str = "[REDACTED]";

static SECRET_PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    vec![
        // PEM private key blocks (must run first; spans lines).
        Regex::new(r"-----BEGIN (?:[A-Z]+ )?PRIVATE KEY-----[\s\S]*?-----END (?:[A-Z]+ )?PRIVATE KEY-----").unwrap(),
        // Vendor session/token identifiers.
        Regex::new(r"(?i)\b(?:sess|session|client|tok|token|auth|cred|secret|apikey)_[A-Za-z0-9]{16,}\b").unwrap(),
        // AWS access key IDs.
        Regex::new(r"\b(?:AKIA|ASIA|AGPA|AIDA|AROA|AIPA|ANPA|ANVA)[A-Z0-9]{16}\b").unwrap(),
        // GitHub tokens.
        Regex::new(r"\bgithub_pat_[A-Za-z0-9_]{20,}\b").unwrap(),
        Regex::new(r"\bgh[pousr]_[A-Za-z0-9]{20,}\b").unwrap(),
        // OpenAI / Anthropic style keys.
        Regex::new(r"\bsk-(?:ant-)?[A-Za-z0-9_-]{20,}\b").unwrap(),
        // Stripe live/test keys.
        Regex::new(r"\b(?:sk|pk|rk)_(?:live|test)_[A-Za-z0-9]{10,}\b").unwrap(),
        // Slack tokens.
        Regex::new(r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b").unwrap(),
        // Google API keys.
        Regex::new(r"\bAIza[A-Za-z0-9_-]{35}\b").unwrap(),
    ]
});

static JWT_CANDIDATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\beyJ[A-Za-z0-9_-]{15,}(?:\.[A-Za-z0-9_-]+){0,2}").unwrap());

static AUTH_SCHEME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(Bearer|Basic|Token|Digest)\s+[A-Za-z0-9._~+/=-]{16,}").unwrap());

static SECRETISH_KEY_PAIR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)("(?:[^"]*(?:password|passwd|secret|token|api[_-]?key|apikey|credential|private[_-]?key|auth)[^"]*)"\s*:\s*)"(?:[^"\\]|\\.)*""#,
    )
    .unwrap()
});

static SENSITIVE_KEY_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:authorization|proxy-authorization|authentication|cookie|set-cookie)$|(?:password|passwd|secret|api[_-]?key|apikey|credential|private[_-]?key|access[_-]?token|refresh[_-]?token)",
    )
    .unwrap()
});

fn decode_base64_prefix(value: &str) -> String {
    let usable: String = value.chars().take(40).collect();
    let aligned_len = usable.len() - (usable.len() % 4);
    if aligned_len == 0 {
        return String::new();
    }
    let slice = &usable[..aligned_len];
    URL_SAFE_NO_PAD
        .decode(slice)
        .or_else(|_| STANDARD.decode(slice.replace('-', "+").replace('_', "/")))
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

/// Decides whether a `eyJ...` base64url run is actually a JWT rather than ordinary encoded JSON.
pub fn is_jwt(candidate: &str) -> bool {
    if candidate.split('.').count() >= 3 {
        return true;
    }
    let header = candidate.split('.').next().unwrap_or("");
    let decoded = decode_base64_prefix(header);
    decoded.contains(r#""alg""#) || decoded.contains(r#""typ""#) || decoded.contains(r#""kid""#)
}

/// Replaces credential-shaped substrings in plain text while preserving non-secret content.
pub fn redact_secrets_in_str(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }
    let mut out = input.to_string();
    for pattern in SECRET_PATTERNS.iter() {
        out = pattern.replace_all(&out, REDACTED).into_owned();
    }
    out = JWT_CANDIDATE
        .replace_all(&out, |caps: &Captures<'_>| {
            let m = &caps[0];
            if is_jwt(m) { REDACTED.to_string() } else { m.to_string() }
        })
        .into_owned();
    out = AUTH_SCHEME.replace_all(&out, "${1} [REDACTED]").into_owned();
    out = SECRETISH_KEY_PAIR.replace_all(&out, r#"${1}"[REDACTED]""#).into_owned();
    out
}

/// Recursively scrubs sensitive object keys and secret-shaped strings in JSON values.
pub fn redact_json_value(value: &mut Value) {
    match value {
        Value::String(s) => {
            *s = redact_secrets_in_str(s);
        }
        Value::Array(items) => {
            for item in items {
                redact_json_value(item);
            }
        }
        Value::Object(map) => {
            for (key, item) in map.iter_mut() {
                if SENSITIVE_KEY_NAME.is_match(key) {
                    *item = Value::String(REDACTED.to_string());
                } else {
                    redact_json_value(item);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn redacts_all_secret_patterns_and_preserves_non_jwt_eyj() {
        let pem = "-----BEGIN RSA PRIVATE KEY-----\nabc123\n-----END RSA PRIVATE KEY-----";
        assert_eq!(redact_secrets_in_str(pem), REDACTED);

        let vendor = "url=/cb?s=sess_0123456789abcdef";
        assert_eq!(redact_secrets_in_str(vendor), "url=/cb?s=[REDACTED]");

        assert_eq!(redact_secrets_in_str("key=AKIAIOSFODNN7EXAMPLE"), "key=[REDACTED]");
        assert_eq!(redact_secrets_in_str("gh=ghp_0123456789abcdefghij"), "gh=[REDACTED]");
        assert_eq!(redact_secrets_in_str("pat=github_pat_0123456789abcdefghij"), "pat=[REDACTED]");
        assert_eq!(redact_secrets_in_str("oai=sk-ant-0123456789abcdefghij"), "oai=[REDACTED]");
        assert_eq!(redact_secrets_in_str("stripe=sk_live_0123456789ab"), "stripe=[REDACTED]");
        assert_eq!(redact_secrets_in_str("slack=xoxb-1234567890-abc"), "slack=[REDACTED]");
        assert_eq!(redact_secrets_in_str("gcp=AIzaSyDaGmWKa4JsXZ-HjGw7ISLn_3namBGt6xy"), "gcp=[REDACTED]");

        // Full 3-part JWT and truncated JWT with alg header.
        let jwt = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        assert_eq!(redact_secrets_in_str(&format!("tok={jwt}")), "tok=[REDACTED]");
        assert_eq!(redact_secrets_in_str("Bearer eyJhbGciOiJIUzI1NiJ9"), "Bearer [REDACTED]");

        // Non-JWT base64url JSON (e.g. Clerk image transform params {"w":400,"h":400,"fit":"crop"}).
        let non_jwt = "https://img.clerk.com/eyJ3Ijo0MDAsImgiOjQwMCwiZml0IjoiY3JvcCJ9";
        assert_eq!(redact_secrets_in_str(non_jwt), non_jwt);

        assert_eq!(redact_secrets_in_str("Authorization: Bearer abcdefghijklmnopqrstuvwxyz"), "Authorization: Bearer [REDACTED]");
        assert_eq!(
            redact_secrets_in_str(r#"{"apiKey": "my-secret-value", "name": "alice"}"#),
            r#"{"apiKey": "[REDACTED]", "name": "alice"}"#
        );
    }

    #[test]
    fn redacts_json_values_recursively() {
        let mut val = json!({
            "access_token": "tok_1234567890123456",
            "password": "hunter2",
            "nested": {
                "authorization": "Bearer secret",
                "note": "ghp_0123456789abcdefghij"
            },
            "public": "ok"
        });
        redact_json_value(&mut val);
        assert_eq!(val["access_token"], REDACTED);
        assert_eq!(val["password"], REDACTED);
        assert_eq!(val["nested"]["authorization"], REDACTED);
        assert_eq!(val["nested"]["note"], REDACTED);
        assert_eq!(val["public"], "ok");
    }
}
