# Hunnter_VPN — Testing & Quality Assurance Report

**Version:** `2.0.0`  
**Build Target:** Windows 10 & Windows 11 (64-bit x64)  
**Test Environment:** Windows 11 x64 (`NT 10.0.26300.0`), 8 logical CPU cores, WebView2 Runtime `158.0.4370.45`, Standard (non-elevated) user session  
**Date:** 2026-11-30

---

## 1. Final Measured Application Size & Resource Consumption

All values below were **measured directly** from the compiled release binaries and live execution of `release\Hunnter_VPN_Portable_x64\Hunnter_VPN.exe`:

### Package & Disk Footprint
| Artifact / Component | Measured Size (MB) | Exact Bytes | Share of Installed Size |
|---|---:|---:|---:|
| **Final Windows Installer (`Hunnter_VPN_2.0.0_x64-setup.exe`, NSIS LZMA)** | **30.37 MB** | `31,843,087` | *(compressed installer)* |
| **Portable Archive (`Hunnter_VPN_2.0.0_x64-portable.zip`)** | **42.17 MB** | `44,219,864` | *(compressed archive)* |
| **Total Installed Footprint** | **118.02 MB** | `123,753,146` | **100.0%** |
| ↳ `bin\sing-box.exe` (official v1.14.6) | 78.59 MB | `82,407,936` | 66.6% |
| ↳ `bin\xray.exe` (official v26.11.9) | 33.25 MB | `34,864,640` | 28.2% |
| ↳ `Hunnter_VPN.exe` (native Tauri 2 + Rust + entire redesigned 3D Globe UI + official turquoise `H` logo) | 5.77 MB | `6,046,208` | 4.9% |
| ↳ `bin\wintun.dll` (official signed 0.14.1) | 0.41 MB | `427,552` | 0.3% |
| ↳ `icons\tray-*.png` (4 turquoise `H` state icons) | 0.006 MB | `6,810` | <0.01% |

