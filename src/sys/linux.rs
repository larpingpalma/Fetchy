#![cfg(target_os = "linux")]

use std::collections::HashSet;
use std::ffi::CString;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::sys::common::{clean_cpu_name, detect_terminal_from_env, normalize_distro_id};
use crate::sys::{BatteryInfo, CpuInfo, DiskInfo, MemoryInfo, OsInfo, SwapInfo};

pub fn detect_os() -> OsInfo {
    let mut name = String::from("Linux");
    let mut distro_id = String::from("linux");

    if let Ok(content) = fs::read_to_string("/etc/os-release")
        .or_else(|_| fs::read_to_string("/usr/lib/os-release"))
    {
        let mut pretty = None;
        let mut raw_name = None;
        let mut id = None;
        for line in content.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim().trim_matches('"').trim_matches('\'').to_string();
                match k.trim() {
                    "PRETTY_NAME" if !v.is_empty() => pretty = Some(v),
                    "NAME" if !v.is_empty() => raw_name = Some(v),
                    "ID" if !v.is_empty() => id = Some(v),
                    _ => {}
                }
            }
        }
        if let Some(p) = pretty.or(raw_name) {
            name = p;
        }
        if let Some(i) = id {
            distro_id = normalize_distro_id(&i);
        } else {
            distro_id = normalize_distro_id(&name);
        }
    }

    let arch = std::env::consts::ARCH.to_string();
    OsInfo {
        pretty_name: name,
        distro_id,
        arch,
    }
}

pub fn detect_user_and_host() -> (String, String) {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "user".into());

    let host = fs::read_to_string("/proc/sys/kernel/hostname")
        .or_else(|_| fs::read_to_string("/etc/hostname"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|_| "linux".into());

    (user, host)
}

