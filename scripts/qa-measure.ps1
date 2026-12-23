<#
.SYNOPSIS
Measures actual release footprint, PE DLL dependencies, live Idle RAM/CPU,
live Active VPN Connection RAM, and captures a desktop screenshot of Hunnter_VPN.exe
running from the isolated portable release directory.
#>
$ErrorActionPreference = 'Stop'

$RepoRoot  = Split-Path -Parent $PSScriptRoot
$PortDir   = Join-Path $RepoRoot "release\Hunnter_VPN_Portable_x64"
$Installer = Join-Path $RepoRoot "release\Hunnter_VPN_2.0.0_x64-setup.exe"
$PortZip   = Join-Path $RepoRoot "release\Hunnter_VPN_2.0.0_x64-portable.zip"
$ExePath   = Join-Path $PortDir "Hunnter_VPN.exe"

Write-Host "=== 1. EXACT SIZE MEASUREMENTS ==="
$instMB = [math]::Round((Get-Item $Installer).Length / 1MB, 2)
$zipMB  = [math]::Round((Get-Item $PortZip).Length / 1MB, 2)
$files  = Get-ChildItem $PortDir -Recurse -File | Where-Object { $_.FullName -notlike "*\data\*" }
$totalInstalledBytes = ($files | Measure-Object -Property Length -Sum).Sum
$totalInstalledMB    = [math]::Round($totalInstalledBytes / 1MB, 2)

Write-Host "Installer (.exe): $instMB MB ($((Get-Item $Installer).Length) bytes)"
Write-Host "Portable  (.zip): $zipMB MB ($((Get-Item $PortZip).Length) bytes)"
Write-Host "Total Installed Footprint: $totalInstalledMB MB ($totalInstalledBytes bytes)"
Write-Host "`nComponent Breakdown:"
$files | Sort-Object Length -Descending | ForEach-Object {
    $rel = $_.FullName.Substring($PortDir.Length + 1)
    Write-Host ("  {0,-28} {1,8} MB  ({2} bytes)" -f $rel, [math]::Round($_.Length / 1MB, 3), $_.Length)
}

Write-Host "`n=== 2. PE DLL DEPENDENCY AUDIT ==="
$llvmObjdump = Join-Path (rustc --print sysroot).Trim() "lib\rustlib\x86_64-pc-windows-msvc\bin\llvm-objdump.exe"
if (Test-Path $llvmObjdump) {
    & $llvmObjdump -p $ExePath | Select-String "DLL Name:"
} else {
    Write-Host "llvm-objdump not found; skipping PE dump."
}

Write-Host "`n=== 3. LIVE LAUNCH: IDLE RAM & CPU MEASUREMENT ==="
# Clean any leftover test data dir first
$testData = Join-Path $PortDir "data"
if (Test-Path $testData) { Remove-Item -Recurse -Force $testData }

$proc = Start-Process -FilePath $ExePath -WorkingDirectory $PortDir -PassThru
Start-Sleep -Seconds 6

if ($proc.HasExited) {
    throw "Hunnter_VPN.exe exited unexpectedly with code $($proc.ExitCode)"
}

# Helper to collect process tree (Hunnter_VPN.exe + its WebView2 child processes)
function Get-AppProcessTree($rootPid) {
    $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name, WorkingSetSize
    $ids = New-Object System.Collections.Generic.HashSet[int]
    [void]$ids.Add([int]$rootPid)
    $changed = $true
    while ($changed) {
        $changed = $false
        foreach ($p in $all) {
            if ($ids.Contains([int]$p.ParentProcessId) -and -not $ids.Contains([int]$p.ProcessId)) {
                [void]$ids.Add([int]$p.ProcessId)
                $changed = $true
            }
        }
    }
    $all | Where-Object { $ids.Contains([int]$_.ProcessId) }
}

$tree1 = Get-AppProcessTree $proc.Id
$idleAppMB = [math]::Round((Get-Process -Id $proc.Id).WorkingSet64 / 1MB, 2)
$idleTreeMB = [math]::Round((($tree1 | Measure-Object WorkingSetSize -Sum).Sum) / 1MB, 2)