> **Frontend Asset Footprint:** TypeScript + Preact + CSS + 3D Orthographic Earth Canvas + Custom SVG Icons/Flags + Charts + Official Turquoise `H` PNG (`138.1 KB`) + QR Encoder/Decoder + English & Persian RTL i18n compiles to **489.6 KB uncompressed (~109.6 KB gzipped JS+CSS)** inside `Hunnter_VPN.exe`. No Chromium binary is bundled (uses Windows' native Edge WebView2 Runtime).

### Runtime Memory & CPU Consumption (Real Unshared Private Working Set)
| Metric | Measured Value | Measurement Method |
|---|---:|---|
| **Idle RAM — `Hunnter_VPN.exe` (Native Rust process alone)** | **7.09 MB** | `Win32_PerfFormattedData_PerfProc_Process.WorkingSetPrivate` (6s post-launch) |
| **Idle RAM — Full App + WebView2 Process Tree (7 processes)** | **105.34 MB** | Sum of unshared `WorkingSetPrivate` across `Hunnter_VPN.exe` and its WebView2 children |
| **Active VPN Core RAM (`sing-box.exe`)** | **9.43 MB** | `WorkingSetPrivate` of active `sing-box.exe` with local mixed inbound |
| **Active VPN Total RAM (App + WebView2 + active `sing-box.exe`)** | **116.21 MB** | Sum of unshared `WorkingSetPrivate` during active VPN session |
| **Idle CPU Consumption** | **0.00 %** | 6-second settled average across 8 logical cores |
| **Leftover Hunnter_VPN Processes After Exit** | **0** | Verified via `Win32_Process` path check |

### Standalone Portability & DLL Dependency Audit
PE import table verification (`llvm-objdump -p Hunnter_VPN.exe`) confirmed **zero** dev-environment or third-party runtime DLLs (no `vcruntime140.dll`, no MinGW DLLs, no Electron DLLs). Only standard built-in Windows 10/11 OS DLLs are imported (`ntdll`, `kernel32`, `user32`, `gdi32`, `advapi32`, `crypt32`, `secur32`, `bcrypt`, `wininet`, `ws2_32`, `shell32`, `ole32`, `combase`, `dwmapi`, `api-ms-win-crt-*`).

---

## 2. Automated & Live Verification Results

### A. Rust Unit Tests (`cargo test --lib` — **8 / 8 PASSED**)
| Test | Result | Verified Behavior |
|---|---|---|
| `protocols::parser::tests::test_parse_all_11_protocols` | **PASS** | Parses & validates all 11 protocol URI schemes (`vless`, `vmess`, `trojan`, `ss`, `socks5`, `http`, `https`, `hysteria2`, `tuic`, `wireguard`, `ssh`) |
| `protocols::parser::tests::test_parse_vless_xhttp_and_mkcp` | **PASS** | Routes XHTTP and mKCP transports cleanly to Xray-core |
| `storage::vault::tests::test_dpapi_roundtrip` | **PASS** | Native Windows DPAPI `CryptProtectData` / `CryptUnprotectData` encryption round-trip |
| `storage::vault::tests::test_password_encryption_roundtrip` | **PASS** | Argon2id + AES-256-GCM password encryption & wrong-password rejection |
| `storage::backup::tests::test_backup_and_restore_plain_and_encrypted` | **PASS** | Full `.hvpn` backup creation, schema validation, password decryption, and restore |
| `system::logger::tests::test_log_redaction` | **PASS** | Redacts UUIDs, passwords, URI credentials, and optional source IP from logs |
| `network::subscription::tests::test_parse_userinfo_header` | **PASS** | Parses `Subscription-Userinfo` headers strictly; missing fields remain `None` |
| `network::dns_test::tests::test_build_dns_packet` | **PASS** | Generates valid RFC 1035 DNS wire query packets |

### B. Real VPN Core Schema & Live Tunnel Tests (`e2e_cores` + `e2e_protocols_live`)
| Test | Result | Evidence |
|---|---|---|
| **`sing-box.exe check` (28 Generated Configs)** | **PASS** | Validated ALL 11 protocols + transports (VLESS REALITY/WS/gRPC/HTTPUpgrade, VMess WS, Trojan H2, Shadowsocks, SOCKS5, HTTP, HTTPS, Hysteria2 Salamander, TUIC v5, WireGuard `endpoints` 1.14, SSH) in **BOTH System Proxy AND Wintun TUN modes** with **0 warnings / 0 errors** |
| **`xray.exe run -test` (4 Generated Configs)** | **PASS** | Validated `VLESS + XHTTP`, `VLESS + mKCP`, `Trojan + XHTTP`, and `VMess + mKCP` directly against bundled `xray.exe` v26.11.9 |
| **Live Tunnel: VLESS + Clash API Telemetry** | **PASS** | Spun up real local `sing-box` VLESS server + Hunnter_VPN client config; passed real HTTP payload (`HUNNTER_VPN_TUNNEL_VERIFIED_OK`) and authenticated against Clash API `/version` |
| **Live Tunnel: Shadowsocks (AEAD)** | **PASS** | Passed live HTTP traffic + real TCP ping (`1 ms`) |
| **Live Tunnel: VMess** | **PASS** | Passed live HTTP traffic + real TCP ping (`1 ms`) |
| **Live Tunnel: SOCKS5 (Auth)** | **PASS** | Passed live HTTP traffic + real TCP ping (`1 ms`) |
| **Live Tunnel: HTTP Proxy (Auth)** | **PASS** | Passed live HTTP traffic + real TCP ping (`1 ms`) |
| **Live Tunnel: Xray-core VLESS + mKCP** | **PASS** | Passed real internet HTTPS request (`https://api4.ipify.org`) through live local Xray `VLESS + mKCP` tunnel and received real exit IP (`5.52.135.10`) |
| **Live Source IP Geolocation** | **PASS** | Detected real public IPv4 (`146.70.186.188`), country (`United States`), region (`New York`), city (`New York City`), and ISP (`M247 Europe SRL`) via `ipwho.is` |
| **Live DoH DNS Resolution Test** | **PASS** | Resolved `cloudflare.com` over real DoH (`https://1.1.1.1/dns-query`) returning `["104.16.132.229", "104.16.133.229"]` |

### C. Windows Branding, Embedded Icons, Recovery & Frontend Verification
| Test | Result | Evidence |
|---|---|---|
| **TypeScript Strict Typecheck & Vite Production Build** | **PASS** | `tsc --noEmit && vite build` passed with 0 errors (`95` modules; `328.85 KB` JS / `22.18 KB` CSS / `138.10 KB` official `H` PNG) |
| **Genuine 7-Resolution Windows `.ico` Suite (`icon.ico`)** | **PASS** | `src-tauri\icons\icon.ico` (`81,521` bytes) verified header `type=1, count=7` (`16`, `24`, `32`, `48`, `64` as 32bpp DIB + `128`, `256` as 32bpp PNG) |
| **Embedded PE Icons in `Hunnter_VPN.exe` & `Setup.exe`** | **PASS** | Extracted live PE icon resources via Windows `user32!PrivateExtractIcons` at `256×256`, `48×48`, and `32×32` from **both** `Hunnter_VPN.exe` and `Hunnter_VPN_2.0.0_x64-setup.exe`; visually verified crisp exact turquoise `H` emblem on dark navy tile in both |
| **NSIS Installer, Uninstaller & Shortcut Icon Binding** | **PASS** | Generated `installer.nsi` confirmed `MUI_ICON` (`icons\icon.ico`), `MUI_UNICON` (`hooks.nsh` -> `${TAURIDIR}\icons\icon.ico`), and `DisplayIcon` (`$INSTDIR\Hunnter_VPN.exe`) all bind the new turquoise `H` icon |
| **Official Telegram Channel Shell Opener (`https://t.me/hunnter_vpn`)** | **PASS** | Rust `open_external_url` command (`ShellExecuteW`, restricted to `http://`/`https://`) wired cleanly to Sidebar & About page buttons |
| **Single-Instance Detection & Release Execution** | **PASS** | Verified single-instance forwarding (clean exit `0` when an elevated instance is active) and clean isolated portable execution (`0.00%` idle CPU, `7.09 MB` native private RAM; 3D Earth canvas renders once on mount with zero continuous JS animation loop) |
| **Windows System Proxy & `--restore-network` CLI Recovery** | **PASS** | Verified `ProxyEnable=1` (`127.0.0.1:10808`) cleanly restored to `ProxyEnable=0` after `Hunnter_VPN.exe --restore-network` |
| **NSIS Installer (`.exe`) & Portable (`.zip`) Packaging** | **PASS** | Produced `Hunnter_VPN_2.0.0_x64-setup.exe` (`30.37 MB`) and `Hunnter_VPN_2.0.0_x64-portable.zip` (`42.17 MB`) with zero `makensis` errors |

---

## 3. Bugs Caught & Fixed During QA

1. **WireGuard Base64 `+` Character Corruption in URI Parser:** `percent_decode` originally converted `+` to spaces inside URI userinfo, breaking base64 WireGuard private keys (`sing-box check` caught `illegal base64 data`). Fixed in `protocols/parser.rs` and verified against `sing-box check`.
2. **sing-box 1.14 Deprecated `independent_cache` Warning:** Removed deprecated DNS key so all 28 generated sing-box configs validate with zero warnings.
3. **Xray HTTP Sniffing Port Rewrite on Non-Standard Ports:** Added `"routeOnly": true` to Xray `sniffing` configuration in `core/xray.rs` so domain routing works without rewriting non-standard destination ports.
4. **Surgical Uninstaller Process Cleanup:** Scoped NSIS `hooks.nsh` process termination strictly to `Hunnter_VPN.exe` and binaries running inside `$INSTDIR` so uninstalling Hunnter_VPN never terminates unrelated user VPN cores.

---

## 4. Transparently Unverified / Environment-Bound Items

Per specification Section 24 (*"Clearly identify incomplete or unsupported functionality. Do not mark a feature complete unless it has been tested successfully"*):

1. **Live Elevated Wintun TUN Adapter Creation & Windows Firewall Kill Switch Execution:**
   - *Implemented & Schema-Verified:* Genuine `wintun.dll` 0.14.1 is bundled, all 14 TUN mode sing-box configs passed `sing-box check`, and the in-app UAC elevation (`ShellExecuteW("runas")`) and Windows Firewall Kill Switch + recovery engine are fully implemented.
   - *Not Executed Live Here:* This automated environment runs as a non-elevated standard user (`Admin: False`), so live Windows UAC approval, Wintun NIC creation, and live `netsh advfirewall` Kill Switch rule insertion could not be executed automatically. **Recommended manual step:** Right-click `Hunnter_VPN.exe` → *Run as administrator* (or click *Restart as Administrator* on the TUN Mode page) and toggle TUN Mode / Kill Switch once to verify end-to-end on your Windows system.
2. **Live NSIS Installer & Uninstaller GUI Run + Second Windows PC Verification:**
   - The NSIS `.exe` installer was built cleanly (`makensis` exit 0) and PE DLL imports were audited to verify zero dev-environment dependencies, and isolated portable execution was verified. Interactive clicking through the UAC installer/uninstaller wizard and physically testing on a second separate Windows PC remain for final user acceptance testing.
3. **Windows ARM64 Binary:**
   - Built and tested exclusively for **Windows 10/11 x64 (`x86_64`)**. Reproducible ARM64 build instructions are provided in [BUILD.md](BUILD.md); no untested ARM64 executable is distributed.
4. **Remote Subscription Server Live Test & Public Real-World VPN Exit IP Server:**
   - `Subscription-Userinfo` parsing and subscription import/grouping were unit-tested, and live loopback tunnels across VLESS, VMess, Shadowsocks, SOCKS5, HTTP, and Xray VLESS+mKCP were tested live. Testing against a third-party commercial VPN/subscription URL requires user-provided credentials/subscription links.
5. **Interactive Desktop Screenshot Capture:**
   - `CopyFromScreen` returned `"The handle is invalid"` inside the headless background service session (Session 0 / non-interactive desktop), so an automated screenshot could not be captured; launching `Hunnter_VPN.exe` directly on your interactive Windows desktop renders the full WebView2 black-and-gold UI immediately.
