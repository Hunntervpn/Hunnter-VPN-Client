use crate::models::{LogCategory, LogEntry, LogLevel};
use regex::Regex;
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

static REDACT_PATTERNS: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();

fn patterns() -> &'static Vec<(Regex, &'static str)> {
    REDACT_PATTERNS.get_or_init(|| {
        vec![
            // UUIDs (vless/vmess/tuic)
            (
                Regex::new(r"(?i)\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b")
                    .unwrap(),
                "[REDACTED-UUID]",
            ),
            // Password / secret / token / key JSON or query params
            (
                Regex::new(r#"(?i)("?(?:password|secret|token|private_key|pre_shared_key|passphrase|authorization|pbk|key)"?\s*[:=]\s*"?)([^\s",;&}]+)"#)
                    .unwrap(),
                "${1}[REDACTED]",
            ),
            // Proxy URI userinfo credentials (scheme://user:pass@host)
            (
                Regex::new(r"(?i)((?:vless|vmess|trojan|ss|socks5?|https?|hysteria2|hy2|tuic|wireguard|wg|ssh)://)([^@\s/]+)@")
                    .unwrap(),
                "${1}[REDACTED]@",
            ),
            // Bearer auth headers
            (
                Regex::new(r"(?i)(Bearer\s+)([A-Za-z0-9._\-]+)").unwrap(),
                "${1}[REDACTED]",
            ),
        ]
    })
}

pub fn redact_sensitive(input: &str, source_ip_to_hide: Option<&str>) -> String {
    let mut out = input.to_string();
    for (re, rep) in patterns() {
        out = re.replace_all(&out, *rep).to_string();
    }
    if let Some(ip) = source_ip_to_hide.filter(|s| !s.trim().is_empty()) {
        out = out.replace(ip, "[REDACTED-SOURCE-IP]");
    }
    out
}

pub struct LogStore {
    inner: Mutex<LogState>,
}

struct LogState {
    entries: VecDeque<LogEntry>,
    next_id: u64,
    max_entries: usize,
    redact_enabled: bool,
    source_ip_hint: Option<String>,
}

impl LogStore {
    pub fn new(max_entries: usize) -> Self {
        Self {
            inner: Mutex::new(LogState {
                entries: VecDeque::with_capacity(max_entries.min(2000)),
                next_id: 1,
                max_entries: max_entries.max(200),
                redact_enabled: true,
                source_ip_hint: None,
            }),
        }
    }

    pub fn set_privacy(&self, redact_enabled: bool, source_ip_hint: Option<String>, max_entries: usize) {
        if let Ok(mut st) = self.inner.lock() {
            st.redact_enabled = redact_enabled;
            st.source_ip_hint = source_ip_hint;
            st.max_entries = max_entries.max(200);
            while st.entries.len() > st.max_entries {
                st.entries.pop_front();
            }
        }
    }

    pub fn push(&self, level: LogLevel, category: LogCategory, message: impl AsRef<str>) -> LogEntry {
        let mut st = self.inner.lock().unwrap();
        let cleaned = if st.redact_enabled {
            redact_sensitive(message.as_ref(), st.source_ip_hint.as_deref())
        } else {
            // Always redact credentials even if IP redaction is off
            redact_sensitive(message.as_ref(), None)
        };
        let entry = LogEntry {
            id: st.next_id,
            timestamp: chrono::Utc::now().timestamp(),
            level,
            category,
            message: cleaned,
        };
        st.next_id += 1;
        st.entries.push_back(entry.clone());
        while st.entries.len() > st.max_entries {
            st.entries.pop_front();
        }
        entry
    }

    pub fn list(&self, category: Option<LogCategory>, query: Option<&str>) -> Vec<LogEntry> {
        let st = self.inner.lock().unwrap();
        let q = query.map(|s| s.to_lowercase());
        st.entries
            .iter()
            .filter(|e| category.as_ref().map(|c| &e.category == c).unwrap_or(true))
            .filter(|e| {
                q.as_deref()
                    .filter(|s| !s.is_empty())
                    .map(|needle| e.message.to_lowercase().contains(needle))
                    .unwrap_or(true)
            })
            .cloned()
            .collect()
    }

    pub fn clear(&self) {
        if let Ok(mut st) = self.inner.lock() {
            st.entries.clear();
        }
    }

    pub fn export_text(&self) -> String {
        let st = self.inner.lock().unwrap();
        let mut out = String::new();
        for e in &st.entries {
            let dt = chrono::DateTime::from_timestamp(e.timestamp, 0)
                .map(|d| d.format("%Y-%m-%d %H:%M:%S UTC").to_string())
                .unwrap_or_else(|| e.timestamp.to_string());
            out.push_str(&format!(
                "[{}] [{:?}] [{:?}] {}\n",
                dt, e.level, e.category, e.message
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_redaction() {
        let raw = "Connecting vless://11111111-2222-3333-4444-555555555555@1.2.3.4:443 password=SuperSecret123 from 185.62.71.123";
        let red = redact_sensitive(raw, Some("185.62.71.123"));
        assert!(!red.contains("11111111-2222-3333-4444-555555555555"));
        assert!(!red.contains("SuperSecret123"));
        assert!(!red.contains("185.62.71.123"));
        assert!(red.contains("[REDACTED]"));
        assert!(red.contains("[REDACTED-SOURCE-IP]"));
    }
}
