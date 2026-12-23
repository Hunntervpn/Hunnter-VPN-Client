use crate::models::{GeoIpSettings, IpLocationInfo};
use serde_json::Value;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tokio::sync::Semaphore;

const ENDPOINT_CACHE_TTL_SECS: i64 = 6 * 3600;

#[derive(Debug, Clone)]
pub struct EndpointGeoInfo {
    pub resolved_ip: Option<String>,
    pub country_code: Option<String>,
    pub country_name: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
    pub isp: Option<String>,
    pub asn: Option<String>,
    pub provider: String,
}

fn endpoint_geo_cache() -> &'static Mutex<HashMap<String, (i64, EndpointGeoInfo)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (i64, EndpointGeoInfo)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn is_non_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_unspecified()
                || v4.is_multicast()
                || (v4.octets()[0] == 100 && (v4.octets()[1] & 0xC0) == 64) // CGNAT 100.64.0.0/10
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || ((v6.segments()[0] & 0xfe00) == 0xfc00) // ULA fc00::/7
                || ((v6.segments()[0] & 0xffc0) == 0xfe80) // Link-local fe80::/10
        }
    }
}

/// Resolves a hostname using DNS-over-HTTPS (Cloudflare / Google) to avoid local ISP DNS poisoning.
async fn resolve_via_doh(host: &str) -> Option<IpAddr> {
    let client = build_client(None, 4).ok()?;
    let endpoints = [
        format!("https://cloudflare-dns.com/dns-query?name={host}&type=A"),
        format!("https://dns.google/resolve?name={host}&type=A"),
    ];
    for url in endpoints {
        if let Ok(resp) = client
            .get(&url)
            .header("accept", "application/dns-json")
            .send()
            .await
        {
            if let Ok(v) = resp.json::<Value>().await {
                if let Some(answers) = v["Answer"].as_array() {
                    for ans in answers {
                        if let Some(data) = ans["data"].as_str() {
                            if let Ok(ip) = data.trim().parse::<IpAddr>() {
                                if !is_non_public_ip(ip) {
                                    return Some(ip);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Resolves a server endpoint hostname or literal IP (IPv4 or IPv6) via DoH first, falling back to system DNS.
pub async fn resolve_endpoint_ip(address: &str, port: u16) -> Option<IpAddr> {
    let cleaned = address.trim().trim_start_matches('[').trim_end_matches(']');
    if cleaned.is_empty() {
        return None;
    }
    if let Ok(ip) = cleaned.parse::<IpAddr>() {
        return Some(ip);
    }

    // Prefer DoH so local ISP DNS poisoning (e.g. 10.10.34.34) never corrupts country detection
    if let Some(ip) = resolve_via_doh(cleaned).await {
        return Some(ip);
    }

    let lookup = tokio::time::timeout(
        Duration::from_secs(5),
        tokio::net::lookup_host((cleaned, if port == 0 { 443 } else { port })),
    )
    .await;

    if let Ok(Ok(addrs)) = lookup {
        let mut first_v6: Option<IpAddr> = None;
        for sa in addrs {
            if is_non_public_ip(sa.ip()) {
                continue;
            }
            match sa.ip() {
                ip @ IpAddr::V4(_) => return Some(ip),
                ip @ IpAddr::V6(_) => {
                    if first_v6.is_none() {
                        first_v6 = Some(ip);
                    }
                }
            }
        }
        return first_v6;
    }
    None
}

/// Fast, real VPN exit geolocation through an already-established ephemeral proxy client.
/// Accurately detects the true foreign exit country even for Iran-to-foreign relays or CDN tunnels.
pub async fn detect_proxy_exit_geo(client: &reqwest::Client) -> Option<EndpointGeoInfo> {
    // 1. Lightweight HTTP ip-api.com (no TLS handshake overhead, very fast through VPN tunnel)
    if let Ok(Ok(resp)) = tokio::time::timeout(
        Duration::from_millis(2800),
        client
            .get("http://ip-api.com/json/?fields=status,country,countryCode,regionName,city,isp,as,query")
            .send(),
    )
    .await
    {
        if let Ok(v) = resp.json::<Value>().await {
            if v["status"].as_str() == Some("success") {
                let cc = v["countryCode"]
                    .as_str()
                    .map(|s| s.trim().to_uppercase())
                    .filter(|s| s.len() == 2);
                if cc.is_some() {
                    let cn = v["country"]
                        .as_str()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .or_else(|| cc.as_deref().map(country_name_from_code));
                    let asn = v["as"]
                        .as_str()
                        .and_then(|s| s.split_whitespace().next())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string());
                    return Some(EndpointGeoInfo {
                        resolved_ip: v["query"].as_str().map(|s| s.trim().to_string()),
                        country_code: cc,
                        country_name: cn,
                        region: v["regionName"]
                            .as_str()
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty()),
                        city: v["city"]
                            .as_str()
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty()),
                        isp: v["isp"]
                            .as_str()
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty()),
                        asn,
                        provider: "exit_ip-api".to_string(),
                    });
                }
            }
        }
    }

    // 2. Fallback: ipwho.is through proxy
    if let Ok(Ok(resp)) = tokio::time::timeout(
        Duration::from_millis(3200),
        client.get("https://ipwho.is/").send(),
    )
    .await
    {
        if let Ok(v) = resp.json::<Value>().await {
            if v["success"].as_bool() != Some(false) {
                let cc = v["country_code"]
                    .as_str()
                    .map(|s| s.trim().to_uppercase())
                    .filter(|s| s.len() == 2);
                if cc.is_some() {
                    let cn = v["country"]
                        .as_str()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .or_else(|| cc.as_deref().map(country_name_from_code));
                    return Some(EndpointGeoInfo {
                        resolved_ip: v["ip"].as_str().map(|s| s.trim().to_string()),
                        country_code: cc,
                        country_name: cn,
                        region: v["region"].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
                        city: v["city"].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
                        isp: v["connection"]["isp"]
                            .as_str()
                            .or_else(|| v["connection"]["org"].as_str())
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty()),
                        asn: v["connection"]["asn"].as_u64().map(|n| format!("AS{n}")),
                        provider: "exit_ipwho".to_string(),
                    });
                }
            }
        }
    }

    None
}

async fn query_endpoint_ipwho(client: &reqwest::Client, ip: &str) -> Result<EndpointGeoInfo, String> {
    let v: Value = client
        .get(format!("https://ipwho.is/{ip}"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    if v["success"].as_bool() == Some(false) {
        return Err(v["message"].as_str().unwrap_or("ipwho.is failed").to_string());
    }
    let cc = v["country_code"]
        .as_str()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| s.len() == 2);
    let cn = v["country"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| cc.as_deref().map(country_name_from_code));
    let asn = v["connection"]["asn"]
        .as_u64()
        .map(|n| format!("AS{n}"))
        .or_else(|| {
            v["connection"]["asn"]
                .as_str()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        });
    Ok(EndpointGeoInfo {
        resolved_ip: Some(ip.to_string()),
        country_code: cc,
        country_name: cn,
        region: v["region"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        city: v["city"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        isp: v["connection"]["isp"]
            .as_str()
            .or_else(|| v["connection"]["org"].as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        asn,
        provider: "ipwho.is".to_string(),
    })
}

async fn query_endpoint_ipapi(client: &reqwest::Client, ip: &str) -> Result<EndpointGeoInfo, String> {
    let v: Value = client
        .get(format!(
            "http://ip-api.com/json/{ip}?fields=status,message,country,countryCode,regionName,city,isp,as,query"
        ))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    if v["status"].as_str() != Some("success") {
        return Err(v["message"].as_str().unwrap_or("ip-api failed").to_string());
    }
    let cc = v["countryCode"]
        .as_str()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| s.len() == 2);
    let cn = v["country"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| cc.as_deref().map(country_name_from_code));
    let asn = v["as"]
        .as_str()
        .and_then(|s| s.split_whitespace().next())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    Ok(EndpointGeoInfo {
        resolved_ip: Some(ip.to_string()),
        country_code: cc,
        country_name: cn,
        region: v["regionName"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        city: v["city"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        isp: v["isp"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        asn,
        provider: "ip-api.com".to_string(),
    })
}

async fn query_endpoint_freeipapi(client: &reqwest::Client, ip: &str) -> Result<EndpointGeoInfo, String> {
    let v: Value = client
        .get(format!("https://freeipapi.com/api/json/{ip}"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let cc = v["countryCode"]
        .as_str()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| s.len() == 2 && s != "-");
    let cn = v["countryName"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "-")
        .or_else(|| cc.as_deref().map(country_name_from_code));
    if cc.is_none() && cn.is_none() {
        return Err("freeipapi returned empty country".to_string());
    }
    Ok(EndpointGeoInfo {
        resolved_ip: Some(ip.to_string()),
        country_code: cc,
        country_name: cn,
        region: v["regionName"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s != "-"),
        city: v["cityName"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s != "-"),
        isp: v["asnOrganization"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s != "-"),
        asn: v["asn"]
            .as_str()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty() && *s != "-")
            .map(|s| if s.starts_with("AS") { s.to_string() } else { format!("AS{s}") }),
        provider: "freeipapi.com".to_string(),
    })
}

async fn query_endpoint_ipinfo(client: &reqwest::Client, ip: &str) -> Result<EndpointGeoInfo, String> {
    let v: Value = client
        .get(format!("https://ipinfo.io/{ip}/json"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let cc = v["country"]
        .as_str()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| s.len() == 2);
    if cc.is_none() {
        return Err("ipinfo returned empty country".to_string());
    }
    let cn = cc.as_deref().map(country_name_from_code);
    let org = v["org"].as_str().unwrap_or("");
    let (asn, isp) = if let Some((a, rest)) = org.split_once(' ') {
        if a.starts_with("AS") {
            (Some(a.to_string()), Some(rest.trim().to_string()).filter(|s| !s.is_empty()))
        } else {
            (None, Some(org.trim().to_string()).filter(|s| !s.is_empty()))
        }
    } else {
        (None, Some(org.trim().to_string()).filter(|s| !s.is_empty()))
    };
    Ok(EndpointGeoInfo {
        resolved_ip: Some(ip.to_string()),
        country_code: cc,
        country_name: cn,
        region: v["region"].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
        city: v["city"].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
        isp,
        asn,
        provider: "ipinfo.io".to_string(),
    })
}

/// Resolves a server endpoint's actual IP (IPv4/IPv6 via DNS) and performs cached endpoint IP geolocation.
/// Never fabricates countries; returns `country_code: None` if lookup fails or IP is private/local.
pub async fn resolve_endpoint_geoip(
    address: &str,
    port: u16,
    force_refresh: bool,
) -> EndpointGeoInfo {
    let resolved = resolve_endpoint_ip(address, port).await;
    let Some(ip) = resolved else {
        return EndpointGeoInfo {
            resolved_ip: None,
            country_code: None,
            country_name: None,
            region: None,
            city: None,
            isp: None,
            asn: None,
            provider: "dns_unresolved".to_string(),
        };
    };

    let ip_str = ip.to_string();
    if is_non_public_ip(ip) {
        return EndpointGeoInfo {
            resolved_ip: Some(ip_str),
            country_code: None,
            country_name: None,
            region: None,
            city: None,
            isp: Some("Local / Private Network".to_string()),
            asn: None,
            provider: "local".to_string(),
        };
    }

    let now = chrono::Utc::now().timestamp();
    if !force_refresh {
        if let Ok(cache) = endpoint_geo_cache().lock() {
            if let Some((ts, cached)) = cache.get(&ip_str) {
                if now - *ts < ENDPOINT_CACHE_TTL_SECS {
                    return cached.clone();
                }
            }
        }
    }

    let Ok(client) = build_client(None, 7) else {
        return EndpointGeoInfo {
            resolved_ip: Some(ip_str),
            country_code: None,
            country_name: None,
            region: None,
            city: None,
            isp: None,
            asn: None,
            provider: "client_error".to_string(),
        };
    };

    let result = if let Ok(r) = query_endpoint_ipwho(&client, &ip_str).await {
        r
    } else if let Ok(r) = query_endpoint_ipapi(&client, &ip_str).await {
        r
    } else if let Ok(r) = query_endpoint_freeipapi(&client, &ip_str).await {
        r
    } else if let Ok(r) = query_endpoint_ipinfo(&client, &ip_str).await {
        r
    } else {
        EndpointGeoInfo {
            resolved_ip: Some(ip_str.clone()),
            country_code: None,
            country_name: None,
            region: None,
            city: None,
            isp: None,
            asn: None,
            provider: "lookup_failed".to_string(),
        }
    };

    if result.country_code.is_some() {
        if let Ok(mut cache) = endpoint_geo_cache().lock() {
            cache.insert(ip_str, (now, result.clone()));
        }
    }
    result
}

/// Deduplicated, bounded-concurrency endpoint GeoIP batch resolver.
pub async fn resolve_endpoints_batch(
    targets: Vec<(String, u16)>,
    force_refresh: bool,
) -> HashMap<String, EndpointGeoInfo> {
    let mut unique: HashMap<String, u16> = HashMap::new();
    for (addr, port) in targets {
        let key = addr.trim().to_lowercase();
        if !key.is_empty() {
            unique.entry(key).or_insert(port);
        }
    }

    let sem = Arc::new(Semaphore::new(4));
    let mut handles = Vec::with_capacity(unique.len());
    for (addr, port) in unique {
        let sem_c = sem.clone();
        handles.push(tokio::spawn(async move {
            let _permit = sem_c.acquire().await;
            let info = resolve_endpoint_geoip(&addr, port, force_refresh).await;
            (addr, info)
        }));
    }

    let mut out = HashMap::new();
    for h in handles {
        if let Ok((addr, info)) = h.await {
            out.insert(addr, info);
        }
    }
    out
}

fn build_client(proxy_url: Option<&str>, timeout_secs: u64) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("Hunnter_VPN/2.0");

    if let Some(p) = proxy_url {
        let proxy = reqwest::Proxy::all(p).map_err(|e| format!("Invalid proxy URL: {e}"))?;
        builder = builder.proxy(proxy);
    } else {
        // Critical: direct Source IP detection MUST bypass Windows system proxy!
        builder = builder.no_proxy();
    }

    builder
        .build()
        .map_err(|e| format!("Failed building HTTP client: {e}"))
}

async fn fetch_plain_ip(client: &reqwest::Client, urls: &[&str]) -> Option<String> {
    for &url in urls {
        if let Ok(resp) = client.get(url).send().await {
            if resp.status().is_success() {
                if let Ok(text) = resp.text().await {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() && trimmed.len() <= 64 && !trimmed.contains('<') {
                        return Some(trimmed.to_string());
                    }
                }
            }
        }
    }
    None
}

async fn fetch_ipv6_optional(client: &reqwest::Client) -> Option<String> {
    let candidates = ["https://api6.ipify.org", "https://v6.ident.me"];
    for &url in &candidates {
        if let Ok(Ok(resp)) =
            tokio::time::timeout(Duration::from_secs(3), client.get(url).send()).await
        {
            if resp.status().is_success() {
                if let Ok(text) = resp.text().await {
                    let t = text.trim();
                    if t.contains(':') && t.len() <= 64 {
                        return Some(t.to_string());
                    }
                }
            }
        }
    }
    None
}

fn non_empty(v: Option<&str>) -> String {
    v.map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| "Unknown".to_string())
}

async fn query_ipwho(client: &reqwest::Client) -> Result<IpLocationInfo, String> {
    let v: Value = client
        .get("https://ipwho.is/")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    if v["success"].as_bool() == Some(false) {
        return Err(v["message"].as_str().unwrap_or("ipwho.is failed").to_string());
    }
    let ip = v["ip"].as_str().map(|s| s.to_string());
    let is_v6 = ip.as_deref().map(|s| s.contains(':')).unwrap_or(false);
    let asn = v["connection"]["asn"]
        .as_u64()
        .map(|n| format!("AS{n}"))
        .or_else(|| v["connection"]["asn"].as_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "Unknown".to_string());

    Ok(IpLocationInfo {
        ipv4: if is_v6 { None } else { ip.clone() },
        ipv6: if is_v6 { ip } else { None },
        country: non_empty(v["country"].as_str()),
        country_code: v["country_code"].as_str().unwrap_or("").to_uppercase(),
        region: non_empty(v["region"].as_str()),
        city: non_empty(v["city"].as_str()),
        isp: non_empty(
            v["connection"]["isp"]
                .as_str()
                .or_else(|| v["connection"]["org"].as_str()),
        ),
        asn,
        lat: v["latitude"].as_f64(),
        lon: v["longitude"].as_f64(),
        provider: "ipwho.is".to_string(),
        detected_at: chrono::Utc::now().timestamp(),
        is_approximate: true,
    })
}

async fn query_ipinfo(client: &reqwest::Client) -> Result<IpLocationInfo, String> {
    let v: Value = client
        .get("https://ipinfo.io/json")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let ip = v["ip"].as_str().map(|s| s.to_string());
    let is_v6 = ip.as_deref().map(|s| s.contains(':')).unwrap_or(false);
    let org = v["org"].as_str().unwrap_or("");
    let (asn, isp) = if let Some((a, rest)) = org.split_once(' ') {
        if a.starts_with("AS") {
            (a.to_string(), rest.trim().to_string())
        } else {
            ("Unknown".to_string(), org.to_string())
        }
    } else {
        ("Unknown".to_string(), non_empty(Some(org)))
    };

    let (lat, lon) = v["loc"]
        .as_str()
        .and_then(|s| s.split_once(','))
        .map(|(a, b)| (a.parse::<f64>().ok(), b.parse::<f64>().ok()))
        .unwrap_or((None, None));

    let cc = v["country"].as_str().unwrap_or("").to_uppercase();
    let country = country_name_from_code(&cc);

    Ok(IpLocationInfo {
        ipv4: if is_v6 { None } else { ip.clone() },
        ipv6: if is_v6 { ip } else { None },
        country,
        country_code: cc,
        region: non_empty(v["region"].as_str()),
        city: non_empty(v["city"].as_str()),
        isp: if isp.is_empty() { "Unknown".to_string() } else { isp },
        asn,
        lat,
        lon,
        provider: "ipinfo.io".to_string(),
        detected_at: chrono::Utc::now().timestamp(),
        is_approximate: true,
    })
}

async fn query_ipapi(client: &reqwest::Client) -> Result<IpLocationInfo, String> {
    let v: Value = client
        .get("http://ip-api.com/json/?fields=status,message,country,countryCode,regionName,city,lat,lon,isp,as,query")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    if v["status"].as_str() != Some("success") {
        return Err(v["message"].as_str().unwrap_or("ip-api failed").to_string());
    }
    let ip = v["query"].as_str().map(|s| s.to_string());
    let is_v6 = ip.as_deref().map(|s| s.contains(':')).unwrap_or(false);
    let asn = v["as"]
        .as_str()
        .and_then(|s| s.split_whitespace().next())
        .map(|s| s.to_string())
        .unwrap_or_else(|| "Unknown".to_string());

    Ok(IpLocationInfo {
        ipv4: if is_v6 { None } else { ip.clone() },
        ipv6: if is_v6 { ip } else { None },
        country: non_empty(v["country"].as_str()),
        country_code: v["countryCode"].as_str().unwrap_or("").to_uppercase(),
        region: non_empty(v["regionName"].as_str()),
        city: non_empty(v["city"].as_str()),
        isp: non_empty(v["isp"].as_str()),
        asn,
        lat: v["lat"].as_f64(),
        lon: v["lon"].as_f64(),
        provider: "ip-api.com".to_string(),
        detected_at: chrono::Utc::now().timestamp(),
        is_approximate: true,
    })
}

async fn query_freeipapi(client: &reqwest::Client) -> Result<IpLocationInfo, String> {
    let v: Value = client
        .get("https://freeipapi.com/api/json")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let ip = v["ipAddress"].as_str().map(|s| s.to_string());
    let is_v6 = ip.as_deref().map(|s| s.contains(':')).unwrap_or(false);
    Ok(IpLocationInfo {
        ipv4: if is_v6 { None } else { ip.clone() },
        ipv6: if is_v6 { ip } else { None },
        country: non_empty(v["countryName"].as_str()),
        country_code: v["countryCode"].as_str().unwrap_or("").to_uppercase(),
        region: non_empty(v["regionName"].as_str()),
        city: non_empty(v["cityName"].as_str()),
        isp: non_empty(v["asnOrganization"].as_str()),
        asn: v["asn"]
            .as_str()
            .map(|s| if s.starts_with("AS") { s.to_string() } else { format!("AS{s}") })
            .unwrap_or_else(|| "Unknown".to_string()),
        lat: v["latitude"].as_f64(),
        lon: v["longitude"].as_f64(),
        provider: "freeipapi.com".to_string(),
        detected_at: chrono::Utc::now().timestamp(),
        is_approximate: true,
    })
}

async fn query_custom(client: &reqwest::Client, endpoint: &str) -> Result<IpLocationInfo, String> {
    let v: Value = client
        .get(endpoint)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let ip = v["ip"]
        .as_str()
        .or_else(|| v["query"].as_str())
        .or_else(|| v["ipAddress"].as_str())
        .map(|s| s.to_string());
    let is_v6 = ip.as_deref().map(|s| s.contains(':')).unwrap_or(false);
    Ok(IpLocationInfo {
        ipv4: if is_v6 { None } else { ip.clone() },
        ipv6: if is_v6 { ip } else { None },
        country: non_empty(v["country"].as_str().or_else(|| v["countryName"].as_str())),
        country_code: v["country_code"]
            .as_str()
            .or_else(|| v["countryCode"].as_str())
            .unwrap_or("")
            .to_uppercase(),
        region: non_empty(v["region"].as_str().or_else(|| v["regionName"].as_str())),
        city: non_empty(v["city"].as_str().or_else(|| v["cityName"].as_str())),
        isp: non_empty(v["isp"].as_str().or_else(|| v["org"].as_str())),
        asn: non_empty(v["asn"].as_str().or_else(|| v["as"].as_str())),
        lat: v["latitude"].as_f64().or_else(|| v["lat"].as_f64()),
        lon: v["longitude"].as_f64().or_else(|| v["lon"].as_f64()),
        provider: "custom".to_string(),
        detected_at: chrono::Utc::now().timestamp(),
        is_approximate: true,
    })
}

/// Detects real public IPv4/IPv6 and dynamic global geolocation.
/// - `proxy_url = None`: Direct connection (bypasses system proxy) -> Source IP detection.
/// - `proxy_url = Some("socks5h://127.0.0.1:PORT")`: Explicitly through active VPN tunnel -> Verified Exit IP.
pub async fn detect_ip_location(
    settings: &GeoIpSettings,
    proxy_url: Option<&str>,
) -> Result<IpLocationInfo, String> {
    let client = build_client(proxy_url, 10)?;

    let mut order: Vec<&str> = match settings.preferred_provider.as_str() {
        "ipwho" => vec!["ipwho", "ipapi", "ipinfo", "freeipapi"],
        "ipinfo" => vec!["ipinfo", "ipwho", "ipapi", "freeipapi"],
        "ipapi" => vec!["ipapi", "ipwho", "ipinfo", "freeipapi"],
        "freeipapi" => vec!["freeipapi", "ipwho", "ipapi", "ipinfo"],
        _ => vec!["ipwho", "ipapi", "ipinfo", "freeipapi"],
    };

    let custom = settings
        .custom_endpoint
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| s.starts_with("http://") || s.starts_with("https://"));
    if custom.is_some() {
        order.insert(0, "custom");
    }

    let mut info: Option<IpLocationInfo> = None;
    let mut last_err = String::new();

    for provider in order {
        let res = match provider {
            "custom" => query_custom(&client, custom.unwrap()).await,
            "ipwho" => query_ipwho(&client).await,
            "ipapi" => query_ipapi(&client).await,
            "ipinfo" => query_ipinfo(&client).await,
            "freeipapi" => query_freeipapi(&client).await,
            _ => continue,
        };
        match res {
            Ok(data) if data.ipv4.is_some() || data.ipv6.is_some() => {
                info = Some(data);
                break;
            }
            Ok(_) => last_err = format!("{provider} returned no IP"),
            Err(e) => last_err = format!("{provider}: {e}"),
        }
    }

    let mut result = match info {
        Some(d) => d,
        None => {
            // Fallback: at least retrieve plain IPv4 so we never fabricate data
            if let Some(ip4) = fetch_plain_ip(&client, &["https://api4.ipify.org", "https://v4.ident.me"]).await {
                let mut u = IpLocationInfo::unknown("ipify");
                u.ipv4 = Some(ip4);
                u
            } else {
                return Err(format!("All IP geolocation providers failed ({last_err})"));
            }
        }
    };

    // Dual-stack enrichment: if IPv4 missing try api4; if IPv6 missing try api6 (short timeout)
    if result.ipv4.is_none() {
        result.ipv4 = fetch_plain_ip(&client, &["https://api4.ipify.org"]).await;
    }
    if result.ipv6.is_none() {
        result.ipv6 = fetch_ipv6_optional(&client).await;
    }

    Ok(result)
}

fn country_name_from_code(cc: &str) -> String {
    match cc {
        "AF" => "Afghanistan", "AL" => "Albania", "DZ" => "Algeria", "AD" => "Andorra",
        "AO" => "Angola", "AR" => "Argentina", "AM" => "Armenia", "AU" => "Australia",
        "AT" => "Austria", "AZ" => "Azerbaijan", "BH" => "Bahrain", "BD" => "Bangladesh",
        "BY" => "Belarus", "BE" => "Belgium", "BZ" => "Belize", "BO" => "Bolivia",
        "BA" => "Bosnia and Herzegovina", "BR" => "Brazil", "BG" => "Bulgaria", "KH" => "Cambodia",
        "CM" => "Cameroon", "CA" => "Canada", "CL" => "Chile", "CN" => "China",
        "CO" => "Colombia", "CR" => "Costa Rica", "HR" => "Croatia", "CU" => "Cuba",
        "CY" => "Cyprus", "CZ" => "Czech Republic", "DK" => "Denmark", "DO" => "Dominican Republic",
        "EC" => "Ecuador", "EG" => "Egypt", "SV" => "El Salvador", "EE" => "Estonia",
        "ET" => "Ethiopia", "FI" => "Finland", "FR" => "France", "GE" => "Georgia",
        "DE" => "Germany", "GH" => "Ghana", "GR" => "Greece", "GT" => "Guatemala",
        "HK" => "Hong Kong", "HU" => "Hungary", "IS" => "Iceland", "IN" => "India",
        "ID" => "Indonesia", "IR" => "Iran", "IQ" => "Iraq", "IE" => "Ireland",
        "IL" => "Israel", "IT" => "Italy", "JM" => "Jamaica", "JP" => "Japan",
        "JO" => "Jordan", "KZ" => "Kazakhstan", "KE" => "Kenya", "KR" => "South Korea",
        "KW" => "Kuwait", "KG" => "Kyrgyzstan", "LA" => "Laos", "LV" => "Latvia",
        "LB" => "Lebanon", "LY" => "Libya", "LI" => "Liechtenstein", "LT" => "Lithuania",
        "LU" => "Luxembourg", "MO" => "Macau", "MK" => "North Macedonia", "MY" => "Malaysia",
        "MV" => "Maldives", "MT" => "Malta", "MX" => "Mexico", "MD" => "Moldova",
        "MC" => "Monaco", "MN" => "Mongolia", "ME" => "Montenegro", "MA" => "Morocco",
        "MM" => "Myanmar", "NP" => "Nepal", "NL" => "Netherlands", "NZ" => "New Zealand",
        "NG" => "Nigeria", "NO" => "Norway", "OM" => "Oman", "PK" => "Pakistan",
        "PA" => "Panama", "PY" => "Paraguay", "PE" => "Peru", "PH" => "Philippines",
        "PL" => "Poland", "PT" => "Portugal", "PR" => "Puerto Rico", "QA" => "Qatar",
        "RO" => "Romania", "RU" => "Russia", "SA" => "Saudi Arabia", "RS" => "Serbia",
        "SC" => "Seychelles", "SG" => "Singapore", "SK" => "Slovakia", "SI" => "Slovenia",
        "ZA" => "South Africa", "ES" => "Spain", "LK" => "Sri Lanka", "SE" => "Sweden",
        "CH" => "Switzerland", "SY" => "Syria", "TW" => "Taiwan", "TJ" => "Tajikistan",
        "TZ" => "Tanzania", "TH" => "Thailand", "TN" => "Tunisia", "TR" => "Turkey",
        "TM" => "Turkmenistan", "UA" => "Ukraine", "AE" => "United Arab Emirates",
        "GB" | "UK" => "United Kingdom", "US" => "United States", "UY" => "Uruguay",
        "UZ" => "Uzbekistan", "VE" => "Venezuela", "VN" => "Vietnam", "YE" => "Yemen",
        "" => "Unknown",
        other => return other.to_string(),
    }
    .to_string()
}
