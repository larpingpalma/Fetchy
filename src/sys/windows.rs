#![cfg(target_os = "windows")]

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use sysinfo::{Disks, System};

use crate::sys::common::{clean_cpu_name, detect_terminal_from_env};
use crate::sys::{BatteryInfo, CpuInfo, DiskInfo, MemoryInfo, OsInfo, SwapInfo};

// Direct zero-subprocess Win32 Registry & Toolhelp32 FFI
type HKEY = isize;
type HANDLE = isize;
const HKEY_LOCAL_MACHINE: HKEY = -2147483646; // 0x80000002
const KEY_READ: u32 = 0x20019;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const TH32CS_SNAPPROCESS: u32 = 0x00000002;
const INVALID_HANDLE_VALUE: HANDLE = -1;

#[repr(C)]
struct PROCESSENTRY32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> HANDLE;
    fn Process32FirstW(h_snapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> i32;
    fn Process32NextW(h_snapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> i32;
    fn CloseHandle(h_object: HANDLE) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(
        hkey: HKEY,
        sub_key: *const u16,
        options: u32,
        sam_desired: u32,
        phk_result: *mut HKEY,
    ) -> i32;
    fn RegQueryValueExW(
        hkey: HKEY,
        value_name: *const u16,
        reserved: *mut u32,
        lp_type: *mut u32,
        lp_data: *mut u8,
        lpcb_data: *mut u32,
    ) -> i32;
    fn RegEnumKeyExW(
        hkey: HKEY,
        dw_index: u32,
        lp_name: *mut u16,
        lpcch_name: *mut u32,
        lp_reserved: *mut u32,
        lp_class: *mut u16,
        lpcch_class: *mut u32,
        lpft_last_write_time: *mut u64,
    ) -> i32;
    fn RegCloseKey(hkey: HKEY) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

/// Returns ancestor process executable names from immediate parent upwards via Toolhelp32 (~0.4ms)
fn ancestor_process_names() -> Vec<String> {
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE_VALUE || snap == 0 {
        return Vec::new();
    }

    let mut table: HashMap<u32, (u32, String)> = HashMap::new();
    let mut entry = PROCESSENTRY32W {
        dw_size: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        cnt_usage: 0,
        th32_process_id: 0,
        th32_default_heap_id: 0,
        th32_module_id: 0,
        cnt_threads: 0,
        th32_parent_process_id: 0,
        pc_pri_class_base: 0,
        dw_flags: 0,
        sz_exe_file: [0u16; 260],
    };

    let mut ok = unsafe { Process32FirstW(snap, &mut entry) };
    while ok != 0 {
        let end = entry
            .sz_exe_file
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(entry.sz_exe_file.len());
        let name = String::from_utf16_lossy(&entry.sz_exe_file[..end]);
        table.insert(entry.th32_process_id, (entry.th32_parent_process_id, name));
        ok = unsafe { Process32NextW(snap, &mut entry) };
    }
    unsafe {
        CloseHandle(snap);
    }

    let mut ancestors = Vec::new();
    let mut visited = HashSet::new();
    let mut cur = std::process::id();
    visited.insert(cur);

    for _ in 0..16 {
        let Some(&(ppid, _)) = table.get(&cur) else {
            break;
        };
        if ppid == 0 || !visited.insert(ppid) {
            break;
        }
        if let Some((_, pname)) = table.get(&ppid) {
            ancestors.push(pname.clone());
        }
        cur = ppid;
    }

    ancestors
}

fn reg_read_string(root: HKEY, subkey: &str, value_name: &str) -> Option<String> {
    let sub_w = to_wide(subkey);
    let mut hkey: HKEY = 0;
    let rc = unsafe { RegOpenKeyExW(root, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) };
    if rc != 0 {
        return None;
    }
    let val = reg_query_string_handle(hkey, value_name);
    unsafe {
        RegCloseKey(hkey);
    }
    val
}

fn reg_query_string_handle(hkey: HKEY, value_name: &str) -> Option<String> {
    let val_w = to_wide(value_name);
    let mut reg_type: u32 = 0;
    let mut byte_len: u32 = 0;
    let rc = unsafe {
        RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            std::ptr::null_mut(),
            &mut reg_type,
            std::ptr::null_mut(),
            &mut byte_len,
        )
    };
    if rc != 0 || byte_len < 2 || (reg_type != REG_SZ && reg_type != REG_EXPAND_SZ) {
        return None;
    }
    let mut buf = vec![0u16; (byte_len as usize).div_ceil(2)];
    let rc2 = unsafe {
        RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            std::ptr::null_mut(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        )
    };
    if rc2 != 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let s = String::from_utf16_lossy(&buf[..end]).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

pub fn detect_os() -> OsInfo {
    let pretty = System::long_os_version()
        .or_else(System::name)
        .unwrap_or_else(|| "Windows".into());
    OsInfo {
        pretty_name: pretty,
        distro_id: "windows".into(),
        arch: std::env::consts::ARCH.to_string(),
    }
}

pub fn detect_user_and_host() -> (String, String) {
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "user".into());
    let host = System::host_name()
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .unwrap_or_else(|| "windows".into());
    (user, host)
}

pub fn detect_host_model() -> Option<String> {
    let sub = r"HARDWARE\DESCRIPTION\System\BIOS";
    let vendor = reg_read_string(HKEY_LOCAL_MACHINE, sub, "SystemManufacturer")
        .filter(|s| !is_junk_dmi(s));
    let product = reg_read_string(HKEY_LOCAL_MACHINE, sub, "SystemProductName")
        .filter(|s| !is_junk_dmi(s));

    match (vendor, product) {
        (Some(v), Some(p)) if p.to_ascii_lowercase().starts_with(&v.to_ascii_lowercase()) => Some(p),
        (Some(v), Some(p)) => Some(format!("{} {}", v, p)),
        (None, Some(p)) => Some(p),
        (Some(v), None) => Some(v),
        _ => None,
    }
}

fn is_junk_dmi(s: &str) -> bool {
    let l = s.trim().to_ascii_lowercase();
    l.is_empty()
        || l.contains("to be filled")
        || l.contains("default string")
        || l == "system product name"
        || l == "system manufacturer"
        || l == "none"
}

pub fn detect_kernel() -> String {
    match System::kernel_version() {
        Some(v) if !v.is_empty() => format!("WIN32_NT {}", v),
        _ => "WIN32_NT".into(),
    }
}

pub fn detect_uptime_secs() -> u64 {
    System::uptime()
}

pub fn detect_packages() -> Option<String> {
    let mut counts: Vec<(usize, &'static str)> = Vec::new();

    if let Some(home) = dirs::home_dir() {
        if let Ok(entries) = fs::read_dir(home.join("scoop").join("apps")) {
            let c = entries
                .flatten()
                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                .count();
            if c > 0 {
                counts.push((c, "scoop"));
            }
        }
        if let Ok(entries) = fs::read_dir(home.join(".cargo").join("bin")) {
            let c = entries
                .flatten()
                .filter(|e| {
                    e.path()
                        .extension()
                        .and_then(|x| x.to_str())
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
                })
                .count();
            if c > 0 {
                counts.push((c, "cargo"));
            }
        }
    }

    if let Ok(entries) = fs::read_dir(r"C:\ProgramData\chocolatey\lib") {
        let c = entries
            .flatten()
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .count();
        if c > 0 {
            counts.push((c, "choco"));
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

/// Accurate parent-process-tree shell detection (matches Fastfetch behavior in cmd, pwsh, powershell, bash, nu, etc.)
pub fn detect_shell() -> Option<String> {
    for proc_name in ancestor_process_names() {
        let lower = proc_name.to_ascii_lowercase();
        match lower.as_str() {
            "cmd.exe" => return Some("CMD".into()),
            "powershell.exe" => return Some("Windows PowerShell".into()),
            "pwsh.exe" => return Some("PowerShell (pwsh)".into()),
            "bash.exe" | "git-bash.exe" => return Some("bash".into()),
            "zsh.exe" => return Some("zsh".into()),
            "fish.exe" => return Some("fish".into()),
            "nu.exe" => return Some("nushell".into()),
            "elvish.exe" => return Some("elvish".into()),
            "xonsh.exe" => return Some("xonsh".into()),
            "sh.exe" => return Some("sh".into()),
            "dash.exe" => return Some("dash".into()),
            "tcsh.exe" => return Some("tcsh".into()),
            "tcc.exe" => return Some("TCC".into()),
            _ => {}
        }
    }

    if let Ok(sh) = std::env::var("SHELL") {
        if !sh.trim().is_empty() {
            let name = Path::new(&sh)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&sh);
            return Some(name.to_string());
        }
    }
    if let Ok(comspec) = std::env::var("COMSPEC") {
        let name = Path::new(&comspec)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("cmd.exe");
        if name.eq_ignore_ascii_case("cmd.exe") {
            return Some("CMD".into());
        }
        return Some(name.to_string());
    }
    None
}

pub fn detect_de() -> Option<String> {
    Some("Fluent".into())
}

pub fn detect_wm() -> Option<String> {
    Some("DWM".into())
}

pub fn detect_terminal() -> Option<String> {
    if let Some(env_term) = detect_terminal_from_env() {
        return Some(env_term);
    }
    for proc_name in ancestor_process_names() {
        let lower = proc_name.to_ascii_lowercase();
        match lower.as_str() {
            "windowsterminal.exe" => return Some("Windows Terminal".into()),
            "alacritty.exe" => return Some("Alacritty".into()),
            "wezterm-gui.exe" | "wezterm.exe" => return Some("WezTerm".into()),
            "mintty.exe" => return Some("mintty".into()),
            "conemu64.exe" | "conemu.exe" | "conemuc64.exe" => return Some("ConEmu".into()),
            "tabby.exe" => return Some("Tabby".into()),
            "hyper.exe" => return Some("Hyper".into()),
            "rio.exe" => return Some("Rio".into()),
            "code.exe" => return Some("VS Code".into()),
            "conhost.exe" => return Some("Windows Console".into()),
            _ => {}
        }
    }
    Some("Windows Console".into())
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
        .unwrap_or_else(|| "Unknown CPU".into());
    let freq_mhz = cpus.first().map(|c| c.frequency()).unwrap_or(0);
    let usage = sys.global_cpu_usage();

    CpuInfo {
        name: clean_cpu_name(&raw_name),
        cores,
        freq_ghz: if freq_mhz > 0 {
            Some(freq_mhz as f32 / 1000.0)
        } else {
            None
        },
        usage_percent: usage,
    }
}

pub fn detect_gpu() -> Vec<String> {
    let mut gpus = Vec::new();
    let mut seen = HashSet::new();
    let base = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let base_w = to_wide(base);
    let mut hbase: HKEY = 0;
    if unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, base_w.as_ptr(), 0, KEY_READ, &mut hbase) } != 0 {
        return gpus;
    }

    let mut idx = 0u32;
    let mut name_buf = [0u16; 128];
    loop {
        let mut name_len = name_buf.len() as u32;
        let rc = unsafe {
            RegEnumKeyExW(
                hbase,
                idx,
                name_buf.as_mut_ptr(),
                &mut name_len,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if rc != 0 {
            break;
        }
        idx += 1;
        let sub_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
        if sub_name.len() == 4 && sub_name.chars().all(|c| c.is_ascii_digit()) {
            let full_sub = format!(r"{}\{}", base, sub_name);
            if let Some(desc) = reg_read_string(HKEY_LOCAL_MACHINE, &full_sub, "DriverDesc") {
                if !desc.contains("Basic Display")
                    && !desc.contains("Virtual Display")
                    && seen.insert(desc.clone())
                {
                    gpus.push(desc);
                }
            }
        }
    }

    unsafe {
        RegCloseKey(hbase);
    }
    gpus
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
    let target = if mount == "/" || mount.is_empty() {
        "C:\\"
    } else {
        mount
    };
    let found = disks
        .iter()
        .find(|d| {
            let mp = d.mount_point().to_string_lossy();
            mp.eq_ignore_ascii_case(target)
                || mp
                    .trim_end_matches('\\')
                    .eq_ignore_ascii_case(target.trim_end_matches('\\'))
        })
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
    None
}

pub fn detect_loadavg() -> Option<String> {
    None
}