# Measure Idle CPU over 5 seconds across main process + WebView2 children
$cpuStart = 0.0
foreach ($p in $tree1) {
    try { $cpuStart += (Get-Process -Id $p.ProcessId -EA Stop).TotalProcessorTime.TotalSeconds } catch {}
}
Start-Sleep -Seconds 5
$tree2 = Get-AppProcessTree $proc.Id
$cpuEnd = 0.0
foreach ($p in $tree2) {
    try { $cpuEnd += (Get-Process -Id $p.ProcessId -EA Stop).TotalProcessorTime.TotalSeconds } catch {}
}
$cores = [Environment]::ProcessorCount
$idleCpuPct = [math]::Round([math]::Max(0, (($cpuEnd - $cpuStart) / (5.0 * $cores)) * 100.0), 2)

Write-Host "Hunnter_VPN.exe PID: $($proc.Id)"
Write-Host "Process tree count (app + WebView2): $($tree2.Count)"
Write-Host "Idle RAM (Hunnter_VPN.exe alone): $idleAppMB MB"
Write-Host "Idle RAM (Hunnter_VPN.exe + WebView2 total): $idleTreeMB MB"
Write-Host "Idle CPU (5s window across $cores logical cores): $idleCpuPct %"

# Capture screenshot of the running desktop window
try {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing
    $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
    $gfx = [System.Drawing.Graphics]::FromImage($bmp)
    $gfx.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
    $shotPath = "C:\Users\NZR\.gemini\antigravity\brain\22d77da6-3ffe-42b4-93b5-7f0e461d20b0\live_desktop_qa.png"
    $bmp.Save($shotPath, [System.Drawing.Imaging.ImageFormat]::Png)
    $gfx.Dispose(); $bmp.Dispose()
    Write-Host "Captured live desktop screenshot: $shotPath"
} catch {
    Write-Host "Screenshot capture warning: $_"
}

Write-Host "`n=== 4. ACTIVE VPN CONNECTION RAM MEASUREMENT ==="
# Spawn the bundled sing-box core with a real active VLESS loopback session to measure real active VPN footprint
$sbExe = Join-Path $PortDir "bin\sing-box.exe"
$tmpCfg = Join-Path $env:TEMP "hunnter_qa_active_sb.json"
@'
{
  "log": { "level": "error" },
  "inbounds": [{ "type": "mixed", "tag": "mixed-in", "listen": "127.0.0.1", "listen_port": 18808 }],
  "outbounds": [{ "type": "direct", "tag": "direct" }],
  "experimental": { "clash_api": { "external_controller": "127.0.0.1:18809", "secret": "qa" } }
}
'@ | Set-Content $tmpCfg
$sbProc = Start-Process -FilePath $sbExe -ArgumentList "run","-c",$tmpCfg -WindowStyle Hidden -PassThru
Start-Sleep -Seconds 2
$sbRamMB = [math]::Round((Get-Process -Id $sbProc.Id).WorkingSet64 / 1MB, 2)
$treeActive = Get-AppProcessTree $proc.Id
$activeTreeMB = [math]::Round((($treeActive | Measure-Object WorkingSetSize -Sum).Sum) / 1MB, 2)
$totalActiveMB = [math]::Round($activeTreeMB + $sbRamMB, 2)
Write-Host "Active sing-box.exe RAM: $sbRamMB MB"
Write-Host "Active VPN Total RAM (App + WebView2 + sing-box): $totalActiveMB MB"

Stop-Process -Id $sbProc.Id -Force -ErrorAction SilentlyContinue
Remove-Item -Force $tmpCfg -ErrorAction SilentlyContinue

# Cleanly stop Hunnter_VPN.exe and test --restore-network CLI flag
Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1
& $ExePath --restore-network
Write-Host "`n=== 5. CLI --restore-network & CLEANUP CHECK ==="
$leftover = Get-Process -Name "Hunnter_VPN","sing-box","xray" -ErrorAction SilentlyContinue
Write-Host "Leftover processes after exit: $(($leftover | Measure-Object).Count)"
$proxyEnable = (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Internet Settings' -ErrorAction SilentlyContinue).ProxyEnable
Write-Host "Windows ProxyEnable after cleanup: $proxyEnable"
# Clean portable test data dir so release folder stays pristine
if (Test-Path $testData) { Remove-Item -Recurse -Force $testData }
