use crate::models::UpdateCheckResult;
use serde_json::Value;
use std::time::Duration;

fn parse_semver_tuple(v: &str) -> (u32, u32, u32) {
    let clean = v.trim().trim_start_matches('v').trim_start_matches('V');
    let parts: Vec<u32> = clean
        .split('.')
        .take(3)
        .map(|p| {
            p.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u32>()
                .unwrap_or(0)
        })
        .collect();
    (
        parts.first().copied().unwrap_or(0),
        parts.get(1).copied().unwrap_or(0),
        parts.get(2).copied().unwrap_or(0),
    )
}

pub async fn check_for_updates(release_url: &str, proxy_url: Option<&str>) -> UpdateCheckResult {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(format!("Hunnter_VPN/{current}"));
    if let Some(p) = proxy_url {
        if let Ok(prx) = reqwest::Proxy::all(p) {
            builder = builder.proxy(prx);
        }
    }
    let client = match builder.build() {
        Ok(c) => c,
        Err(e) => {
            return UpdateCheckResult {
                current_version: current,
                latest_version: None,
                update_available: false,
                release_url: None,
                notes: None,
                error: Some(format!("HTTP client error: {e}")),
            };
        }
    };

    match client.get(release_url).send().await {
        Ok(resp) => {
            if !resp.status().is_success() {
                return UpdateCheckResult {
                    current_version: current,
                    latest_version: None,
                    update_available: false,
                    release_url: None,
                    notes: None,
                    error: Some(format!("Update server returned HTTP {}", resp.status().as_u16())),
                };
            }
            match resp.json::<Value>().await {
                Ok(json) => {
                    let latest = json["tag_name"]
                        .as_str()
                        .or_else(|| json["version"].as_str())
                        .map(|s| s.trim_start_matches('v').to_string());
                    let html_url = json["html_url"].as_str().map(|s| s.to_string());
                    let notes = json["body"].as_str().map(|s| s.to_string());
                    let is_newer = latest
                        .as_deref()
                        .map(|l| parse_semver_tuple(l) > parse_semver_tuple(&current))
                        .unwrap_or(false);
                    UpdateCheckResult {
                        current_version: current,
                        latest_version: latest,
                        update_available: is_newer,
                        release_url: html_url,
                        notes,
                        error: None,
                    }
                }
                Err(e) => UpdateCheckResult {
                    current_version: current,
                    latest_version: None,
                    update_available: false,
                    release_url: None,
                    notes: None,
                    error: Some(format!("Invalid update response JSON: {e}")),
                },
            }
        }
        Err(e) => UpdateCheckResult {
            current_version: current,
            latest_version: None,
            update_available: false,
            release_url: None,
            notes: None,
            error: Some(format!("Could not reach update endpoint: {e}")),
        },
    }
}
