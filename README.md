# 🛡️ Hunnter VPN Client (Windows & Android)

[![Official Release](https://img.shields.io/github/v/release/Hunntervpn/Hunnter-VPN-Client?style=for-the-badge&color=00e5ff)](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/latest)
[![Telegram Channel](https://img.shields.io/badge/Telegram-@hunnter__vpn-26A5E4?style=for-the-badge&logo=telegram)](https://t.me/hunnter_vpn)
[![Support](https://img.shields.io/badge/Support-@Tarssedia-7c3aed?style=for-the-badge&logo=telegram)](https://t.me/Tarssedia)
[![Server Panel](https://img.shields.io/badge/Server%20Panel-Hunnter--UI-10b981?style=for-the-badge&logo=github)](https://github.com/Hunntervpn/hunnter-ui)

**Hunnter VPN Client** is a unified, cross-platform VPN application for **Windows (`v2.1.0`)** and **Android (`v2.0.0`)** powered by a **Dual-Core engine (`Xray-core` + `sing-box`)**, **Smart Iran Split Tunneling**, the **Signature Winged Shield UI**, and seamless **Hunnter-UI** subscription synchronization.

- 📢 **Telegram Channel:** [@hunnter_vpn](https://t.me/hunnter_vpn)
- 💬 **Support:** [@Tarssedia](https://t.me/Tarssedia)
- 🖥️ **Server Control Panel:** [Hunntervpn/hunnter-ui](https://github.com/Hunntervpn/hunnter-ui)

---

## 📥 Direct Downloads (`v2.1.0`)

| Platform | Variant | Size | Direct Download | SHA-256 |
| --- | --- | --- | --- | --- |
| **Windows (64-bit)** | Standard Installer (Recommended) | `30.84 MB` | [Hunnter_VPN_2.1.0_x64-setup.exe](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/download/v2.1.0/Hunnter_VPN_2.1.0_x64-setup.exe) | `fd509158c7e1b982a614ab084e90c06ee852c30a9e72e3fc75662254652d4312` |
| **Windows (64-bit)** | Portable Package (No-Install) | `42.65 MB` | [Hunnter_VPN_2.1.0_x64-portable.zip](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/download/v2.1.0/Hunnter_VPN_2.1.0_x64-portable.zip) | `23b4021550062e7e2c44df8a3cc4b0a647d55dd37b82ee25835d1aa719ee6b5` |
| **Android (APK)** | `arm64-v8a` — Modern 64-bit (Recommended) | `85.45 MB` | [Hunnter_VPN_2.0.0_arm64-v8a.apk](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/download/v2.1.0/Hunnter_VPN_2.0.0_arm64-v8a.apk) | `325b345e3670d5c56b74c84199a083d0af2ce3ff00da6b3d86551ca451e910c3` |
| **Android (APK)** | `armeabi-v7a` — Older 32-bit ARM | `86.53 MB` | [Hunnter_VPN_2.0.0_armeabi-v7a.apk](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/download/v2.1.0/Hunnter_VPN_2.0.0_armeabi-v7a.apk) | `ace80b5cdd2a7796b1676e7aa28389766e199b863769666022e33a30f222d79c` |
| **Android (APK)** | `x86_64` — Emulators / x86_64 Tablets | `88.29 MB` | [Hunnter_VPN_2.0.0_x86_64.apk](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/download/v2.1.0/Hunnter_VPN_2.0.0_x86_64.apk) | `78abcaaa12f16fcd331ec4fbf2d6cf168302ba936da6ea0bad4debf2df3a55a9` |
| **Android (APK)** | `universal` — All Android Architectures | `161.61 MB` | [Hunnter_VPN_2.0.0_universal.apk](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/download/v2.1.0/Hunnter_VPN_2.0.0_universal.apk) | `5eca856231b306c0894971231343655c145a8be590326b6571d54a22eec22c8c` |
| **Checksums** | All Release SHA-256 Hashes | — | [SHA256SUMS.txt](https://github.com/Hunntervpn/Hunnter-VPN-Client/releases/download/v2.1.0/SHA256SUMS.txt) | — |

> **Note:** Linux desktop builds are planned for upcoming releases.

---

## ✨ Features (English)

- **Dual-Core VPN Engine:**
  - **`Xray-core`:** VLESS (REALITY, XHTTP, WebSocket, gRPC, HTTPUpgrade, mKCP), VMess, Trojan, Shadowsocks, WireGuard, SOCKS5, and HTTP.
  - **`sing-box`:** Hysteria2, TUIC v5, and SSH.
- **Smart Iran Split Tunneling:**
  - Built-in `geoip:ir` and `geosite:ir` direct routing rules out of the box.
  - **Per-App Split Tunneling** on Android so Iranian banking, ride-hailing, and local services always stay on your real Iran IP without disconnecting the VPN.
- **Signature Winged Shield UI:**
  - **Obsidian (Dark)** and **Crisp Alabaster (Light)** themes with **English** and **Persian (RTL)** language support.
  - Real-time upload/download throughput graph and live **source → destination IP** inspection.
- **Desktop & Mobile Power Tools:**
  - **Windows:** System Proxy mode + full **TUN mode** for system-wide routing.
  - **Android:** **Quick Settings Tile** for 1-tap connect/disconnect and **Biometric Lock** for app security.
  - **Subscriptions & Backup:** Auto-updating subscription links showing remaining traffic & **Jalali / Gregorian** expiry dates, **Offline QR Scanner**, **Bulk Ping & Auto-Fastest Server**, and cross-device **`.hvpn`** encrypted backup/restore.

---

## 🚀 Quick Installation & SHA-256 Verification

### Windows (`v2.1.0`)
1. Download `Hunnter_VPN_2.1.0_x64-setup.exe` (recommended) or `Hunnter_VPN_2.1.0_x64-portable.zip`.
2. *(Optional)* Verify integrity in PowerShell:
   ```powershell
   Get-FileHash .\Hunnter_VPN_2.1.0_x64-setup.exe -Algorithm SHA256
   ```
3. Run the installer (or extract the portable ZIP) and choose **System Proxy** or **TUN Mode**.
4. Import your **Hunnter-UI** subscription link, paste a config, or import a `.hvpn` backup.

### Android (`v2.0.0`)
1. Download `Hunnter_VPN_2.0.0_arm64-v8a.apk` for modern 64-bit phones (use `armeabi-v7a` for older 32-bit devices or `universal` if unsure).
2. *(Optional)* Verify integrity:
   ```bash
   sha256sum Hunnter_VPN_2.0.0_arm64-v8a.apk
   ```
3. Install the APK (enable *"Install from unknown sources"* if prompted).
4. Add your subscription link or scan a QR code using the built-in **Offline QR Scanner**, enable **Smart Iran Split Tunneling** / per-app bypass as needed, and tap the **Winged Shield** to connect.

---

## 🇮🇷 امکانات کلیدی (فارسی)

**کلاینت رسمی Hunnter VPN** برای **ویندوز (`v2.1.0`)** و **اندروید (`v2.0.0`)** با هسته دوگانه قدرتمند، رابط کاربری اختصاصی **سپر بالدار (Winged Shield)** و هماهنگی کامل با پنل سرور **[Hunnter-UI](https://github.com/Hunntervpn/hunnter-ui)** طراحی شده است:

- **موتور دوگانه (`Xray-core` + `sing-box`):** پشتیبانی کامل از پروتکل‌های **VLESS** (REALITY، XHTTP، WS، gRPC، HTTPUpgrade، mKCP)، **VMess**، **Trojan**، **Shadowsocks**، **WireGuard**، **SOCKS5**، **HTTP**، **Hysteria2**، **TUIC v5** و **SSH**.
- **تونل‌زنی هوشمند ایران (Smart Iran Split Tunneling):** عبور مستقیم ترافیک داخلی با پایگاه‌داده `geoip:ir` و `geosite:ir` + **تفکیک برنامه (Per-App)** در اندروید تا اپلیکیشن‌های بانکی، تاکسی‌های اینترنتی و سایت‌های ایرانی همیشه با IP واقعی ایران باز شوند.
- **رابط کاربری سپر بالدار (Signature Winged Shield UI):** تم **تیره (Obsidian)** و **روشن (Crisp Alabaster)**، پشتیبانی کامل از **فارسی (راست‌به‌چپ RTL)** و **انگلیسی**، نمایش لحظه‌ای سرعت آپلود/دانلود و آی‌پی مبدأ ← مقصد.
- **امکانات حرفه‌ای برای کاربران:**
  - **ویندوز:** پشتیبانی از حالت **System Proxy** و **TUN Mode** برای پوشش کامل کل سیستم.
  - **اندروید:** کاشی دسترسی سریع (**Quick Settings Tile**) و **قفل بیومتریک (اثر انگشت / چهره)**.
  - **مدیریت اشتراک و ابزارها:** به‌روزرسانی خودکار لینک سابسکریپشن با نمایش حجم باقی‌مانده و تاریخ انقضا (**شمسی / میلادی**)، **اسکنر آفلاین QR**، **پینگ گروهی و انتخاب خودکار سریع‌ترین سرور**، و پشتیبان‌گیری یکپارچه بین دستگاه‌ها با فرمت **`.hvpn`**.
- **نکته:** نسخه دسکتاپ لینوکس در آپدیت‌های آینده منتشر خواهد شد.

---

<p align="center">
  Made with ❤️ by <a href="https://t.me/hunnter_vpn">Hunnter VPN</a> • Support: <a href="https://t.me/Tarssedia">@Tarssedia</a> • Panel: <a href="https://github.com/Hunntervpn/hunnter-ui">Hunnter-UI</a>
</p>
