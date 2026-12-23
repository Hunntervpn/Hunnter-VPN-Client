pub mod manager;
pub mod rulesets;
pub mod singbox;
pub mod xray;

use std::path::PathBuf;

/// Locates bundled VPN core binaries (`sing-box.exe`, `xray.exe`, `wintun.dll`)
/// across installed, portable, and dev workspace paths.
pub fn resolve_bin_dir() -> PathBuf {
    // 1. Next to running executable in ./bin/ (installed & portable)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidates = [
                dir.join("bin"),
                dir.join("resources").join("bin"),
                // Dev mode: target/debug/ -> ../../resources/bin
                dir.join("..").join("..").join("resources").join("bin"),
                dir.join("..").join("..").join("..").join("resources").join("bin"),
            ];
            for c in candidates {
                if c.join("sing-box.exe").exists() {
                    return c;
                }
            }
        }
    }
    // 2. Fallback relative to CWD (cargo test / dev)
    let cwd_candidates = [
        PathBuf::from("resources").join("bin"),
        PathBuf::from("src-tauri").join("resources").join("bin"),
    ];
    for c in cwd_candidates {
        if c.join("sing-box.exe").exists() {
            return c;
        }
    }
    PathBuf::from("bin")
}

pub fn singbox_exe_path() -> PathBuf {
    resolve_bin_dir().join("sing-box.exe")
}

pub fn xray_exe_path() -> PathBuf {
    resolve_bin_dir().join("xray.exe")
}

pub fn wintun_dll_path() -> PathBuf {
    resolve_bin_dir().join("wintun.dll")
}

pub fn detect_core_version(exe: &PathBuf) -> (bool, String) {
    if !exe.exists() {
        return (false, "Not installed".to_string());
    }
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    match cmd.output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let first = text.lines().next().unwrap_or("Unknown").trim().to_string();
            (true, first)
        }
        Err(_) => (true, "Available".to_string()),
    }
}
