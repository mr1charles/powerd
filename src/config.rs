use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    /// CPU load % above which we consider the system "busy"
    pub busy_threshold: f32,
    /// CPU load % below which we consider the system "idle"
    pub idle_threshold: f32,
    /// Seconds between each poll of system state
    pub poll_interval_secs: u64,
    /// If true, always favor performance while plugged into AC
    pub performance_on_ac: bool,
    /// Battery percentage below which we force powersave regardless of load
    pub low_battery_cutoff: f32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            busy_threshold: 55.0,
            idle_threshold: 15.0,
            poll_interval_secs: 3,
            performance_on_ac: true,
            low_battery_cutoff: 15.0,
        }
    }
}

impl Config {
    pub fn load_or_default(path: &str) -> Config {
        if Path::new(path).exists() {
            match fs::read_to_string(path) {
                Ok(contents) => toml::from_str(&contents).unwrap_or_default(),
                Err(_) => Config::default(),
            }
        } else {
            Config::default()
        }
    }
}
