<#
.SYNOPSIS
Sets up a zero-admin portable Windows MSVC linker & resource compiler toolchain
in %LOCALAPPDATA%\hunnter-build-tools using xwin + rust-lld + Zig 0.14.0.
Only needed on machines without Visual Studio C++ Build Tools installed.
#>
$ErrorActionPreference = 'Stop'

$toolsDir = "$env:LOCALAPPDATA\hunnter-build-tools"
$binDir   = "$toolsDir\bin"
$dlDir    = "$toolsDir\downloads"
$shimSrc  = "$toolsDir\shims"
New-Item -ItemType Directory -Force -Path $toolsDir, $binDir, $dlDir, $shimSrc | Out-Null

# 1. Download xwin and extract Microsoft CRT + Windows SDK libs
if (-not (Test-Path "$toolsDir\xwin\xwin.exe")) {
    Write-Host "[1/4] Downloading xwin..."
    curl.exe -fSL --retry 3 "https://github.com/Jake-Shadle/xwin/releases/download/0.10.0/xwin-0.10.0-x86_64-pc-windows-msvc.tar.gz" -o "$dlDir\xwin.tar.gz"
    New-Item -ItemType Directory -Force -Path "$toolsDir\xwin" | Out-Null
    tar.exe -xzf "$dlDir\xwin.tar.gz" -C "$toolsDir\xwin" --strip-components=1
}
if (-not (Test-Path "$toolsDir\xwin-sdk\sdk\lib\um\x86_64\kernel32.lib")) {
    Write-Host "[2/4] Downloading Microsoft CRT & Windows SDK libraries via xwin..."
    & "$toolsDir\xwin\xwin.exe" --accept-license --arch x86_64 --cache-dir "$toolsDir\xwin-cache" splat --output "$toolsDir\xwin-sdk" --disable-symlinks --copy
}

# 2. Download Zig 0.14.0 portable (for rc / cc / c++)
if (-not (Test-Path "$toolsDir\zig\zig.exe")) {
    Write-Host "[3/4] Downloading Zig 0.14.0 portable..."
    curl.exe -fSL --retry 3 "https://ziglang.org/download/0.14.0/zig-windows-x86_64-0.14.0.zip" -o "$dlDir\zig.zip"
    New-Item -ItemType Directory -Force -Path "$toolsDir\zig_ext" | Out-Null
    Expand-Archive -Force "$dlDir\zig.zip" "$toolsDir\zig_ext"
    $z = Get-ChildItem "$toolsDir\zig_ext" -Directory | Select-Object -First 1
    Move-Item $z.FullName "$toolsDir\zig"
}

# 3. Compile native shims (lld-link, link, lib, rc, clang, clang++)
Write-Host "[4/4] Building native toolchain shims..."
$sysroot = (rustc --print sysroot).Trim()
$rustLld = Join-Path $sysroot "lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe"
Copy-Item -Force $rustLld "$binDir\lld-link.exe"

$crt    = "$toolsDir\xwin-sdk\crt\lib\x86_64"
$ucrt   = "$toolsDir\xwin-sdk\sdk\lib\ucrt\x86_64"
$um     = "$toolsDir\xwin-sdk\sdk\lib\um\x86_64"
$zigExe = "$toolsDir\zig\zig.exe"
$lldExe = "$binDir\lld-link.exe"

@"
use std::process::{Command, exit};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let st = Command::new(r"$lldExe").arg(r"/LIBPATH:$crt").arg(r"/LIBPATH:$ucrt").arg(r"/LIBPATH:$um").args(&args).status().unwrap();
    exit(st.code().unwrap_or(1));
}
"@ | Set-Content "$shimSrc\link.rs"
rustc "$shimSrc\link.rs" -O -o "$binDir\link.exe" -C "linker=$lldExe" -L "native=$crt" -L "native=$ucrt" -L "native=$um"

@"
use std::process::{Command, exit};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let st = Command::new(r"$lldExe").arg("/lib").args(&args).status().unwrap();
    exit(st.code().unwrap_or(1));
}
"@ | Set-Content "$shimSrc\lib.rs"
rustc "$shimSrc\lib.rs" -O -o "$binDir\lib.exe" -C "linker=$lldExe" -L "native=$crt" -L "native=$ucrt" -L "native=$um"

@"
use std::process::{Command, exit};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let st = Command::new(r"$zigExe").arg("rc").args(&args).status().unwrap();
    exit(st.code().unwrap_or(1));
}
"@ | Set-Content "$shimSrc\rc.rs"
rustc "$shimSrc\rc.rs" -O -o "$binDir\rc.exe" -C "linker=$lldExe" -L "native=$crt" -L "native=$ucrt" -L "native=$um"

foreach ($pair in @(@("clang","zig_cc","cc",""), @("clang++","zig_cxx","c++",', "-fno-exceptions", "-fno-rtti"'))) {
@"
use std::process::{Command, exit};
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut filtered = Vec::new();
    let mut skip = false;
    for a in raw {
        if skip { skip = false; continue; }
        if a == "--target" || a == "-target" { skip = true; continue; }
        if a.starts_with("--target=") || a.starts_with("-target=") { continue; }
        filtered.push(a);
    }
    let st = Command::new(r"$zigExe").args(["$($pair[2])", "-target", "x86_64-windows-gnu", "-fno-sanitize=undefined", "-fno-stack-protector"$($pair[3])]).args(&filtered).status().unwrap();
    exit(st.code().unwrap_or(1));
}
"@ | Set-Content "$shimSrc\$($pair[1]).rs"
    rustc "$shimSrc\$($pair[1]).rs" --crate-name $($pair[1]) -O -o "$binDir\$($pair[0]).exe" -C "linker=$lldExe" -L "native=$crt" -L "native=$ucrt" -L "native=$um"
}

Write-Host "Portable MSVC build toolchain ready at $toolsDir"
