#![cfg(target_os = "macos")]

use std::fs;
use std::path::Path;
use std::process::Command;

use sysinfo::{Components, Disks, System};

use crate::sys::common::{clean_cpu_name, detect_terminal_from_env};
use crate::sys::{BatteryInfo, CpuInfo, DiskInfo, MemoryInfo, OsInfo, SwapInfo};

pub fn detect_os() -> OsInfo {
    let pretty = System::long_os_version()
        .or_else(System::name)
        .unwrap_or_else(|| "macOS".into());
    OsInfo {
        pretty_name: pretty,
        distro_id: "macos".into(),
        arch: std::env::consts::ARCH.to_string(),
    }
}

pub fn detect_user_and_host() -> (String, String) {
    let user = std::env::var("USER").unwrap_or_else(|_| "user".into());
    let host = System::host_name().unwrap_or_else(|| "mac".into());
    (user, host)
}

pub fn detect_host_model() -> Option<String> {
    let out = Command::new("sysctl").args(["-n", "hw.model"]).output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

pub fn detect_kernel() -> String {
    match System::kernel_version() {
        Some(v) if !v.is_empty() => format!("Darwin {}", v),
        _ => "Darwin".into(),
    }
}

pub fn detect_uptime_secs() -> u64 {
    System::uptime()
}

pub fn detect_packages() -> Option<String> {
    let mut counts: Vec<(usize, &'static str)> = Vec::new();
    for path in ["/opt/homebrew/Cellar", "/usr/local/Cellar"] {
        if let Ok(entries) = fs::read_dir(path) {
            let c = entries.flatten().count();
            if c > 0 {
                counts.push((c, "brew"));
                break;
            }
        }
    }
    for path in ["/opt/homebrew/Caskroom", "/usr/local/Caskroom"] {
        if let Ok(entries) = fs::read_dir(path) {
            let c = entries.flatten().count();
            if c > 0 {
                counts.push((c, "brew-cask"));
                break;
            }
        }
    }
    if counts.is_empty() {
        None
    } else {
        Some(
            counts
                .into_iter()
                .map(|(n, m)| format!("{} ({})", n, m))
                .collect::<Vec<_>>()
                .join(", "),
        )
    }
}

pub fn detect_shell() -> Option<String> {
    let sh = std::env::var("SHELL").ok()?;
    let name = Path::new(&sh).file_name().and_then(|s| s.to_str()).unwrap_or(&sh);
    Some(name.to_string())
}

pub fn detect_de() -> Option<String> {
    Some("Aqua".into())
}

pub fn detect_wm() -> Option<String> {
    Some("Quartz Compositor".into())
}

pub fn detect_terminal() -> Option<String> {
    detect_terminal_from_env()
}

pub fn detect_display() -> Option<String> {
    None
}

pub fn detect_cpu_from_sys(sys: &System) -> CpuInfo {
    let cpus = sys.cpus();
    let cores = cpus.len().max(1);
    let raw_name = cpus
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_else(|| "Apple Silicon / Intel".into());
    let freq_mhz = cpus.first().map(|c| c.frequency()).unwrap_or(0);
    CpuInfo {
        name: clean_cpu_name(&raw_name),
        cores,
        freq_ghz: if freq_mhz > 0 {
            Some(freq_mhz as f32 / 1000.0)
        } else {
            None
        },
        usage_percent: sys.global_cpu_usage(),
    }
}

pub fn detect_gpu() -> Vec<String> {
    if let Ok(out) = Command::new("system_profiler")
        .arg("SPDisplaysDataType")
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        let mut gpus = Vec::new();
        for line in text.lines() {
            if let Some(rest) = line.trim().strip_prefix("Chipset Model:") {
                let name = rest.trim().to_string();
                if !name.is_empty() && !gpus.contains(&name) {
                    gpus.push(name);
                }
            }
        }
        return gpus;
    }
    Vec::new()
}

pub fn detect_memory_and_swap(sys: &System) -> (MemoryInfo, SwapInfo) {
    (
        MemoryInfo {
            used: sys.used_memory(),
            total: sys.total_memory(),
        },
        SwapInfo {
            used: sys.used_swap(),
            total: sys.total_swap(),
        },
    )
}

pub fn detect_disk(mount: &str) -> Option<DiskInfo> {
    let disks = Disks::new_with_refreshed_list();
    let target = if mount.is_empty() { "/" } else { mount };
    let found = disks
        .iter()
        .find(|d| d.mount_point().to_string_lossy() == target)
        .or_else(|| disks.iter().next())?;
    let total = found.total_space();
    let avail = found.available_space();
    Some(DiskInfo {
        mount: found.mount_point().to_string_lossy().to_string(),
        used: total.saturating_sub(avail),
        total,
    })
}

pub fn detect_battery() -> Option<BatteryInfo> {
    None
}

pub fn detect_temperature_c() -> Option<f32> {
    let components = Components::new_with_refreshed_list();
    for comp in components.iter() {
        if let Some(t) = comp.temperature() {
            if t > 0.0 && t < 130.0 {
                return Some(t);
            }
        }
    }
    None
}

pub fn detect_loadavg() -> Option<String> {
    let la = System::load_average();
    Some(format!("{:.2}, {:.2}, {:.2}", la.one, la.five, la.fifteen))
}
