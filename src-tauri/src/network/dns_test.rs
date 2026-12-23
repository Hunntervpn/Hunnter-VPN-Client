use crate::models::{DnsProtocol, DnsServerEntry, DnsTestResult};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};

/// Builds a genuine RFC 1035 DNS A-record query wire packet for `domain`.
fn build_dns_query(domain: &str, id: u16) -> Vec<u8> {
    let mut pkt = Vec::with_capacity(64);
    pkt.extend_from_slice(&id.to_be_bytes());
    pkt.extend_from_slice(&0x0100u16.to_be_bytes()); // Standard query, Recursion Desired
    pkt.extend_from_slice(&1u16.to_be_bytes());      // QDCOUNT = 1
    pkt.extend_from_slice(&0u16.to_be_bytes());      // ANCOUNT
    pkt.extend_from_slice(&0u16.to_be_bytes());      // NSCOUNT
    pkt.extend_from_slice(&0u16.to_be_bytes());      // ARCOUNT
    for label in domain.trim_end_matches('.').split('.') {
        let bytes = label.as_bytes();
        pkt.push(bytes.len() as u8);
        pkt.extend_from_slice(bytes);
    }
    pkt.push(0); // root terminator
    pkt.extend_from_slice(&1u16.to_be_bytes()); // QTYPE = A
    pkt.extend_from_slice(&1u16.to_be_bytes()); // QCLASS = IN
    pkt
}

/// Parses A / AAAA answer IPs from an RFC 1035 DNS wire response.
fn parse_dns_response(buf: &[u8]) -> Result<Vec<String>, String> {
    if buf.len() < 12 {
        return Err("DNS response too short".to_string());
    }
    let rcode = buf[3] & 0x0F;
    if rcode != 0 {
        return Err(format!("DNS server returned RCODE {rcode}"));
    }
    let qdcount = u16::from_be_bytes([buf[4], buf[5]]) as usize;
    let ancount = u16::from_be_bytes([buf[6], buf[7]]) as usize;

    let mut pos = 12usize;
    for _ in 0..qdcount {
        pos = skip_name(buf, pos)?;
        if pos + 4 > buf.len() {
            return Err("Truncated DNS question".to_string());
        }
        pos += 4;
    }

    let mut ips = Vec::new();
    for _ in 0..ancount {
        pos = skip_name(buf, pos)?;
        if pos + 10 > buf.len() {
            break;
        }
        let rtype = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
        let rdlen = u16::from_be_bytes([buf[pos + 8], buf[pos + 9]]) as usize;
        pos += 10;
        if pos + rdlen > buf.len() {
            break;
        }
        if rtype == 1 && rdlen == 4 {
            let ip = Ipv4Addr::new(buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]);
            ips.push(ip.to_string());
        } else if rtype == 28 && rdlen == 16 {
            let mut arr = [0u8; 16];
            arr.copy_from_slice(&buf[pos..pos + 16]);
            ips.push(Ipv6Addr::from(arr).to_string());
        }
        pos += rdlen;
    }
    Ok(ips)
}

fn skip_name(buf: &[u8], mut pos: usize) -> Result<usize, String> {
    let mut jumps = 0;
    loop {
        if pos >= buf.len() || jumps > 32 {
            return Err("Malformed DNS name".to_string());
        }
        let len = buf[pos];
        if len == 0 {
            return Ok(pos + 1);
        }
        if (len & 0xC0) == 0xC0 {
            if pos + 2 > buf.len() {
                return Err("Truncated DNS pointer".to_string());
            }
            return Ok(pos + 2);
        }
        pos += 1 + (len as usize);
        jumps += 1;
    }
}

pub async fn test_dns_server(entry: &DnsServerEntry, test_domain: &str) -> DnsTestResult {
    let domain = if test_domain.trim().is_empty() {
        "cloudflare.com"
    } else {
        test_domain.trim()
    };
    let query_id: u16 = rand::random();
    let pkt = build_dns_query(domain, query_id);
    let start = Instant::now();

    let result: Result<Vec<String>, String> = match entry.protocol {
        DnsProtocol::Udp => test_udp(&entry.server, entry.port.unwrap_or(53), &pkt).await,
        DnsProtocol::Tcp => test_tcp(&entry.server, entry.port.unwrap_or(53), &pkt).await,
        DnsProtocol::Doh => {
            let path = entry.path.as_deref().unwrap_or("/dns-query");
            let url = if entry.server.starts_with("https://") {
                entry.server.clone()
            } else {
                let port_part = match entry.port {
                    Some(443) | None => String::new(),
                    Some(p) => format!(":{p}"),
                };
                format!("https://{}{port_part}{path}", entry.server)
            };
            test_doh(&url, &pkt).await
        }
        DnsProtocol::Dot => test_dot(&entry.server, entry.port.unwrap_or(853), &pkt).await,
        DnsProtocol::Local => {
            match tokio::time::timeout(
                Duration::from_secs(4),
                tokio::net::lookup_host((domain, 443)),
            )
            .await
            {
                Ok(Ok(addrs)) => Ok(addrs.map(|a| a.ip().to_string()).take(4).collect()),
                Ok(Err(e)) => Err(e.to_string()),
                Err(_) => Err("Local DNS timeout".to_string()),
            }
        }
    };

    let elapsed = start.elapsed().as_millis() as u32;
    match result {
        Ok(ips) => DnsTestResult {
            server: entry.server.clone(),
            protocol: entry.protocol.clone(),
            latency_ms: Some(elapsed.max(1)),
            resolved_ips: ips,
            success: true,
            error: None,
        },
        Err(e) => DnsTestResult {
            server: entry.server.clone(),
            protocol: entry.protocol.clone(),
            latency_ms: None,
            resolved_ips: Vec::new(),
            success: false,
            error: Some(e),
        },
    }
}

