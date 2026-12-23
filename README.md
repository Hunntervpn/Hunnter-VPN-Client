# Hunnter_VPN — Beyond Limits. Stay Connected.

A native, lightweight, full-featured Windows 10 & Windows 11 (64-bit) desktop VPN client built with **Tauri 2**, **Rust**, **Preact + TypeScript**, **sing-box (v1.14.6)**, **Xray-core (v26.11.9)**, and signed **Wintun (0.14.1)**.

---

## Highlights

- **Genuine Dual-Core VPN Engine:** Powered by official `sing-box` v1.14.6 and `Xray-core` v26.11.9 with signed `wintun.dll` for real Windows TUN networking — zero simulated connections, zero fabricated statistics.
- **All 11 VPN Protocols & 10 Transports/Security Options:**
  - **VLESS**, **VMess**, **Trojan**, **Shadowsocks**, **Hysteria2**, **TUIC v5**, **WireGuard** (sing-box 1.14 `endpoints` + `.conf` import), **SOCKS5**, **HTTP Proxy**, **HTTPS Proxy**, and **SSH**.
  - **TCP, TLS, REALITY, WebSocket, gRPC, HTTP/2, QUIC, HTTPUpgrade, XHTTP** *(Xray-core)*, and **mKCP** *(Xray-core)* — including TUN chaining for Xray-exclusive transports.
- **Authentic Source → VPN Exit World Map:**
  - Automatically detects your real pre-connect public IPv4 & IPv6, Country, Flag, Province/Region, City, ISP, and ASN globally (dynamically identifying Iranian cities/provinces and all global regions without hardcoded lists).
  - Verifies the actual external VPN Exit IPv4/IPv6 & geolocation **through the active tunnel** upon connect, server switch, disconnect, or manual refresh.
- **Cosmic Liquid Glass UI (Dark & Arctic Crystal Light) + Official Turquoise `H` Brand Identity:**
  - **Cosmic Liquid Glass (Dark)** & **Arctic Crystal Glass (Light)** themes with a floating narrow crystal-glass icon-rail sidebar, smooth GPU-light starfield & nebula animations, and instant zero-splash startup (no loading screen).
  - **English** and **Persian (فارسی RTL)** localization.
  - Interactive **WebGL Photorealistic 3D Earth** centerpiece textured with NASA Blue Marble & golden metropolitan city lights, drifting orbital clouds, cyan Fresnel atmosphere, animated 3D tunnel routes with streaming energy packets, floating glass flag pins, live & historical dual-wave traffic graphs (`Live`, `1h`, `6h`, `24h`, `7d`), one-click Quick Actions switches (`TUN Mode`, `Kill Switch`, `Auto Connect`), official Telegram link (`https://t.me/hunnter_vpn`), System Tray integration, and notifications.
- **Complete Windows Networking & Security:**
  - **System Proxy** (WinINet registry + immediate refresh) & genuine **Wintun TUN Mode** (with one-click UAC Administrator elevation).
  - **Split Tunneling & Routing Profiles:** Domain, IP/CIDR, Country `.srs` GeoIP/GeoSite rule-sets, and Windows Application/Process rules (with live running-process picker).
  - **DNS Management:** UDP, TCP, DoH, DoT, leak protection, IPv4/IPv6 strategy, cache flush, and live DNS resolution & latency tester.
  - **Kill Switch & Crash Recovery:** Windows Firewall Kill Switch with automatic cleanup on disconnect, clean exit, startup recovery, `--restore-network` CLI mode, and NSIS uninstaller hooks.
  - **Encrypted Storage & Complete Backup/Restore:** Windows DPAPI encryption by default, optional AES-256-GCM + Argon2id Application Lock Password, and manual/automatic `.hvpn` backups.

---

## Measured Footprint & Performance (Windows 11 x64 Release)

| Metric | Measured Value |
|---|---|
| **Final Windows Installer (`.exe`, LZMA)** | **30.37 MB** |
| **Portable Package (`.zip`)** | **42.17 MB** |
| **Total Installed Size** | **118.02 MB** *(sing-box 78.59 MB + Xray-core 33.25 MB + Hunnter_VPN.exe 5.77 MB + wintun.dll 0.41 MB)* |
| **Idle RAM (Native `Hunnter_VPN.exe` Private RAM)** | **7.09 MB** *(measured on clean single-instance run)* |
| **Idle RAM (Full App + WebView2 Private RAM)** | **105.34 MB** |
| **Active VPN RAM (App + WebView2 + `sing-box.exe` Private RAM)** | **116.21 MB** *(active `sing-box.exe` core: 9.43 MB)* |
| **Idle CPU (6s settled average)** | **0.00 %** *(3D Earth globe rendered once on mount; 0 continuous JS loop)* |
| **External Runtime Dependencies** | Standard built-in Windows 10/11 OS DLLs + Edge WebView2 only (zero MSVC Redistributable or dev tools required) |
| **Official Telegram Channel** | `https://t.me/hunnter_vpn` (`@hunnter_vpn`) |

---

## Release Artifacts & Documentation

- **Windows x64 Installer:** `release\Hunnter_VPN_2.1.0_x64-setup.exe`
- **Windows x64 Portable:** `release\Hunnter_VPN_2.1.0_x64-portable.zip`
- [BUILD.md](BUILD.md) — Complete reproducible build instructions
- [INSTALL.md](INSTALL.md) — Installation, portable mode, UAC elevation, uninstall & recovery
- [USER_GUIDE.md](USER_GUIDE.md) — Full feature guide
- [BACKUP_RESTORE.md](BACKUP_RESTORE.md) — Backup, encryption & reinstall restore guide
- [TESTING_REPORT.md](TESTING_REPORT.md) — Automated & live QA verification report with exact measurements
