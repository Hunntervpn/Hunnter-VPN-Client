# Hunnter_VPN User Guide

**Hunnter_VPN — Beyond Limits. Stay Connected.**

---

## 1. Dashboard & Source → VPN Exit World Map
- **Automatic Source IP Detection:** On launch (before connecting), Hunnter_VPN detects your real public IPv4 (and IPv6 when available), country, region/province, city, ISP, and ASN directly — bypassing any local proxy — and plots it on the digital world map. Works globally, including dynamically identifying Iranian cities and provinces without hardcoded lists.
- **Automatic Destination Exit IP Verification:** When connected, Hunnter_VPN routes an external verification check **through the active VPN tunnel** to confirm the real public exit IP, country, region, city, exit ISP, and ASN seen by external internet services.
- **Privacy & Accuracy Notice:** IP geolocation is approximate (ISP-level routing data, not GPS). Source IP is kept in memory and automatically redacted from logs when privacy redaction is enabled. VPN passwords and subscription links are never sent to geolocation providers.
- **Real-Time Traffic & History:** Live Download/Upload speeds, Total Downloaded/Uploaded bytes, active connections, real latency, and duration come directly from the active VPN core (`sing-box` Clash API or `Xray-core` Stats API). Switch the Network Traffic chart between **Live**, **1 Hour**, **6 Hours**, **24 Hours**, and **7 Days**, or reset history anytime.

---

## 2. Managing Servers & Supported Protocols
Hunnter_VPN genuinely supports **11 protocols** across its bundled `sing-box` + `Xray-core` dual-engine architecture:
- **VLESS** (TCP, TLS, REALITY, WebSocket, gRPC, HTTP/2, HTTPUpgrade, **XHTTP**, **mKCP**)
- **VMess** (TCP, TLS, WebSocket, gRPC, HTTP/2, HTTPUpgrade, QUIC, **XHTTP**, **mKCP**)
- **Trojan** (TCP, TLS, REALITY, WebSocket, gRPC, HTTP/2, HTTPUpgrade, **XHTTP**)
- **Shadowsocks** (AEAD & 2022 ciphers)
- **Hysteria2** (QUIC/TLS, Salamander obfs, bandwidth limits, port hopping)
- **TUIC v5** (QUIC/TLS, BBR/Cubic/NewReno, native/QUIC UDP relay)
- **WireGuard** (native UDP endpoint, preshared key, reserved bytes, MTU, `.conf` import)
- **SOCKS5**, **HTTP Proxy**, **HTTPS Proxy** (HTTP over TLS), and **SSH** (password or private key)

### Importing & Exporting
- **Import:** Clipboard (single or multi-line links, Base64), Config Files (`.json`, `.yaml`, `.conf`, `.txt`), Subscription URLs, or **QR Code** (upload a screenshot/image locally or scan with a webcam).
- **Export:** Copy share URI, generate scannable QR code, or export full URI/JSON/sing-box bundles.
- **Real Latency Testing:** Click **Test All** or the clock icon on any server to run genuine concurrent end-to-end URL tests through the VPN core (or fast TCP ping). Click **Connect Fastest** to automatically select and connect to the lowest-latency reachable server.

---

## 3. Subscriptions
- Add multiple HTTP/HTTPS subscription URLs with custom names and automatic refresh intervals.
- Enable/disable individual subscriptions, refresh individually or all at once, and view last update timestamp or server error details.
- When a subscription provider sends a `Subscription-Userinfo` HTTP header, Hunnter_VPN displays real traffic usage, remaining quota, and expiration date. If not provided by the server, it displays `"Not provided by server"`.

---

## 4. Connection Modes: System Proxy vs. Wintun TUN Mode
- **System Proxy:** Updates Windows WinINet proxy settings (`127.0.0.1:<mixed_port>`). Works without Administrator privileges, but **only affects applications that honor Windows system proxy settings** (browsers, Electron apps, etc.).
- **TUN Mode (Wintun):** Creates a genuine Windows virtual network interface (`HunnterTUN`) using signed `wintun.dll` for system-wide TCP/UDP/DNS routing across all applications, games, and CLI tools. Requires running as Administrator (use the in-app **Restart as Administrator** button).
- **Routing Modes:** Switch anytime between **Rule Mode** (smart split tunneling), **Global Mode** (all non-LAN traffic via VPN), and **Direct Mode**.

---

## 5. Routing & Split Tunneling
- Manage multiple named routing profiles with priority ordering (top-to-bottom), LAN bypass, and JSON import/export.
- Create **Proxy**, **Direct**, or **Block** rules matching:
  - Domains (`exact`, `suffix`, `keyword`, `regex`)
  - IP / CIDR ranges
  - Country GeoIP & GeoSite binary `.srs` rule-sets (including one-click local caching for Iran, Ads, US, DE, etc.)
  - **Windows Applications (`process_name` / `process_path`)** with a live running-process picker.

---

## 6. DNS Management
- Add custom **UDP**, **TCP**, **DoH (DNS over HTTPS)**, **DoT (DNS over TLS)**, or Local DNS servers routed either through the VPN tunnel (leak-safe) or direct (bootstrap).
- Test any DNS server live to measure real resolution latency and inspect returned IP addresses.
- Enable **DNS Leak Protection**, configure IPv4/IPv6 DNS strategy, toggle DNS caching, or flush the Windows DNS resolver cache in one click.

---

## 7. Security, Kill Switch & Vault Encryption
- **Encrypted Storage:** All servers, keys, passwords, and subscription URLs are encrypted at rest with **Windows DPAPI** by default.
- **Optional Application Password:** Enable a master password in **Settings → Kill Switch, Privacy & Password** to encrypt your vault with **AES-256-GCM + Argon2id** and lock the app window on demand or at startup.
- **Kill Switch:** When enabled (Administrator mode), protects against DNS leaks (`UDP:53`) and immediately engages a Windows Firewall outbound block if the VPN core drops unexpectedly while keeping loopback, DHCP, and LAN accessible. Always disarms cleanly on disconnect, exit, crash recovery, or uninstall.
- **Themes & Languages:** Toggle Obsidian Black & Gold (Dark) / Alabaster & Gold (Light) themes and switch between **English** and **Persian (فارسی RTL)** in Settings.
