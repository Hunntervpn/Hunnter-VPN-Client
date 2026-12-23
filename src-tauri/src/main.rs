#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Standalone CLI recovery mode used by the NSIS uninstaller and emergency shortcuts
    if args.iter().any(|a| a == "--restore-network") {
        let paths = hunnter_vpn_lib::storage::AppPaths::resolve();
        let _ = hunnter_vpn_lib::network::killswitch::full_network_recovery(&paths.recovery_file);
        return;
    }

    // Zero-UAC auto-elevation for permanent TUN Mode:
    // If launched normally and the pre-registered elevated task exists for this exe,
    // hand off silently to the elevated task and exit immediately.
    let skip_auto_elevate = args.iter().any(|a| a == "--no-elevate" || a == "--elevated-launch");
    if !skip_auto_elevate && !hunnter_vpn_lib::system::elevation::is_elevated() {
        if hunnter_vpn_lib::system::elevation::try_relaunch_via_elevated_task() {
            return;
        }
    }

    // When running elevated, silently ensure the zero-UAC launcher task stays registered
    // for this executable (so even Portable users get automatic TUN elevation after 1st admin run).
    if hunnter_vpn_lib::system::elevation::is_elevated() {
        std::thread::spawn(|| {
            hunnter_vpn_lib::system::elevation::ensure_elevated_launcher_task();
        });
    }

    hunnter_vpn_lib::run();
}
