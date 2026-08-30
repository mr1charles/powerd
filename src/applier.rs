use crate::policy::PowerProfile;
use std::fs;

/// Writes the governor + EPP for every CPU core. Requires root (run as a
/// systemd service, see powerd.service).
pub fn apply_profile(profile: PowerProfile, cpu_count: usize, epp_supported: bool) {
    for cpu in 0..cpu_count {
        let governor_path = format!(
            "/sys/devices/system/cpu/cpu{}/cpufreq/scaling_governor",
            cpu
        );
        let _ = fs::write(&governor_path, profile.governor());

        if epp_supported {
            let epp_path = format!(
                "/sys/devices/system/cpu/cpu{}/cpufreq/energy_performance_preference",
                cpu
            );
            let _ = fs::write(&epp_path, profile.epp());
        }
    }
}
