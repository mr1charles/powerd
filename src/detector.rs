use anyhow::Result;
use std::fs;

#[derive(Debug)]
pub struct HardwareInfo {
    pub cpu_model: String,
    pub cpu_count: usize,
    pub has_battery: bool,
    pub epp_supported: bool,
    pub gpu_vendor: Option<String>,
}

impl HardwareInfo {
    pub fn detect() -> Result<Self> {
        let cpu_model = detect_cpu_model()?;
        let cpu_count = num_cpus();
        let has_battery = std::path::Path::new("/sys/class/power_supply/BAT0").exists()
            || std::path::Path::new("/sys/class/power_supply/BAT1").exists();
        let epp_supported = std::path::Path::new(
            "/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference",
        )
        .exists();
        let gpu_vendor = detect_gpu_vendor();

        Ok(HardwareInfo {
            cpu_model,
            cpu_count,
            has_battery,
            epp_supported,
            gpu_vendor,
        })
    }
}

fn detect_cpu_model() -> Result<String> {
    let contents = fs::read_to_string("/proc/cpuinfo")?;
    for line in contents.lines() {
        if line.starts_with("model name") {
            if let Some(val) = line.split(':').nth(1) {
                return Ok(val.trim().to_string());
            }
        }
    }
    Ok("Unknown CPU".to_string())
}

fn num_cpus() -> usize {
    fs::read_to_string("/proc/cpuinfo")
        .map(|s| s.lines().filter(|l| l.starts_with("processor")).count())
        .unwrap_or(1)
        .max(1)
}

fn detect_gpu_vendor() -> Option<String> {
    let output = std::process::Command::new("lspci").output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        let lower = line.to_lowercase();
        if lower.contains("vga") || lower.contains("3d controller") {
            if lower.contains("nvidia") {
                return Some("nvidia".to_string());
            } else if lower.contains("amd") || lower.contains("ati") {
                return Some("amd".to_string());
            } else if lower.contains("intel") {
                return Some("intel".to_string());
            }
        }
    }
    None
}
