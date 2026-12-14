use dioxus::prelude::*;

pub async fn sleep_ms(ms: u64) {
    let script = format!("await new Promise((r) => setTimeout(r, {ms})); return true;");
    let _ = document::eval(&script).join::<bool>().await;
}

pub fn alignment_label(alignment: &str) -> &'static str {
    match alignment {
        "hero" => "Hero",
        "villain" => "Villain",
        "anti_hero" | "antihero" | "anti-hero" => "Anti-hero",
        _ => "Unknown",
    }
}

pub fn alignment_class(alignment: &str) -> &'static str {
    match alignment {
        "hero" => "chip-hero",
        "villain" => "chip-villain",
        "anti_hero" | "antihero" | "anti-hero" => "chip-anti-hero",
        _ => "chip-neutral",
    }
}

pub fn status_label(status: &str) -> &'static str {
    match status {
        "active" => "Active",
        "retired" => "Retired",
        "deceased" => "Deceased",
        _ => "Unknown",
    }
}

pub fn status_class(status: &str) -> &'static str {
    match status {
        "active" => "chip-active",
        "retired" => "chip-retired",
        "deceased" => "chip-deceased",
        _ => "chip-neutral",
    }
}

pub fn stat_value(description: Option<&str>) -> Option<u8> {
    let text = description?.trim();
    let rest = text.strip_prefix("Stat value:")?.trim();
    let value: u32 = rest.parse().ok()?;
    Some(value.min(100) as u8)
}

pub fn is_stat_power(name: &str) -> bool {
    matches!(
        name,
        "Strength" | "Speed" | "Durability" | "Intelligence" | "Combat" | "Power"
    )
}

fn base64url_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buffer: u32 = 0;
    let mut bits = 0u8;
    for byte in input.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

#[derive(Debug, Clone, PartialEq)]
pub struct TokenClaims {
    pub sub: String,
    pub email: String,
    pub role: String,
}

pub fn decode_token_claims(token: &str) -> Option<TokenClaims> {
    let payload = token.split('.').nth(1)?;
    let bytes = base64url_decode(payload)?;
    let json: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    Some(TokenClaims {
        sub: json.get("sub")?.as_str()?.to_string(),
        email: json.get("email")?.as_str()?.to_string(),
        role: json
            .get("role")
            .and_then(|r| r.as_str())
            .unwrap_or("user")
            .to_string(),
    })
}

pub fn matches_query(text: &str, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || text.to_lowercase().contains(&q)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stat_values() {
        assert_eq!(stat_value(Some("Stat value: 85")), Some(85));
        assert_eq!(stat_value(Some("Stat value: 250")), Some(100));
        assert_eq!(stat_value(Some("Can fly")), None);
        assert_eq!(stat_value(None), None);
    }

    #[test]
    fn labels_alignment_and_status() {
        assert_eq!(alignment_label("anti_hero"), "Anti-hero");
        assert_eq!(alignment_class("villain"), "chip-villain");
        assert_eq!(status_label("deceased"), "Deceased");
        assert_eq!(status_class("other"), "chip-neutral");
    }

    #[test]
    fn decodes_token_claims() {
        let token = "eyJhbGciOiJNTC1EU0EtNDQifQ.eyJzdWIiOiJhYmMiLCJlbWFpbCI6ImFAYi50ZXN0Iiwicm9sZSI6InVzZXIifQ.sig";
        let claims = decode_token_claims(token).unwrap();
        assert_eq!(claims.sub, "abc");
        assert_eq!(claims.email, "a@b.test");
        assert_eq!(claims.role, "user");
        assert!(decode_token_claims("not-a-token").is_none());
    }

    #[test]
    fn matches_queries_case_insensitively() {
        assert!(matches_query("Spider-Man", "spider"));
        assert!(matches_query("Anything", "  "));
        assert!(!matches_query("Thor", "loki"));
    }
}

pub fn use_root_signal<T: 'static>(init: impl FnOnce() -> T) -> Signal<T> {
    use_hook(|| Signal::new_in_scope(init(), ScopeId::ROOT))
}
