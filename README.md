# powerd

An adaptive power/performance daemon for CachyOS (and other Arch-based) laptops.

It watches your CPU load and AC/battery state, then automatically switches
between power profiles so you get full performance when you need it and
maximum battery savings when you don't — no manual switching required.

## How it works

1. **Detector** (`src/detector.rs`) — runs once at startup, reads
   `/proc/cpuinfo`, checks for a battery, checks whether your CPU supports
   Energy Performance Preference (EPP), and detects your GPU vendor via
   `lspci`.
2. **Monitor** (`src/monitor.rs`) — every few seconds, samples CPU usage
   (via `/proc/stat` deltas), whether you're on AC, and battery percentage.
3. **Policy** (`src/policy.rs`) — pure decision logic: given the current
   load, pick `PowerSave`, `Balanced`, or `Performance`. Includes a safety
   rule that forces powersave below a configurable battery threshold.
4. **Applier** (`src/applier.rs`) — writes the chosen governor and EPP value
   to every core's `cpufreq` sysfs files.

The main loop only writes to sysfs when the profile actually changes, so it
isn't hammering the filesystem every poll cycle.

## Build

```bash
cargo build --release
```

## Run manually (for testing)

```bash
sudo ./target/release/powerd
```

## Install as a systemd service

```bash
sudo install -Dm755 target/release/powerd /usr/bin/powerd
sudo install -Dm644 powerd.service /usr/lib/systemd/system/powerd.service
sudo install -Dm644 config.toml /etc/powerd/config.toml
sudo systemctl enable --now powerd
```

## Package for CachyOS/Arch

A `PKGBUILD` is included. From this directory:

```bash
makepkg -si
```

## Configuration

Edit `/etc/powerd/config.toml`:

| Key | Meaning |
|---|---|
| `busy_threshold` | CPU % above which the system is "busy" |
| `idle_threshold` | CPU % below which the system is "idle" |
| `poll_interval_secs` | How often to check load |
| `performance_on_ac` | Favor performance whenever plugged in |
| `low_battery_cutoff` | Force powersave below this battery % |

## Roadmap / ideas for v2

- Per-app profile overrides (e.g. always performance when a game or compiler is running)
- GPU power limit control for NVIDIA/AMD discrete GPUs
- A small tray icon (GTK or egui) showing current profile
- Screen brightness + USB autosuspend tuning as part of the powersave profile
- `power-profiles-daemon` D-Bus integration as an alternative backend

## License

MIT
