use anyhow::Result;
use std::fs;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct SystemLoad {
    pub cpu_percent: f32,
    pub on_ac: bool,
    pub battery_percent: f32,
}

/// Reads /proc/stat twice with a short delay to compute instantaneous CPU usage.
pub fn sample_cpu_percent() -> Result<f32> {
    let first = read_cpu_times()?;
    thread::sleep(Duration::from_millis(200));
    let second = read_cpu_times()?;

    let idle_delta = second.idle - first.idle;
    let total_delta = second.total - first.total;

    if total_delta == 0 {
        return Ok(0.0);
    }
    let usage = 1.0 - (idle_delta as f32 / total_delta as f32);
    Ok((usage * 100.0).clamp(0.0, 100.0))
}

struct CpuTimes {
    idle: u64,
    total: u64,
}

fn read_cpu_times() -> Result<CpuTimes> {
    let contents = fs::read_to_string("/proc/stat")?;
    let first_line = contents.lines().next().unwrap_or("");
    let values: Vec<u64> = first_line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse::<u64>().ok())
        .collect();

    // user, nice, system, idle, iowait, irq, softirq, steal
    let idle = values.get(3).copied().unwrap_or(0) + values.get(4).copied().unwrap_or(0);
    let total: u64 = values.iter().sum();

    Ok(CpuTimes { idle, total })
}

pub fn is_on_ac() -> bool {
    // Most laptops expose AC0 or ADP1
    for name in ["AC0", "AC", "ADP1", "ACAD"] {
        let path = format!("/sys/class/power_supply/{}/online", name);
        if let Ok(v) = fs::read_to_string(&path) {
            return v.trim() == "1";
        }
    }
    true // assume plugged in if we can't tell (safer default)
}

pub fn battery_percent() -> f32 {
    for name in ["BAT0", "BAT1"] {
        let path = format!("/sys/class/power_supply/{}/capacity", name);
        if let Ok(v) = fs::read_to_string(&path) {
            if let Ok(pct) = v.trim().parse::<f32>() {
                return pct;
            }
        }
    }
    100.0
}

pub fn sample() -> Result<SystemLoad> {
    Ok(SystemLoad {
        cpu_percent: sample_cpu_percent()?,
        on_ac: is_on_ac(),
        battery_percent: battery_percent(),
    })
}
