use crate::config::Config;
use crate::monitor::SystemLoad;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerProfile {
    PowerSave,
    Balanced,
    Performance,
}

impl PowerProfile {
    pub fn governor(&self) -> &'static str {
        match self {
            PowerProfile::PowerSave => "powersave",
            PowerProfile::Balanced => "powersave", // schedutil-based, EPP does the real work
            PowerProfile::Performance => "performance",
        }
    }

    pub fn epp(&self) -> &'static str {
        match self {
            PowerProfile::PowerSave => "power",
            PowerProfile::Balanced => "balance_performance",
            PowerProfile::Performance => "performance",
        }
    }
}

/// Core decision logic: given current load and config, pick a profile.
/// Priority order: low battery safety cutoff > AC-plugged preference > load-based.
pub fn decide_profile(load: &SystemLoad, cfg: &Config) -> PowerProfile {
    // Safety first: protect battery life when it's critically low.
    if !load.on_ac && load.battery_percent <= cfg.low_battery_cutoff {
        return PowerProfile::PowerSave;
    }

    // On AC with the "always favor performance" setting, only drop to
    // balanced when truly idle so fans/heat aren't maxed for no reason.
    if load.on_ac && cfg.performance_on_ac {
        return if load.cpu_percent < cfg.idle_threshold {
            PowerProfile::Balanced
        } else {
            PowerProfile::Performance
        };
    }

    // Battery-based, load-driven decision.
    if load.cpu_percent >= cfg.busy_threshold {
        PowerProfile::Performance
    } else if load.cpu_percent <= cfg.idle_threshold {
        PowerProfile::PowerSave
    } else {
        PowerProfile::Balanced
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config {
            busy_threshold: 55.0,
            idle_threshold: 15.0,
            poll_interval_secs: 3,
            performance_on_ac: true,
            low_battery_cutoff: 15.0,
        }
    }

    #[test]
    fn low_battery_forces_powersave() {
        let load = SystemLoad { cpu_percent: 90.0, on_ac: false, battery_percent: 5.0 };
        assert_eq!(decide_profile(&load, &cfg()), PowerProfile::PowerSave);
    }

    #[test]
    fn busy_on_battery_goes_performance() {
        let load = SystemLoad { cpu_percent: 80.0, on_ac: false, battery_percent: 60.0 };
        assert_eq!(decide_profile(&load, &cfg()), PowerProfile::Performance);
    }

    #[test]
    fn idle_on_ac_goes_balanced_not_full_performance() {
        let load = SystemLoad { cpu_percent: 5.0, on_ac: true, battery_percent: 90.0 };
        assert_eq!(decide_profile(&load, &cfg()), PowerProfile::Balanced);
    }
}
