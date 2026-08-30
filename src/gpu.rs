use crate::policy::PowerProfile;
use std::fs;
use std::process::Command;

/// Applies a GPU power limit matching the current CPU power profile.
/// Only acts when a supported discrete GPU vendor was detected — safe
/// no-op on integrated-only laptops.
pub fn apply_gpu_profile(profile: PowerProfile, gpu_vendor: Option<&str>) {
    match gpu_vendor {
        Some("nvidia") => apply_nvidia(profile),
        Some("amd") => apply_amd(profile),
        _ => {} // integrated Intel or unknown — nothing to do
    }
}

fn apply_nvidia(profile: PowerProfile) {
    // nvidia-smi -pl <watts> sets a power limit within the card's
    // min/max range. We query the range once per call rather than
    // hardcoding wattages, since it varies by GPU model.
    let query = Command::new("nvidia-smi")
        .args(["--query-gpu=power.min_limit,power.max_limit", "--format=csv,noheader,nounits"])
        .output();

    let Ok(output) = query else { return }; // nvidia-smi not present, skip
    let text = String::from_utf8_lossy(&output.stdout);
    let Some(line) = text.lines().next() else { return };
    let parts: Vec<f32> = line.split(',').filter_map(|s| s.trim().parse().ok()).collect();
    let (Some(&min), Some(&max)) = (parts.first(), parts.get(1)) else { return };

    let target = match profile {
        PowerProfile::PowerSave => min,
        PowerProfile::Balanced => min + (max - min) * 0.5,
        PowerProfile::Performance => max,
    };

    let result = Command::new("nvidia-smi")
        .args(["-pl", &format!("{target:.0}")])
        .output();

    if let Err(e) = result {
        eprintln!("[powerd] failed to set nvidia power limit: {e}");
    }
}

fn apply_amd(profile: PowerProfile) {
    // AMD GPUs expose a power_dpm_force_performance_level sysfs knob.
    // Common values: "low", "auto", "high".
    let level = match profile {
        PowerProfile::PowerSave => "low",
        PowerProfile::Balanced => "auto",
        PowerProfile::Performance => "high",
    };

    // card0 is the typical primary GPU path; multi-GPU systems would
    // need to enumerate /sys/class/drm/card*/device/ instead.
    let path = "/sys/class/drm/card0/device/power_dpm_force_performance_level";
    if let Err(e) = fs::write(path, level) {
        eprintln!("[powerd] failed to write {path}: {e}");
    }
}