async fn test_udp(host: &str, port: u16, pkt: &[u8]) -> Result<Vec<String>, String> {
    let bind_addr = if host.contains(':') { "[::]:0" } else { "0.0.0.0:0" };
    let sock = UdpSocket::bind(bind_addr)
        .await
        .map_err(|e| format!("UDP bind failed: {e}"))?;
    let target = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    tokio::time::timeout(Duration::from_secs(4), async {
        sock.send_to(pkt, &target)
            .await
            .map_err(|e| format!("UDP send failed: {e}"))?;
        let mut buf = [0u8; 1024];
        let (n, _) = sock
            .recv_from(&mut buf)
            .await
            .map_err(|e| format!("UDP recv failed: {e}"))?;
        parse_dns_response(&buf[..n])
    })
    .await
    .map_err(|_| "UDP DNS timeout".to_string())?
}

async fn test_tcp(host: &str, port: u16, pkt: &[u8]) -> Result<Vec<String>, String> {
    tokio::time::timeout(Duration::from_secs(5), async {
        let mut stream = TcpStream::connect((host, port))
            .await
            .map_err(|e| format!("TCP connect failed: {e}"))?;
        let len_prefix = (pkt.len() as u16).to_be_bytes();
        stream.write_all(&len_prefix).await.map_err(|e| e.to_string())?;
        stream.write_all(pkt).await.map_err(|e| e.to_string())?;
        let mut rlen = [0u8; 2];
        stream.read_exact(&mut rlen).await.map_err(|e| e.to_string())?;
        let n = u16::from_be_bytes(rlen) as usize;
        let mut buf = vec![0u8; n];
        stream.read_exact(&mut buf).await.map_err(|e| e.to_string())?;
        parse_dns_response(&buf)
    })
    .await
    .map_err(|_| "TCP DNS timeout".to_string())?
}

async fn test_doh(url: &str, pkt: &[u8]) -> Result<Vec<String>, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .post(url)
        .header("Content-Type", "application/dns-message")
        .header("Accept", "application/dns-message")
        .body(pkt.to_vec())
        .send()
        .await
        .map_err(|e| format!("DoH request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("DoH HTTP {}", resp.status().as_u16()));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    parse_dns_response(&bytes)
}

async fn test_dot(host: &str, port: u16, pkt: &[u8]) -> Result<Vec<String>, String> {
    tokio::time::timeout(Duration::from_secs(5), async {
        let tcp = TcpStream::connect((host, port))
            .await
            .map_err(|e| format!("DoT connect failed: {e}"))?;
        let connector = native_tls::TlsConnector::new()
            .map_err(|e| format!("TLS init error: {e}"))?;
        let tls = tokio_native_tls::TlsConnector::from(connector);
        let mut stream = tls
            .connect(host, tcp)
            .await
            .map_err(|e| format!("DoT TLS handshake failed: {e}"))?;
        let len_prefix = (pkt.len() as u16).to_be_bytes();
        stream.write_all(&len_prefix).await.map_err(|e| e.to_string())?;
        stream.write_all(pkt).await.map_err(|e| e.to_string())?;
        let mut rlen = [0u8; 2];
        stream.read_exact(&mut rlen).await.map_err(|e| e.to_string())?;
        let n = u16::from_be_bytes(rlen) as usize;
        let mut buf = vec![0u8; n];
        stream.read_exact(&mut buf).await.map_err(|e| e.to_string())?;
        parse_dns_response(&buf)
    })
    .await
    .map_err(|_| "DoT DNS timeout".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_dns_packet() {
        let pkt = build_dns_query("example.com", 0x1234);
        assert_eq!(&pkt[0..2], &[0x12, 0x34]);
        assert!(pkt.len() > 20);
    }
}
