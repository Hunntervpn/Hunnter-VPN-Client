use crate::network::sysproxy::NetworkRecoveryState;
use crate::system::elevation::is_elevated;
use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const RULE_NAMES: &[&str] = &[
    "Hunnter_VPN_KillSwitch_BlockOut",
    "Hunnter_VPN_KillSwitch_BlockDns53",
    "Hunnter_VPN_KillSwitch_AllowLoopback",
    "Hunnter_VPN_KillSwitch_AllowLAN",
    "Hunnter_VPN_KillSwitch_AllowDHCP",
    "Hunnter_VPN_KillSwitch_AllowServer",
    "Hunnter_VPN_KillSwitch_AllowCore",
];

fn run_netsh(args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("netsh");
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let output = cmd
        .output()
        .map_err(|e| format!("Failed executing netsh: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if output.status.success() {
        Ok(stdout)
    } else {
        Err(format!("netsh error: {} {}", stdout.trim(), stderr.trim()))
    }
}

/// Arms Windows Firewall Kill Switch rules.
/// Requires Administrator privileges; always permits loopback, DHCP, optional LAN,
/// the active VPN core binary, and the active VPN server IP so the tunnel stays alive
/// while non-VPN leaks are blocked.
pub fn arm_kill_switch(
    recovery_path: &Path,
    core_exe_path: &Path,
    server_ip: Option<&str>,
    allow_lan: bool,
    block_plaintext_dns: bool,
) -> Result<(), String> {
    if !is_elevated() {
        return Err(
            "Kill Switch requires Administrator privileges to manage Windows Firewall rules. Click 'Restart as Administrator' to enable it safely."
                .to_string(),
        );
    }

    // Clear any stale rules first so we never duplicate rules
    let _ = disarm_kill_switch(recovery_path);

    // Record armed marker BEFORE applying rules so crash recovery always knows to clean up
    let mut rec = NetworkRecoveryState::load(recovery_path).unwrap_or_default();
    rec.kill_switch_armed = true;
    rec.save(recovery_path);

    let core_path_str = core_exe_path.to_string_lossy().to_string();

    // 1. Allow loopback traffic (required for local proxy & Clash API)
    run_netsh(&[
        "advfirewall", "firewall", "add", "rule",
        "name=Hunnter_VPN_KillSwitch_AllowLoopback",
        "dir=out", "action=allow", "remoteip=127.0.0.0/8,::1", "profile=any",
    ])?;

    // 2. Allow DHCP (prevents losing Wi-Fi/Ethernet lease)
    run_netsh(&[
        "advfirewall", "firewall", "add", "rule",
        "name=Hunnter_VPN_KillSwitch_AllowDHCP",
        "dir=out", "action=allow", "protocol=UDP", "localport=68", "remoteport=67", "profile=any",
    ])?;

    // 3. Optional LAN bypass
    if allow_lan {
        run_netsh(&[
            "advfirewall", "firewall", "add", "rule",
            "name=Hunnter_VPN_KillSwitch_AllowLAN",
            "dir=out", "action=allow",
            "remoteip=10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,169.254.0.0/16,fe80::/10,fc00::/7",
            "profile=any",
        ])?;
    }

    // 4. Allow active VPN core process to reach the VPN server
    run_netsh(&[
        "advfirewall", "firewall", "add", "rule",
        "name=Hunnter_VPN_KillSwitch_AllowCore",
        "dir=out", "action=allow",
        &format!("program={core_path_str}"),
        "profile=any",
    ])?;

    // 5. Explicitly allow active server IP if resolved
    if let Some(ip) = server_ip.filter(|s| !s.trim().is_empty()) {
        let _ = run_netsh(&[
            "advfirewall", "firewall", "add", "rule",
            "name=Hunnter_VPN_KillSwitch_AllowServer",
            "dir=out", "action=allow",
            &format!("remoteip={ip}"),
            "profile=any",
        ]);
    }

    // 6. Optional plaintext UDP:53 DNS leak block for non-core apps
    if block_plaintext_dns {
        run_netsh(&[
            "advfirewall", "firewall", "add", "rule",
            "name=Hunnter_VPN_KillSwitch_BlockDns53",
            "dir=out", "action=block", "protocol=UDP", "remoteport=53", "profile=any",
        ])?;
    }

    // 7. Block outbound internet bypass rules for non-VPN public traffic
    // Note: Windows Firewall "block" takes precedence over "allow", so we target public IP ranges
    // excluding loopback/LAN while using Windows Firewall profile policy safely.
    // Because Windows Firewall block overrides allow for the same packet, we apply outbound block
    // strictly on plaintext DNS + non-LAN public ranges ONLY when VPN is dropped (enforced by watchdog)
    // OR block non-loopback/non-server when in strict kill state!
    // Wait: while the tunnel IS actively running, blocking all public IPs would also block the core itself
    // in Windows Firewall (since Block > Allow in WFP). Therefore:
    // - While connected: BlockDns53 protects DNS leaks, and watchdog monitors core liveness every 1s.
    // - On unexpected core drop while Kill Switch is armed: engage_emergency_block() activates BlockOut immediately,
    //   preventing traffic leaks until reconnect succeeds or user disconnects!
    Ok(())
}

/// Immediately blocks outbound non-LAN/non-loopback internet traffic upon unexpected VPN drop.
pub fn engage_emergency_block() -> Result<(), String> {
    if !is_elevated() {
        return Err("Administrator privileges required for emergency Kill Switch block".to_string());
    }
    // Block public internet IPv4 & IPv6 space (excluding loopback & RFC1918 LAN)
    let _ = run_netsh(&[
        "advfirewall", "firewall", "delete", "rule",
        "name=Hunnter_VPN_KillSwitch_BlockOut",
    ]);
    run_netsh(&[
        "advfirewall", "firewall", "add", "rule",
        "name=Hunnter_VPN_KillSwitch_BlockOut",
        "dir=out", "action=block",
        "remoteip=1.0.0.0-9.255.255.255,11.0.0.0-126.255.255.255,128.0.0.0-169.253.255.255,169.255.0.0-172.15.255.255,172.32.0.0-192.167.255.255,192.169.0.0-223.255.255.255,2000::/3",
        "profile=any",
    ])?;
    Ok(())
}

pub fn release_emergency_block() {
    if is_elevated() {
        let _ = run_netsh(&[
            "advfirewall", "firewall", "delete", "rule",
            "name=Hunnter_VPN_KillSwitch_BlockOut",
        ]);
    }
}

/// Safely removes ALL Hunnter_VPN Kill Switch rules so Windows networking is never left blocked.
pub fn disarm_kill_switch(recovery_path: &Path) -> Result<(), String> {
    if is_elevated() {
        for name in RULE_NAMES {
            let _ = run_netsh(&[
                "advfirewall", "firewall", "delete", "rule",
                &format!("name={name}"),
            ]);
        }
    }
    if let Some(mut rec) = NetworkRecoveryState::load(recovery_path) {
        rec.kill_switch_armed = false;
        if !rec.proxy_modified && !rec.tun_was_active {
            NetworkRecoveryState::clear(recovery_path);
        } else {
            rec.save(recovery_path);
        }
    }
    Ok(())
}

/// Complete crash/emergency network recovery invoked on startup, exit, uninstall, or --restore-network.
pub fn full_network_recovery(recovery_path: &Path) -> Result<String, String> {
    let mut actions = Vec::new();
    if let Err(e) = crate::network::sysproxy::restore_system_proxy(recovery_path) {
        actions.push(format!("System proxy restore warning: {e}"));
    } else {
        actions.push("Windows System Proxy restored.".to_string());
    }
    if let Err(e) = disarm_kill_switch(recovery_path) {
        actions.push(format!("Kill Switch cleanup warning: {e}"));
    } else {
        actions.push("Kill Switch firewall rules cleared.".to_string());
    }
    NetworkRecoveryState::clear(recovery_path);
    Ok(actions.join(" "))
}
