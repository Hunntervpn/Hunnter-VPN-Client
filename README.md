<div align="center">

<img src="src/assets/hunnter-logo.png" alt="Hunnter VPN Logo" width="110" />

# Hunnter VPN — Beyond Limits. Stay Connected.

**کلاینت دسکتاپ بومی، فوق‌سبک و ضدِاختلال برای ویندوز ۱۰ و ۱۱ (۶۴ بیتی)**
*Native, Ultra-Lightweight, Anti-Disruption VPN Client powered by Tauri 2, Rust, sing-box & Xray-core*

[![Latest Release](https://img.shields.io/github/v/release/Hunntervpn/Hunnter-VPN-Client?style=for-the-badge&color=0affef&label=Release)](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%20x64-00d0ff?style=for-the-badge&logo=windows)](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases)
[![Cores](https://img.shields.io/badge/Cores-sing--box%201.14%20%7C%20Xray%2026-24f596?style=for-the-badge)](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases)
[![Telegram](https://img.shields.io/badge/Telegram-@hunnter__vpn-26A5E4?style=for-the-badge&logo=telegram)](https://t.me/hunnter_vpn)

</div>

---

## ✨ What's New in `v2.2.0` (Anti-Disruption Edition)

- **🛡️ Built-in Anti-Disruption Engine (Hamrah Aval / DPI Bypass):**
  - **TLS ClientHello Fragmentation** on both `sing-box 1.14.6` (`tls.fragment`) and `Xray-core 26.11.9` (`fragment` outbound).
  - **TLS Record Splitting (`rec_split`)** to defeat fake-RST DPI injection and mid-stream throttling.
  - **Automatic QUIC / HTTP3 (UDP 443) Blocking** to eliminate browser stalls on networks where UDP/QUIC is dropped.
  - One-click **Anti-Disruption (DPI)** switch on the Dashboard + **Apply Hamrah Aval Optimal Preset** in Network Settings.
- **🌐 Optimal Iran DNS Defaults:**
  - Preconfigured with verified fast DoH/DoT resolvers: **AdGuard DoH (`94.140.14.14`)**, **Google DoH (`8.8.8.8`)**, and **Quad9 DoT (`9.9.9.9`)** with full DNS Leak Protection.
- **☁️ Automated GitHub Actions Cloud Builds:**
  - Reproducible Windows x64 NSIS Installer (`.exe`) and Portable (`.zip`) builds compiled directly on GitHub runners.

---

## 💎 Core Features | ویژگی‌های کلیدی

| Feature | Details |
|---|---|
| **🌌 Cosmic Liquid Glass UI** | Synchronized with **Hunnter UI** neon-turquoise glassmorphism (`Dark` & `Arctic Crystal Light`), floating icon-rail sidebar, zero-splash instant startup, and full **English + فارسی (RTL)** support. |
| **🌍 Interactive 3D Earth Map** | WebGL photorealistic 3D Earth with NASA Blue Marble & city lights, real-time Source → VPN Exit route arcs, live geolocation verification through the active tunnel. |
| **⚡ Dual-Core Native Engine** | Official `sing-box v1.14.6` + `Xray-core v26.11.9` + signed `Wintun 0.14.1` — zero simulated connections, zero fabricated metrics. |
| **🔌 11 Protocols & 10 Transports** | `VLESS`, `VMess`, `Trojan`, `Shadowsocks`, `Hysteria2`, `TUIC v5`, `WireGuard`, `SOCKS5`, `HTTP/HTTPS`, `SSH` over `TCP`, `TLS`, `REALITY`, `WebSocket`, `gRPC`, `H2`, `QUIC`, `HTTPUpgrade`, `XHTTP`, and `mKCP`. |
| **🧭 Smart Split Tunneling** | Domain, IP/CIDR, Country `.srs` GeoIP/GeoSite (Bypass Iran preset included), and Windows Process/App rules. |
| **🔒 Security & Recovery** | Windows Firewall **Kill Switch**, Windows DPAPI + optional AES-256-GCM / Argon2id Vault Lock, `.hvpn` encrypted backup/restore, and automatic crash/network recovery. |

---

## 📦 Download & Release History | دانلود و تاریخچه نسخه‌ها

All previous releases remain available in [**GitHub Releases**](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases):

| Version | Highlights | Download |
|---|---|---|
| **`v2.2.0`** *(Latest)* | Anti-Disruption DPI Engine (TLS Fragment + Record Split + Block QUIC), AdGuard/Google/Quad9 DoH defaults, GitHub Actions Cloud Build | [Download v2.2.0](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/tag/v2.2.0) |
| **`v2.1.0`** | Plan 20 Cosmic Liquid Glass UI, WebGL Photorealistic 3D Earth, Floating Icon-Rail, Zero Loading Screen | [Download v2.1.0](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/tag/v2.1.0) |
| **`v2.0.0`** | Initial native Tauri 2 + Rust dual-core (`sing-box` + `Xray`) Windows x64 client | [All Releases](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases) |

---

## 📊 Measured Footprint (Windows 11 x64)

| Metric | Measured Value |
|---|---|
| **Windows Installer (`.exe`, LZMA)** | ~30.8 MB |
| **Portable Package (`.zip`)** | ~42.6 MB |
| **Native `Hunnter_VPN.exe` Idle RAM** | ~7.1 MB |
| **Active `sing-box.exe` Core RAM** | ~9.4 MB |
| **Idle CPU Usage** | ~0.0% |
| **External Dependencies** | Built-in Windows 10/11 + Edge WebView2 only |

---

## 📚 Documentation

- [INSTALL.md](INSTALL.md) — Installation, Portable Mode, UAC Elevation & Network Recovery
- [USER_GUIDE.md](USER_GUIDE.md) — Complete User Guide
- [BACKUP_RESTORE.md](BACKUP_RESTORE.md) — Encrypted `.hvpn` Backup & Restore Guide
- [BUILD.md](BUILD.md) — Reproducible Build Instructions
- [TESTING_REPORT.md](TESTING_REPORT.md) — QA & Footprint Verification Report

---

<div align="center">

**Official Channel:** [t.me/hunnter_vpn](https://t.me/hunnter_vpn) • **Panel Project:** [Hunntervpn/hunnter-ui](https://github.com/Hunntervpn/hunnter-ui)

</div>
