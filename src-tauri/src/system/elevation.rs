#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub const ELEVATED_TASK_NAME: &str = "Hunnter_VPN_Elevated";

#[cfg(windows)]
pub fn is_elevated() -> bool {
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut _ as *mut core::ffi::c_void,
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

#[cfg(not(windows))]
pub fn is_elevated() -> bool {
    false
}

/// Registers (or refreshes) a per-machine Windows Scheduled Task with RunLevel=Highest
/// pointing to the current Hunnter_VPN executable. Once registered (automatically by Setup.exe
/// or on the first elevated launch), every future normal launch starts elevated with ZERO UAC
/// prompts so Wintun TUN Mode and Kill Switch are always ready immediately.
#[cfg(windows)]
pub fn ensure_elevated_launcher_task() {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    if !is_elevated() {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let work_dir = exe
        .parent()
        .map(|p| p.to_string_lossy().replace('\'', "''"))
        .unwrap_or_else(|| ".".to_string());

    let ps_script = format!(
        "$ErrorActionPreference='SilentlyContinue'; \
         $action = New-ScheduledTaskAction -Execute '{exe_str}' -Argument '--elevated-launch' -WorkingDirectory '{work_dir}'; \
         $principal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Highest; \
         $settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit (New-TimeSpan -Seconds 0) -MultipleInstances IgnoreNew; \
         Register-ScheduledTask -TaskName '{ELEVATED_TASK_NAME}' -Action $action -Principal $principal -Settings $settings -Force | Out-Null"
    );

    let _ = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &ps_script])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

#[cfg(not(windows))]
pub fn ensure_elevated_launcher_task() {}

/// Attempts to silently relaunch Hunnter_VPN via the pre-registered elevated Scheduled Task
/// (zero UAC dialog). Only triggers if the registered task points to THIS exact executable.
#[cfg(windows)]
pub fn try_relaunch_via_elevated_task() -> bool {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    if is_elevated() {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let current_exe_lower = exe.to_string_lossy().to_lowercase();

    // Verify task exists and points to this exact exe (avoids launching a different install)
    let query = Command::new("schtasks")
        .args(["/Query", "/TN", ELEVATED_TASK_NAME, "/FO", "LIST", "/V"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = query else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let stdout = String::from_utf8_lossy(&out.stdout).to_lowercase();
    if !stdout.contains(&current_exe_lower) {
        return false;
    }

    // Trigger the elevated task silently (no UAC prompt!)
    let run = Command::new("schtasks")
        .args(["/Run", "/TN", ELEVATED_TASK_NAME])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status();

    matches!(run, Ok(st) if st.success())
}

#[cfg(not(windows))]
pub fn try_relaunch_via_elevated_task() -> bool {
    false
}

#[cfg(windows)]
pub fn restart_as_administrator(extra_args: &str) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    let exe = std::env::current_exe().map_err(|e| format!("Cannot resolve current exe: {e}"))?;
    let exe_str = exe.to_string_lossy().to_string();
    let verb = to_wide("runas");
    let file = to_wide(&exe_str);
    let params = to_wide(extra_args);
    let dir = exe
        .parent()
        .map(|p| to_wide(&p.to_string_lossy()))
        .unwrap_or_else(|| to_wide("."));

    let res = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            if extra_args.is_empty() {
                std::ptr::null()
            } else {
                params.as_ptr()
            },
            dir.as_ptr(),
            SW_SHOWNORMAL,
        )
    };
    if (res as isize) <= 32 {
        return Err("UAC elevation was cancelled or denied by Windows".to_string());
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn restart_as_administrator(_extra_args: &str) -> Result<(), String> {
    Err("UAC elevation is only supported on Windows".to_string())
}