pub fn detect_host_model() -> Option<String> {
    let read_dmi = |file: &str| -> Option<String> {
        let path = format!("/sys/devices/virtual/dmi/id/{}", file);
        let s = fs::read_to_string(path).ok()?.trim().to_string();
        let lower = s.to_ascii_lowercase();
        if s.is_empty()
            || lower.contains("to be filled")
            || lower.contains("default string")
            || lower == "none"
            || lower == "not specified"
            || lower == "system product name"
            || lower == "system version"
        {
            None
        } else {
            Some(s)
        }
    };

    let vendor = read_dmi("sys_vendor");
    let product = read_dmi("product_name");
    let version = read_dmi("product_version");

    let mut parts = Vec::new();
    if let Some(v) = vendor {
        parts.push(v);
    }
    if let Some(p) = product {
        if !parts
            .first()
            .is_some_and(|v| p.to_ascii_lowercase().starts_with(&v.to_ascii_lowercase()))
        {
            parts.push(p);
        } else {
            parts.clear();
            parts.push(p);
        }
    }
    if let Some(ver) = version {
        if !parts.iter().any(|x| x.contains(&ver)) {
            parts.push(ver);
        }
    }
    if parts.is_empty() {
        // ARM / SBC fallback (Raspberry Pi, etc.)
        if let Ok(model) = fs::read_to_string("/proc/device-tree/model") {
            let trimmed = model.trim_end_matches('\0').trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
        None
    } else {
        Some(parts.join(" "))
    }
}

pub fn detect_kernel() -> String {
    let release = fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    format!("Linux {}", release)
}

pub fn detect_uptime_secs() -> u64 {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .map(|f| f as u64)
        .unwrap_or(0)
}

/// Instant zero-subprocess package DB counter across all major Linux package managers
pub fn detect_packages() -> Option<String> {
    let mut counts: Vec<(usize, &'static str)> = Vec::new();

    // pacman (Arch, CachyOS, EndeavourOS, Manjaro)
    if let Ok(entries) = fs::read_dir("/var/lib/pacman/local") {
        let c = entries
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .count();
        if c > 0 {
            counts.push((c, "pacman"));
        }
    }

    // dpkg (Debian, Ubuntu, Mint, Pop!_OS, Kali)
    if let Ok(bytes) = fs::read("/var/lib/dpkg/status") {
        let needle = b"Status: install ok installed";
        let c = bytes
            .windows(needle.len())
            .filter(|w| *w == needle)
            .count();
        if c > 0 {
            counts.push((c, "dpkg"));
        }
    }

    // apk (Alpine)
    if let Ok(content) = fs::read_to_string("/lib/apk/db/installed") {
        let c = content.split("\n\n").filter(|s| !s.trim().is_empty()).count();
        if c > 0 {
            counts.push((c, "apk"));
        }
    }

    // emerge / portage (Gentoo)
    if let Ok(cats) = fs::read_dir("/var/db/pkg") {
        let mut c = 0usize;
        for cat in cats.flatten() {
            if let Ok(pkgs) = fs::read_dir(cat.path()) {
                c += pkgs.flatten().count();
            }
        }
        if c > 0 {
            counts.push((c, "emerge"));
        }
    }

    // xbps (Void)
    if let Ok(content) = fs::read_to_string("/var/db/xbps/pkgdb-0.38.plist") {
        let c = content.matches("<string>installed</string>").count();
        if c > 0 {
            counts.push((c, "xbps"));
        }
    }

    // rpm (Fedora, openSUSE, RHEL) - only check if sqlite/bdb dir exists and dpkg/pacman weren't primary
    if Path::new("/var/lib/rpm").exists() && counts.is_empty() {
        if let Ok(out) = Command::new("rpm").args(["-qa", "--qf", ".\n"]).output() {
            let c = out.stdout.iter().filter(|&&b| b == b'\n').count();
            if c > 0 {
                counts.push((c, "rpm"));
            }
        }
    }

    // nix
    if Path::new("/run/current-system/sw").exists() {
        if let Ok(entries) = fs::read_dir("/run/current-system/sw/bin") {
            let c = entries.count();
            if c > 0 {
                counts.push((c, "nix-system"));
            }
        }
    }

    // flatpak
    let mut flatpaks = 0usize;
    if let Ok(entries) = fs::read_dir("/var/lib/flatpak/app") {
        flatpaks += entries.count();
    }
    if let Some(home) = dirs::home_dir() {
        if let Ok(entries) = fs::read_dir(home.join(".local/share/flatpak/app")) {
            flatpaks += entries.count();
        }
    }
    if flatpaks > 0 {
        counts.push((flatpaks, "flatpak"));
    }

    // snap
    if let Ok(entries) = fs::read_dir("/snap") {
        let c = entries
            .flatten()
            .filter(|e| {
                let n = e.file_name();
                let s = n.to_string_lossy();
                s != "bin" && s != "README" && e.file_type().map(|t| t.is_dir()).unwrap_or(false)
            })
            .count();
        if c > 0 {
            counts.push((c, "snap"));
        }
    }

    if counts.is_empty() {
        None
    } else {
        Some(
            counts
                .into_iter()
                .map(|(n, mgr)| format!("{} ({})", n, mgr))
                .collect::<Vec<_>>()
                .join(", "),
        )
    }
}

pub fn detect_shell() -> Option<String> {
    // Walk parent process chain via /proc/<pid>/stat first so switching shells (e.g. bash -> fish/zsh) is accurate
    let mut pid = std::process::id();
    for _ in 0..8 {
        let Ok(stat) = fs::read_to_string(format!("/proc/{}/stat", pid)) else {
            break;
        };
        let Some(rparen) = stat.rfind(')') else {
            break;
        };
        let Some(after) = stat.get(rparen + 2..) else {
            break;
        };
        let mut fields = after.split_whitespace();
        let _state = fields.next();
        let Some(ppid) = fields.next().and_then(|s| s.parse::<u32>().ok()) else {
            break;
        };
        if ppid <= 1 {
            break;
        }
        if let Ok(comm) = fs::read_to_string(format!("/proc/{}/comm", ppid)) {
            let name = comm.trim().trim_start_matches('-');
            let lower = name.to_ascii_lowercase();
            if [
                "bash", "zsh", "fish", "sh", "dash", "ash", "ksh", "mksh", "tcsh", "csh",
                "nu", "nushell", "elvish", "xonsh", "pwsh", "ion", "oil", "osh",
            ]
            .contains(&lower.as_str())
            {
                return Some(name.to_string());
            }
        }
        pid = ppid;
    }

    let shell_path = std::env::var("SHELL").ok()?;
    let name = Path::new(&shell_path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&shell_path);
    Some(name.to_string())
}

pub fn detect_de() -> Option<String> {
    for key in ["XDG_CURRENT_DESKTOP", "DESKTOP_SESSION"] {
        if let Ok(val) = std::env::var(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

pub fn detect_wm() -> Option<String> {
    let session = std::env::var("XDG_SESSION_TYPE").ok().map(|s| s.trim().to_string());
    let wm = if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        Some("Hyprland".to_string())
    } else if std::env::var_os("SWAYSOCK").is_some() {
        Some("Sway".to_string())
    } else if std::env::var_os("I3SOCK").is_some() {
        Some("i3".to_string())
    } else if std::env::var_os("NIRI_SOCKET").is_some() {
        Some("Niri".to_string())
    } else if let Ok(de) = std::env::var("XDG_CURRENT_DESKTOP") {
        let lower = de.to_ascii_lowercase();
        if lower.contains("kde") || lower.contains("plasma") {
            Some("KWin".to_string())
        } else if lower.contains("gnome") {
            Some("Mutter".to_string())
        } else if lower.contains("xfce") {
            Some("Xfwm4".to_string())
        } else if lower.contains("cinnamon") {
            Some("Muffin".to_string())
        } else if !de.trim().is_empty() {
            Some(de.trim().to_string())
        } else {
            None
        }
    } else {
        None
    };

    match (wm, session) {
        (Some(w), Some(s)) if !s.is_empty() => Some(format!("{} ({})", w, s)),
        (Some(w), _) => Some(w),
        (None, Some(s)) if !s.is_empty() => Some(s),
        _ => None,
    }
}

pub fn detect_terminal() -> Option<String> {
    if let Some(t) = detect_terminal_from_env() {
        return Some(t);
    }
    // Walk /proc/<pid>/stat upwards to find terminal emulator process name
    let mut pid = std::process::id();
    for _ in 0..8 {
        let stat = fs::read_to_string(format!("/proc/{}/stat", pid)).ok()?;
        let rparen = stat.rfind(')')?;
        let after = stat.get(rparen + 2..)?;
        let mut fields = after.split_whitespace();
        let _state = fields.next()?;
        let ppid: u32 = fields.next()?.parse().ok()?;
        if ppid <= 1 {
            break;
        }
        if let Ok(comm) = fs::read_to_string(format!("/proc/{}/comm", ppid)) {
            let name = comm.trim();
            let lower = name.to_ascii_lowercase();
            if ![
                "bash", "zsh", "fish", "sh", "dash", "nu", "pwsh", "elvish", "xonsh", "sudo",
                "su", "login", "sshd", "fetchy",
            ]
            .contains(&lower.as_str())
                && !name.is_empty()
            {
                return Some(name.to_string());
            }
        }
        pid = ppid;
    }
    None
}

pub fn detect_display() -> Option<String> {
    let mut modes: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let path = entry.path();
            let status_path = path.join("status");
            if let Ok(status) = fs::read_to_string(status_path) {
                if status.trim() == "connected" {
                    if let Ok(m) = fs::read_to_string(path.join("modes")) {
                        if let Some(first) = m.lines().next() {
                            let first = first.trim().to_string();
                            if !first.is_empty() && !modes.contains(&first) {
                                modes.push(first);
                            }
                        }
                    }
                }
            }
        }
    }
    if modes.is_empty() {
        None
    } else {
        Some(modes.join(", "))
    }
}

/// Raw Linux CPU time counters (total, idle) from /proc/stat for non-blocking live CPU%
pub fn read_cpu_stat() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/stat").ok()?;
    let first = content.lines().next()?;
    let nums: Vec<u64> = first
        .split_whitespace()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    if nums.len() < 4 {
        return None;
    }
    let idle = nums[3] + nums.get(4).copied().unwrap_or(0);
    let total: u64 = nums.iter().sum();
    Some((total, idle))
}

pub fn detect_cpu_static() -> CpuInfo {
    let mut name = String::from("Unknown CPU");
    let mut cores = 0usize;
    let mut max_mhz = 0.0f32;

    if let Ok(content) = fs::read_to_string("/proc/cpuinfo") {
        for line in content.lines() {
            if let Some((k, v)) = line.split_once(':') {
                let k = k.trim();
                let v = v.trim();
                match k {
                    "model name" | "Hardware" | "Processor" if name == "Unknown CPU" => {
                        name = clean_cpu_name(v);
                    }
                    "processor" => {
                        cores += 1;
                    }
                    "cpu MHz" => {
                        if let Ok(m) = v.parse::<f32>() {
                            if m > max_mhz {
                                max_mhz = m;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    if let Ok(khz) = fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq")
        .or_else(|_| fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq"))
    {
        if let Ok(k) = khz.trim().parse::<f32>() {
            max_mhz = k / 1000.0;
        }
    }

    CpuInfo {
        name,
        cores: cores.max(1),
        freq_ghz: if max_mhz > 0.0 {
            Some(max_mhz / 1000.0)
        } else {
            None
        },
        usage_percent: 0.0,
    }
}

pub fn detect_gpu() -> Vec<String> {
    let mut gpus: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // Fast path: read vendor/device from /sys/class/drm/card*/device and resolve via pci.ids
    let mut pci_pairs: Vec<(String, String)> = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let fname = entry.file_name();
            let s = fname.to_string_lossy();
            if !s.starts_with("card") || s.contains('-') {
                continue;
            }
            let dev = entry.path().join("device");
            let vendor = fs::read_to_string(dev.join("vendor"))
                .ok()
                .map(|x| x.trim().trim_start_matches("0x").to_ascii_lowercase());
            let device = fs::read_to_string(dev.join("device"))
                .ok()
                .map(|x| x.trim().trim_start_matches("0x").to_ascii_lowercase());
            if let (Some(v), Some(d)) = (vendor, device) {
                pci_pairs.push((v, d));
            }
        }
    }

    if !pci_pairs.is_empty() {
        let pci_ids = fs::read_to_string("/usr/share/hwdata/pci.ids")
            .or_else(|_| fs::read_to_string("/usr/share/misc/pci.ids"))
            .or_else(|_| fs::read_to_string("/usr/share/pci.ids"))
            .ok();
        if let Some(db) = pci_ids {
            for (v_id, d_id) in &pci_pairs {
                if let Some(resolved) = lookup_pci_id(&db, v_id, d_id) {
                    if seen.insert(resolved.clone()) {
                        gpus.push(resolved);
                    }
                }
            }
        }
    }

    if gpus.is_empty() {
        // Fallback: fast single lspci call if pci.ids wasn't available
        if let Ok(out) = Command::new("lspci").arg("-mm").output() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if line.contains("VGA") || line.contains("3D controller") || line.contains("Display") {
                    let parts: Vec<&str> = line.split('"').collect();
                    if parts.len() >= 6 {
                        let name = format!("{} {}", parts[3].trim(), parts[5].trim());
                        if seen.insert(name.clone()) {
                            gpus.push(name);
                        }
                    }
                }
            }
        }
    }

    gpus
}

fn lookup_pci_id(db: &str, vendor_hex: &str, device_hex: &str) -> Option<String> {
    let mut in_vendor = false;
    let mut vendor_name = String::new();
    for line in db.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !line.starts_with('\t') {
            if in_vendor {
                break;
            }
            if let Some(rest) = line.strip_prefix(vendor_hex) {
                if rest.starts_with("  ") {
                    in_vendor = true;
                    vendor_name = rest.trim().to_string();
                }
            }
        } else if in_vendor && !line.starts_with("\t\t") {
            let trimmed = line.trim_start_matches('\t');
            if let Some(rest) = trimmed.strip_prefix(device_hex) {
                if rest.starts_with("  ") {
                    let dev_name = rest.trim();
                    let short_vendor = if vendor_name.contains("NVIDIA") {
                        "NVIDIA"
                    } else if vendor_name.contains("AMD") || vendor_name.contains("Advanced Micro") {
                        "AMD"
                    } else if vendor_name.contains("Intel") {
                        "Intel"
                    } else {
                        vendor_name.as_str()
                    };
                    return Some(format!("{} {}", short_vendor, dev_name));
                }
            }
        }
    }
    None
}

pub fn detect_memory_and_swap() -> (MemoryInfo, SwapInfo) {
    let mut mem_total = 0u64;
    let mut mem_avail = 0u64;
    let mut mem_free = 0u64;
    let mut buffers = 0u64;
    let mut cached = 0u64;
    let mut swap_total = 0u64;
    let mut swap_free = 0u64;

    if let Ok(content) = fs::read_to_string("/proc/meminfo") {
        for line in content.lines() {
            let mut parts = line.split_whitespace();
            let key = match parts.next() {
                Some(k) => k,
                None => continue,
            };
            let val_kb: u64 = match parts.next().and_then(|v| v.parse().ok()) {
                Some(v) => v,
                None => continue,
            };
            let bytes = val_kb * 1024;
            match key {
                "MemTotal:" => mem_total = bytes,
                "MemAvailable:" => mem_avail = bytes,
                "MemFree:" => mem_free = bytes,
                "Buffers:" => buffers = bytes,
                "Cached:" => cached = bytes,
                "SwapTotal:" => swap_total = bytes,
                "SwapFree:" => swap_free = bytes,
                _ => {}
            }
        }
    }

    let avail = if mem_avail > 0 {
        mem_avail
    } else {
        mem_free + buffers + cached
    };
    let mem_used = mem_total.saturating_sub(avail);
    let swap_used = swap_total.saturating_sub(swap_free);

    (
        MemoryInfo {
            used: mem_used,
            total: mem_total,
        },
        SwapInfo {
            used: swap_used,
            total: swap_total,
        },
    )
}

pub fn detect_disk(mount: &str) -> Option<DiskInfo> {
    let cpath = CString::new(mount).ok()?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(cpath.as_ptr(), &mut stat) };
    if rc != 0 {
        return None;
    }
    let frsize = if stat.f_frsize > 0 {
        stat.f_frsize as u64
    } else {
        stat.f_bsize as u64
    };
    let total = (stat.f_blocks as u64).saturating_mul(frsize);
    let avail = (stat.f_bavail as u64).saturating_mul(frsize);
    let used = total.saturating_sub(avail);
    Some(DiskInfo {
        mount: mount.to_string(),
        used,
        total,
    })
}

pub fn detect_battery() -> Option<BatteryInfo> {
    let entries = fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let s = name.to_string_lossy();
        if !s.starts_with("BAT") {
            continue;
        }
        let p = entry.path();
        if let Ok(cap) = fs::read_to_string(p.join("capacity")) {
            if let Ok(percent) = cap.trim().parse::<f32>() {
                let status = fs::read_to_string(p.join("status"))
                    .map(|x| x.trim().to_string())
                    .unwrap_or_else(|_| "Unknown".into());
                return Some(BatteryInfo { percent, status });
            }
        }
    }
    None
}

pub fn detect_temperature_c() -> Option<f32> {
    // Prefer hwmon CPU sensors (coretemp, k10temp, zenpower, acpitz)
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        let mut fallback = None;
        for entry in entries.flatten() {
            let p = entry.path();
            let hwname = fs::read_to_string(p.join("name"))
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            let temp_str = fs::read_to_string(p.join("temp1_input")).ok();
            if let Some(ts) = temp_str {
                if let Ok(mc) = ts.trim().parse::<f32>() {
                    let c = mc / 1000.0;
                    if c > 0.0 && c < 130.0 {
                        if hwname.contains("coretemp")
                            || hwname.contains("k10temp")
                            || hwname.contains("zenpower")
                            || hwname.contains("cpu")
                        {
                            return Some(c);
                        }
                        if fallback.is_none() {
                            fallback = Some(c);
                        }
                    }
                }
            }
        }
        if fallback.is_some() {
            return fallback;
        }
    }

    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Ok(ts) = fs::read_to_string(p.join("temp")) {
                if let Ok(mc) = ts.trim().parse::<f32>() {
                    let c = mc / 1000.0;
                    if c > 0.0 && c < 130.0 {
                        return Some(c);
                    }
                }
            }
        }
    }
    None
}

pub fn detect_loadavg() -> Option<String> {
    let content = fs::read_to_string("/proc/loadavg").ok()?;
    let parts: Vec<&str> = content.split_whitespace().take(3).collect();
    if parts.len() == 3 {
        Some(parts.join(", "))
    } else {
        None
    }
}
