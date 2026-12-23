use std::path::{Path, PathBuf};
use std::time::Duration;

/// Official SagerNet sing-box binary `.srs` rule-set URLs for country GeoIP & GeoSite rules.
pub fn ruleset_remote_url(kind: &str, code: &str) -> String {
    let clean = code.trim().to_lowercase();
    match kind {
        "geoip" => format!(
            "https://raw.githubusercontent.com/SagerNet/sing-geoip/rule-set/geoip-{clean}.srs"
        ),
        _ => format!(
            "https://raw.githubusercontent.com/SagerNet/sing-geosite/rule-set/geosite-{clean}.srs"
        ),
    }
}

pub fn ruleset_local_path(rulesets_dir: &Path, kind: &str, code: &str) -> PathBuf {
    let clean = code.trim().to_lowercase();
    rulesets_dir.join(format!("{kind}-{clean}.srs"))
}

pub async fn download_ruleset(
    rulesets_dir: &Path,
    kind: &str,
    code: &str,
    proxy_url: Option<&str>,
) -> Result<PathBuf, String> {
    let url = ruleset_remote_url(kind, code);
    let target = ruleset_local_path(rulesets_dir, kind, code);
    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("Hunnter_VPN/2.0");
    if let Some(p) = proxy_url {
        if let Ok(prx) = reqwest::Proxy::all(p) {
            builder = builder.proxy(prx);
        }
    }
    let client = builder.build().map_err(|e| e.to_string())?;
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed downloading rule-set {kind}-{code}: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "Rule-set {kind}-{code} download returned HTTP {}",
            resp.status().as_u16()
        ));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    crate::storage::atomic_write(&target, &bytes)?;
    Ok(target)
}
