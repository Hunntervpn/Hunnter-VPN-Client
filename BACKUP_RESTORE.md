# Backup & Restore Guide — Hunnter_VPN

Hunnter_VPN stores all user data persistently in `%APPDATA%\Hunnter_VPN\` (or `.\data\` in Portable mode) — never in temporary folders — and provides complete Backup & Restore so your configuration survives application or Windows reinstalls.

---

## What Is Included in a Backup (`.hvpn`)
Every `.hvpn` backup bundle includes:
- All **Servers** (manual & subscription-synced, favorites, groups, protocol settings, credentials)
- All **Subscriptions** (URLs, names, refresh schedules)
- All **Routing Profiles & Rules** (custom rules, priorities, LAN bypass, split-tunneling apps)
- All **DNS Configurations** (custom UDP/TCP/DoH/DoT servers, leak protection, strategy)
- All **Application Settings & Preferences** (themes, language, TUN settings, ports, Kill Switch preferences, GeoIP providers)

---

## Creating a Manual Backup
1. Open **Settings → Backup & Restore**.
2. *(Optional)* Choose a custom backup folder (for example, a secondary drive like `D:\Backups\Hunnter_VPN` or cloud-synced folder). If left blank, backups are saved to `%APPDATA%\Hunnter_VPN\backups\`.
3. *(Recommended)* Enter an **Encryption Password** to encrypt the `.hvpn` file with **AES-256-GCM + Argon2id** before saving.
4. Click **Create Backup Now**.

## Automatic Scheduled Backups
- Enable **Automatic Scheduled Backups** in **Settings → Backup & Restore**.
- Hunnter_VPN automatically creates timestamped backups (`hunnter_vpn_backup_YYYYMMDD_HHMMSS.hvpn`) and rotates older backups according to your retention setting.

---

## Restoring After Reinstalling Hunnter_VPN or Windows
1. Install or extract **Hunnter_VPN** on your Windows 10/11 PC.
2. Open **Settings → Backup & Restore**.
3. Either click **Inspect & Restore** beside a backup listed in your backup folder, OR paste the full path to any `.hvpn` file you saved externally.
4. If the backup was encrypted, enter the backup password and click **Validate**.
5. Review the validated summary (app version, server count, subscription count, routing profiles).
6. Click **Restore Backup Now**. Hunnter_VPN safely disconnects any active session, validates the schema, imports everything, and re-encrypts your local vault automatically.
