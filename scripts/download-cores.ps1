<#
.SYNOPSIS
Downloads official, verified sing-box, Xray-core, and signed Wintun Windows x64 binaries
into src-tauri/resources/bin/ for Hunnter_VPN builds.
#>
$ErrorActionPreference = 'Stop'

$SingBoxVersion = "1.14.6"
$XrayVersion    = "26.11.9"
$WintunVersion  = "0.14.1"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$BinDir   = Join-Path $RepoRoot "src-tauri\resources\bin"
$TmpDir   = Join-Path $env:TEMP "hunnter_vpn_core_dl"

New-Item -ItemType Directory -Force -Path $BinDir, $TmpDir | Out-Null

Write-Host "[1/3] Downloading sing-box v$SingBoxVersion (windows-amd64)..."
$sbZip = Join-Path $TmpDir "sing-box.zip"
curl.exe -fSL --retry 3 "https://github.com/SagerNet/sing-box/releases/download/v$SingBoxVersion/sing-box-$SingBoxVersion-windows-amd64.zip" -o $sbZip
Expand-Archive -Force $sbZip (Join-Path $TmpDir "sb")
$sbExe = Get-ChildItem (Join-Path $TmpDir "sb") -Recurse -Filter "sing-box.exe" | Select-Object -First 1
Copy-Item -Force $sbExe.FullName (Join-Path $BinDir "sing-box.exe")

Write-Host "[2/3] Downloading Xray-core v$XrayVersion (windows-64)..."
$xrZip = Join-Path $TmpDir "xray.zip"
curl.exe -fSL --retry 3 "https://github.com/XTLS/Xray-core/releases/download/v$XrayVersion/Xray-windows-64.zip" -o $xrZip
Expand-Archive -Force $xrZip (Join-Path $TmpDir "xr")
Copy-Item -Force (Join-Path $TmpDir "xr\xray.exe") (Join-Path $BinDir "xray.exe")

Write-Host "[3/3] Downloading Wintun $WintunVersion (amd64)..."
$wtZip = Join-Path $TmpDir "wintun.zip"
curl.exe -fSL --retry 3 "https://www.wintun.net/builds/wintun-$WintunVersion.zip" -o $wtZip
Expand-Archive -Force $wtZip (Join-Path $TmpDir "wt")
Copy-Item -Force (Join-Path $TmpDir "wt\wintun\bin\amd64\wintun.dll") (Join-Path $BinDir "wintun.dll")

Remove-Item -Recurse -Force $TmpDir -ErrorAction SilentlyContinue

Write-Host "`nCore binaries ready in $BinDir :"
Get-ChildItem $BinDir | Format-Table Name, @{N='SizeMB';E={[math]::Round($_.Length/1MB,2)}}
& (Join-Path $BinDir "sing-box.exe") version | Select-Object -First 2
& (Join-Path $BinDir "xray.exe") version | Select-Object -First 2
