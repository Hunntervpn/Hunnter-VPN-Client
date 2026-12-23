<#
.SYNOPSIS
Builds the complete release Hunnter_VPN Windows x64 application:
  1. Typechecks & bundles Preact/Vite frontend (dist/)
  2. Compiles optimized Rust/Tauri 2 release binary + NSIS .exe installer (LZMA)
  3. Packages self-contained Portable .zip release (with portable.flag)
Automatically uses installed Visual Studio Build Tools if present,
or falls back to portable xwin+Zig toolchain in %LOCALAPPDATA%\hunnter-build-tools.
#>
$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot
$OutDir   = Join-Path $RepoRoot "release"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

# Detect whether MSVC link.exe is available; otherwise activate portable xwin + Zig shims
if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    $toolsDir = "$env:LOCALAPPDATA\hunnter-build-tools"
    if (Test-Path "$toolsDir\bin\link.exe") {
        Write-Host "Using portable MSVC xwin + Zig build toolchain from $toolsDir"
        $crt = "$toolsDir\xwin-sdk\crt\lib\x86_64"
        $ucrt = "$toolsDir\xwin-sdk\sdk\lib\ucrt\x86_64"
        $um = "$toolsDir\xwin-sdk\sdk\lib\um\x86_64"
        $incCrt = "$toolsDir\xwin-sdk\crt\include"
        $incUcrt = "$toolsDir\xwin-sdk\sdk\include\ucrt"
        $incUm = "$toolsDir\xwin-sdk\sdk\include\um"
        $incSh = "$toolsDir\xwin-sdk\sdk\include\shared"
        $env:PATH = "$toolsDir\bin;$toolsDir\zig;$env:PATH"
        $env:CC = "$toolsDir\bin\clang.exe"
        $env:CXX = "$toolsDir\bin\clang++.exe"
        $env:AR = "$toolsDir\bin\lib.exe"
        $env:LIB = "$crt;$ucrt;$um"
        $env:INCLUDE = "$incCrt;$incUcrt;$incUm;$incSh"
    } else {
        throw "Neither Visual Studio Build Tools (link.exe) nor portable build tools found. See BUILD.md."
    }
}

# Ensure core binaries exist
$BinDir = Join-Path $RepoRoot "src-tauri\resources\bin"
foreach ($f in @("sing-box.exe", "xray.exe", "wintun.dll")) {
    if (-not (Test-Path (Join-Path $BinDir $f))) {
        throw "Missing core binary $f in $BinDir. Run scripts\download-cores.ps1 first."
    }
}

Set-Location $RepoRoot
Write-Host "`n[1/3] Building frontend production bundle..."
npm.cmd run build

Write-Host "`n[2/3] Building native Tauri 2 release binary & NSIS installer (.exe)..."
npx.cmd tauri build --bundles nsis

$NsisDir = Join-Path $RepoRoot "src-tauri\target\release\bundle\nsis"
$Installer = Get-ChildItem $NsisDir -Filter "*-setup.exe" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $Installer) {
    throw "NSIS installer was not produced in $NsisDir"
}
$Pkg = Get-Content (Join-Path $RepoRoot "package.json") -Raw | ConvertFrom-Json
$AppVersion = $Pkg.version
$DestInstaller = Join-Path $OutDir "Hunnter_VPN_${AppVersion}_x64-setup.exe"
Copy-Item -Force $Installer.FullName $DestInstaller

Write-Host "`n[3/3] Packaging self-contained Portable x64 release..."
$PortDir = Join-Path $OutDir "Hunnter_VPN_Portable_x64"
if (Test-Path $PortDir) { Remove-Item -Recurse -Force $PortDir }
New-Item -ItemType Directory -Force -Path (Join-Path $PortDir "bin"), (Join-Path $PortDir "icons") | Out-Null

Copy-Item -Force (Join-Path $RepoRoot "src-tauri\target\release\hunnter-vpn.exe") (Join-Path $PortDir "Hunnter_VPN.exe")
Copy-Item -Force (Join-Path $BinDir "*") (Join-Path $PortDir "bin\")
Copy-Item -Force (Join-Path $RepoRoot "src-tauri\icons\tray-*.png") (Join-Path $PortDir "icons\")
"Portable mode enabled — user data is stored in .\data\" | Set-Content (Join-Path $PortDir "portable.flag")

$PortZip = Join-Path $OutDir "Hunnter_VPN_${AppVersion}_x64-portable.zip"
if (Test-Path $PortZip) { Remove-Item -Force $PortZip }
Compress-Archive -Path "$PortDir\*" -DestinationPath $PortZip -CompressionLevel Optimal

Write-Host "`n=== Release Artifacts Ready ==="
Get-Item $DestInstaller, $PortZip | Format-Table Name, @{N='SizeMB';E={[math]::Round($_.Length/1MB,2)}}
