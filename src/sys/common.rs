use std::net::UdpSocket;

/// Zero-packet local IP lookup via OS routing table (~20µs, cross-platform)
pub fn detect_local_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("1.1.1.1:80").ok()?;
    let addr = socket.local_addr().ok()?;
    let ip = addr.ip().to_string();
    if ip == "0.0.0.0" || ip == "127.0.0.1" {
        None
    } else {
        Some(ip)
    }
}

pub fn format_bytes(bytes: u64, decimal: bool) -> String {
    let (unit, suffixes): (f64, [&str; 5]) = if decimal {
        (1000.0, ["B", "KB", "MB", "GB", "TB"])
    } else {
        (1024.0, ["B", "KiB", "MiB", "GiB", "TiB"])
    };
    let mut val = bytes as f64;
    let mut idx = 0usize;
    while val >= unit && idx < suffixes.len() - 1 {
        val /= unit;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", bytes, suffixes[0])
    } else if val >= 100.0 {
        format!("{:.0} {}", val, suffixes[idx])
    } else if val >= 10.0 {
        format!("{:.1} {}", val, suffixes[idx])
    } else {
        format!("{:.2} {}", val, suffixes[idx])
    }
}

pub fn format_uptime(total_secs: u64) -> String {
    let days = total_secs / 86_400;
    let hours = (total_secs % 86_400) / 3_600;
    let mins = (total_secs % 3_600) / 60;
    let secs = total_secs % 60;

    let mut parts = Vec::with_capacity(4);
    if days > 0 {
        parts.push(format!("{}d", days));
    }
    if hours > 0 {
        parts.push(format!("{}h", hours));
    }
    if mins > 0 || (days == 0 && hours == 0) {
        parts.push(format!("{}m", mins));
    }
    if days == 0 && hours == 0 && mins < 10 {
        parts.push(format!("{}s", secs));
    }
    parts.join(" ")
}

pub fn detect_terminal_from_env() -> Option<String> {
    if std::env::var_os("KITTY_WINDOW_ID").is_some() {
        return Some("kitty".into());
    }
    if std::env::var_os("GHOSTTY_RESOURCES_DIR").is_some() {
        return Some("Ghostty".into());
    }
    if std::env::var_os("WEZTERM_EXECUTABLE").is_some() {
        return Some("WezTerm".into());
    }
    if std::env::var_os("ALACRITTY_SOCKET").is_some()
        || std::env::var_os("ALACRITTY_LOG").is_some()
    {
        return Some("Alacritty".into());
    }
    if std::env::var_os("WT_SESSION").is_some() {
        return Some("Windows Terminal".into());
    }
    if std::env::var_os("ITERM_SESSION_ID").is_some() {
        return Some("iTerm2".into());
    }
    if std::env::var_os("KONSOLE_VERSION").is_some() {
        return Some("Konsole".into());
    }
    if std::env::var_os("TILIX_ID").is_some() {
        return Some("Tilix".into());
    }
    if std::env::var_os("FOOT_SERVER").is_some() {
        return Some("foot".into());
    }
    if let Ok(tp) = std::env::var("TERM_PROGRAM") {
        if !tp.trim().is_empty() {
            let ver = std::env::var("TERM_PROGRAM_VERSION").ok();
            return Some(match ver {
                Some(v) if !v.trim().is_empty() => format!("{} {}", tp.trim(), v.trim()),
                _ => tp.trim().to_string(),
            });
        }
    }
    if std::env::var_os("TMUX").is_some() {
        return Some("tmux".into());
    }
    if let Ok(term) = std::env::var("TERM") {
        let t = term.trim();
        if !t.is_empty() && t != "dumb" {
            return Some(t.to_string());
        }
    }
    None
}

pub fn detect_locale() -> Option<String> {
    for key in ["LC_ALL", "LANG", "LC_MESSAGES"] {
        if let Ok(val) = std::env::var(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

pub fn normalize_distro_id(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.contains("arch") {
        if lower.contains("cachy") {
            "cachyos".into()
        } else if lower.contains("endeavour") {
            "endeavouros".into()
        } else {
            "arch".into()
        }
    } else if lower.contains("cachyos") {
        "cachyos".into()
    } else if lower.contains("endeavour") {
        "endeavouros".into()
    } else if lower.contains("manjaro") {
        "manjaro".into()
    } else if lower.contains("ubuntu") {
        "ubuntu".into()
    } else if lower.contains("pop") {
        "pop".into()
    } else if lower.contains("mint") {
        "mint".into()
    } else if lower.contains("kali") {
        "kali".into()
    } else if lower.contains("debian") {
        "debian".into()
    } else if lower.contains("bazzite") {
        "bazzite".into()
    } else if lower.contains("fedora") {
        "fedora".into()
    } else if lower.contains("nixos") || lower == "nix" {
        "nixos".into()
    } else if lower.contains("gentoo") {
        "gentoo".into()
    } else if lower.contains("suse") || lower.contains("tumbleweed") || lower.contains("leap") {
        "opensuse".into()
    } else if lower.contains("alpine") {
        "alpine".into()
    } else if lower.contains("void") {
        "void".into()
    } else if lower.contains("windows") || lower.contains("win") {
        "windows".into()
    } else if lower.contains("macos") || lower.contains("darwin") || lower.contains("osx") {
        "macos".into()
    } else if lower.contains("rust") {
        "rust".into()
    } else {
        "linux".into()
    }
}

pub fn clean_cpu_name(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for noise in [
        "(R)", "(TM)", "(tm)", "CPU", "Processor", "with Radeon Graphics",
        "12-Core", "16-Core", "8-Core", "6-Core", "4-Core",
    ] {
        s = s.replace(noise, "");
    }
    if let Some((before, _)) = s.split_once('@') {
        s = before.to_string();
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
