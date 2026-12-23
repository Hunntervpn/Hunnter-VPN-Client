# Installing & Uninstalling Hunnter_VPN

**Supported Operating Systems:** Windows 10 (64-bit, build 1809+) and Windows 11 (64-bit).  
**WebView2 Requirement:** Uses Windows' built-in Microsoft Edge WebView2 Runtime (pre-installed on Windows 11 and modern Windows 10; the installer automatically downloads the official WebView2 bootstrapper silently only if missing).

---

## Option 1: Native Windows Installer (`.exe`)

1. Run `release\Hunnter_VPN_2.0.0_x64-setup.exe`.
2. Follow the installation wizard.
3. Launch **Hunnter_VPN** from the Start Menu or Desktop shortcut.
4. User data (encrypted server vault, subscriptions, routing profiles, backups, and traffic history) is safely stored in `%APPDATA%\Hunnter_VPN\` — never in temporary folders.

### Uninstalling Safely
- Uninstall normally via **Windows Settings → Apps → Installed Apps → Hunnter_VPN → Uninstall**.
- The NSIS uninstaller automatically runs cleanup hooks (`hooks.nsh`):
  - Terminates any running VPN core processes cleanly.
  - Runs `Hunnter_VPN.exe --restore-network` to restore your original Windows System Proxy settings.
  - Removes all `Hunnter_VPN_KillSwitch_*` Windows Firewall rules.
  - Removes the Windows startup registry entry.
- Your network connectivity is **never left broken** after uninstall.

---

## Option 2: Portable Edition (`.zip`)

1. Extract `release\Hunnter_VPN_2.0.0_x64-portable.zip` to any writable folder (e.g., `D:\Tools\Hunnter_VPN\` or a USB drive).
2. Keep the `portable.flag` file beside `Hunnter_VPN.exe`.
3. Launch `Hunnter_VPN.exe`. All configuration, encrypted vault data, rule-sets, and backups are stored inside `.\data\` in the same folder.

---

## Administrator Privileges (for Wintun TUN Mode & Kill Switch)

- **System Proxy Mode** works immediately as a standard Windows user (no Administrator privileges needed).
- **Wintun TUN Mode** (system-wide virtual network adapter) and **Windows Firewall Kill Switch** require Administrator privileges on Windows.
- Click **"Restart as Administrator (UAC)"** inside **TUN Mode** in the app (or right-click `Hunnter_VPN.exe` → *Run as administrator*) whenever you want to use TUN Mode or Kill Switch.

---

## Emergency Network Recovery (CLI)

If Windows ever experiences an unexpected power loss while connected, launching Hunnter_VPN automatically checks `recovery_state.json` and restores Windows networking. You can also run recovery manually at any time:
```powershell
Hunnter_VPN.exe --restore-network
```
