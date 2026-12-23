# Building Hunnter_VPN from Source (Windows 10 / 11)

This guide explains how to reproduce the exact release build of **Hunnter_VPN** on any 64-bit Windows development machine.

## Prerequisites

1. **Windows 10 or Windows 11 (64-bit x64)**
2. **Rust toolchain (1.77+):** Install via [rustup.rs](https://rustup.rs/) with target `x86_64-pc-windows-msvc`.
3. **Node.js (20+ LTS) & npm:** Install via [nodejs.org](https://nodejs.org/).
4. **C++ Linker & Windows SDK (choose one):**
   - **Standard Path (Recommended):** Install **Visual Studio 2022 Build Tools** with the *"Desktop development with C++"* workload (provides `link.exe`, `rc.exe`, `lib.exe`, and the Windows 10/11 SDK).
   - **Zero-Admin Portable Path (No Visual Studio required):** Use `xwin` (`--arch x86_64 splat --disable-symlinks --copy`) + `zig` (`0.14.0`) + `rust-lld` as configured in `%LOCALAPPDATA%\hunnter-build-tools`. `scripts\build-release.ps1` automatically detects whether Visual Studio `link.exe` or the portable toolchain is present.
5. **Python 3.10+** *(optional, only needed if regenerating application icons via `scripts\generate-icons.py`)*.

---

## Step-by-Step Build Instructions

### 1. Install Frontend Dependencies
```powershell
npm.cmd install
```

### 2. Download Official VPN Core Binaries
Fetch official `sing-box` (v1.14.6), `Xray-core` (v26.11.9), and signed `wintun.dll` (0.14.1) into `src-tauri\resources\bin\`:
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\download-cores.ps1
```

### 3. (Optional) Regenerate Icons
```powershell
python .\scripts\generate-icons.py
```

### 4. Run Automated Tests (Unit + Core Schema + Live Tunnel Tests)
```powershell
Push-Location src-tauri
cargo test -- --nocapture
Pop-Location
```

### 5. Build Release Installer (`.exe`) & Portable Package (`.zip`)
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-release.ps1
```

This produces:
- `release\Hunnter_VPN_2.1.0_x64-setup.exe` — Native Windows NSIS installer (LZMA solid compression, custom icon, automatic uninstaller cleanup hook).
- `release\Hunnter_VPN_2.1.0_x64-portable.zip` — Self-contained Portable package (`portable.flag` stores user data in `.\data\`).

---

## Development Mode (Hot Reload)
```powershell
npm.cmd run tauri dev
```

---

## Windows ARM64 Build Notes

Official `sing-box`, `Xray-core`, and `Wintun` all publish Windows ARM64 (`aarch64`) binaries, and Tauri 2 supports `aarch64-pc-windows-msvc`. To build and test on a Windows ARM64 device:
1. Install the Rust target: `rustup target add aarch64-pc-windows-msvc`.
2. Replace `src-tauri\resources\bin\` binaries with their official `windows-arm64` equivalents (`sing-box-*-windows-arm64.zip`, `Xray-windows-arm64-v8a.zip`, and `wintun\bin\arm64\wintun.dll`).
3. Build with:
   ```powershell
   npx.cmd tauri build --target aarch64-pc-windows-msvc --bundles nsis
   ```
*(Note: The release packaged in this workspace was compiled and QA-tested exclusively on Windows x64; ARM64 builds should be tested directly on ARM64 hardware before distribution.)*
