mod applier;
mod config;
mod detector;
mod monitor;
mod policy;

use config::Config;
use detector::HardwareInfo;
use policy::PowerProfile;
use std::thread;
use std::time::Duration;

fn main() -> anyhow::Result<()> {
    let cfg = Config::load_or_default("/etc/powerd/config.toml");
    let hw = HardwareInfo::detect()?;

    println!(
        "powerd starting on {} ({} cores, battery: {}, EPP: {})",
        hw.cpu_model, hw.cpu_count, hw.has_battery, hw.epp_supported
    );

    let mut last_profile: Option<PowerProfile> = None;

    loop {
        match monitor::sample() {
            Ok(load) => {
                let profile = policy::decide_profile(&load, &cfg);

                // Only touch sysfs when the profile actually changes —
                // avoids needless writes every poll cycle.
                if last_profile != Some(profile) {
                    applier::apply_profile(profile, hw.cpu_count, hw.epp_supported);
                    println!(
                        "[powerd] cpu={:.0}% ac={} bat={:.0}% -> {:?}",
                        load.cpu_percent, load.on_ac, load.battery_percent, profile
                    );
                    last_profile = Some(profile);
                }
            }
            Err(e) => eprintln!("[powerd] sample error: {e}"),
        }

        thread::sleep(Duration::from_secs(cfg.poll_interval_secs));
    }
}
