use crate::models::{ServerConfig, Subscription};
use crate::protocols::parser::parse_import_text;
use std::time::Duration;

pub struct SubscriptionFetchOutcome {
    pub servers: Vec<ServerConfig>,
    pub warnings: Vec<String>,
    pub upload_bytes: Option<u64>,
    pub download_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub expire_timestamp: Option<i64>,
}

/// Parses standard `Subscription-Userinfo: upload=123; download=456; total=789; expire=1700000000`
/// header strictly from server metadata — returns None for any missing field (never fabricated).
pub fn parse_userinfo_header(
    header: &str,
) -> (Option<u64>, Option<u64>, Option<u64>, Option<i64>) {
    let mut upload = None;
    let mut download = None;
    let mut total = None;
    let mut expire = None;
    for part in header.split(';') {
        if let Some((k, v)) = part.trim().split_once('=') {
            let key = k.trim().to_lowercase();
            let val = v.trim();
            match key.as_str() {
                "upload" => upload = val.parse::<u64>().ok(),
                "download" => download = val.parse::<u64>().ok(),
                "total" => total = val.parse::<u64>().ok(),
                "expire" => expire = val.parse::<i64>().ok().filter(|&x| x > 0),
                _ => {}
            }
        }
    }
    (upload, download, total, expire)
}

pub async fn fetch_subscription(
    sub: &Subscription,
    proxy_url: Option<&str>,
) -> Result<SubscriptionFetchOutcome, String> {
    let url = sub.url.trim();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("Subscription URL must start with http:// or https://".to_string());
    }

    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("Hunnter_VPN/2.0 (sing-box; clash)");
    if let Some(p) = proxy_url {
        if let Ok(prx) = reqwest::Proxy::all(p) {
            builder = builder.proxy(prx);
        }
    }
    let client = builder
        .build()
        .map_err(|e| format!("Failed creating HTTP client: {e}"))?;

    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Failed fetching subscription: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Subscription server returned HTTP {}",
            resp.status().as_u16()
        ));
    }

    let (upload_bytes, download_bytes, total_bytes, expire_timestamp) = resp
        .headers()
        .get("subscription-userinfo")
        .and_then(|v| v.to_str().ok())
        .map(parse_userinfo_header)
        .unwrap_or((None, None, None, None));

    let body = resp
        .text()
        .await
        .map_err(|e| format!("Failed reading subscription response body: {e}"))?;

    let mut parsed = parse_import_text(&body, &sub.name);
    for srv in &mut parsed.servers {
        srv.subscription_id = Some(sub.id.clone());
        srv.group = sub.name.clone();
    }

    if parsed.servers.is_empty() {
        let reason = parsed
            .warnings
            .first()
            .cloned()
            .unwrap_or_else(|| "Subscription returned 0 valid servers".to_string());
        return Err(reason);
    }

    Ok(SubscriptionFetchOutcome {
        servers: parsed.servers,
        warnings: parsed.warnings,
        upload_bytes,
        download_bytes,
        total_bytes,
        expire_timestamp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_userinfo_header() {
        let (u, d, t, e) = parse_userinfo_header(
            "upload=1048576; download=2097152; total=10737418240; expire=1893456000",
        );
        assert_eq!(u, Some(1048576));
        assert_eq!(d, Some(2097152));
        assert_eq!(t, Some(10737418240));
        assert_eq!(e, Some(1893456000));

        let (u2, d2, t2, e2) = parse_userinfo_header("upload=500; expire=0");
        assert_eq!(u2, Some(500));
        assert_eq!(d2, None);
        assert_eq!(t2, None);
        assert_eq!(e2, None);
    }
}
