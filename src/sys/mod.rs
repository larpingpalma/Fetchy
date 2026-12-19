pub mod common;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

use std::collections::{HashMap, HashSet};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::config::{Config, ModuleConfig};

#[derive(Debug, Clone, Default)]
pub struct OsInfo {
    pub pretty_name: String,
    pub distro_id: String,
    pub arch: String,
}

#[derive(Debug, Clone, Default)]
pub struct CpuInfo {
    pub name: String,
    pub cores: usize,
    pub freq_ghz: Option<f32>,
    pub usage_percent: f32,
}

#[derive(Debug, Clone, Default)]
pub struct MemoryInfo {
    pub used: u64,
    pub total: u64,
}

impl MemoryInfo {
    pub fn percent(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            (self.used as f64 / self.total as f64 * 100.0) as f32
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SwapInfo {
    pub used: u64,
    pub total: u64,
}

impl SwapInfo {
    pub fn percent(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            (self.used as f64 / self.total as f64 * 100.0) as f32
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DiskInfo {
    pub mount: String,
    pub used: u64,
    pub total: u64,
}

impl DiskInfo {
    pub fn percent(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            (self.used as f64 / self.total as f64 * 100.0) as f32
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct BatteryInfo {
    pub percent: f32,
    pub status: String,
}

#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    pub user: String,
    pub host: String,
    pub os: OsInfo,
    pub host_model: Option<String>,
    pub kernel: String,
    pub uptime_secs: u64,
    pub packages: Option<String>,
    pub shell: Option<String>,
    pub de: Option<String>,
    pub wm: Option<String>,
    pub terminal: Option<String>,
    pub display: Option<String>,
    pub cpu: CpuInfo,
    pub gpus: Vec<String>,
    pub memory: MemoryInfo,
    pub swap: SwapInfo,
    pub disks: HashMap<String, DiskInfo>,
    pub battery: Option<BatteryInfo>,
    pub temperature_c: Option<f32>,
    pub loadavg: Option<String>,
    pub local_ip: Option<String>,
    pub locale: Option<String>,
    pub command_outputs: HashMap<String, String>,
    pub timings_us: Vec<(String, u128)>,
    pub total_collect_us: u128,
}

pub struct LiveCollectorState {
    #[cfg(not(target_os = "linux"))]
    sys: sysinfo::System,
    #[cfg(target_os = "linux")]
    prev_cpu_stat: Option<(u64, u64)>,
    cmd_cache: HashMap<String, (String, Instant)>,
}

impl LiveCollectorState {
    pub fn new() -> Self {
        #[cfg(not(target_os = "linux"))]
        let mut sys = sysinfo::System::new();
        #[cfg(not(target_os = "linux"))]
        {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
        }
        Self {
            #[cfg(not(target_os = "linux"))]
            sys,
            #[cfg(target_os = "linux")]
            prev_cpu_stat: linux::read_cpu_stat(),
            cmd_cache: HashMap::new(),
        }
    }

    /// Initial parallel scoped-thread collection of only the modules actually enabled in config!
    pub fn collect_initial(&mut self, cfg: &Config) -> SystemSnapshot {
        let t_all = Instant::now();
        let enabled: HashSet<String> = cfg
            .modules
            .iter()
            .filter(|m| m.enabled)
            .map(|m| m.module_type.to_ascii_lowercase())
            .collect();

        let disk_mounts: Vec<String> = cfg
            .modules
            .iter()
            .filter(|m| m.enabled && m.module_type.eq_ignore_ascii_case("disk"))
            .map(|m| m.mount.clone().unwrap_or_else(|| "/".into()))
            .collect();

        let commands: Vec<ModuleConfig> = if cfg.general.allow_shell_commands {
            cfg.modules
                .iter()
                .filter(|m| m.enabled && m.module_type.eq_ignore_ascii_case("command"))
                .cloned()
                .collect()
        } else {
            Vec::new()
        };

        let mut snap = SystemSnapshot::default();

        // Always collect user/host/os (needed by title, border title/footer, and distro auto-detection!)
        let t_os = Instant::now();
        snap.os = platform_os();
        let (u, h) = platform_user_and_host();
        snap.user = u;
        snap.host = h;
        snap.timings_us.push(("os+user".into(), t_os.elapsed().as_micros()));

        let need = |k: &str| enabled.contains(k);
        let need_kernel = need("kernel")
            || cfg.border.title.contains("{kernel}")
            || cfg.border.footer.contains("{kernel}");

        // Parallel fan-out via scoped threads (zero async runtime overhead!)
        let mut host_model = None;
        let mut kernel = String::new();
        let mut uptime_secs = 0u64;
        let mut packages = None;
        let mut shell = None;
        let mut de = None;
        let mut wm = None;
        let mut terminal = None;
        let mut display = None;
        let mut gpus = Vec::new();
        let mut battery = None;
        let mut temp = None;
        let mut loadavg = None;
        let mut local_ip = None;
        let mut locale = None;
        let mut disks_res = HashMap::new();
        let mut cmd_res: Vec<(String, String)> = Vec::new();
        let mut thread_timings: Vec<(String, u128)> = Vec::new();

        std::thread::scope(|s| {
            let h_host = need("host").then(|| {
                s.spawn(|| {
                    let t = Instant::now();
                    (platform_host_model(), t.elapsed().as_micros())
                })
            });
            let h_pkg = need("packages").then(|| {
                s.spawn(|| {
                    let t = Instant::now();
                    (platform_packages(), t.elapsed().as_micros())
                })
            });
            let h_gpu = need("gpu").then(|| {
                s.spawn(|| {
                    let t = Instant::now();
                    (platform_gpu(), t.elapsed().as_micros())
                })
            });
            let h_ip = need("local_ip").then(|| {
                s.spawn(|| {
                    let t = Instant::now();
                    (common::detect_local_ip(), t.elapsed().as_micros())
                })
            });
            let h_disks = (!disk_mounts.is_empty()).then(|| {
                let mounts = disk_mounts.clone();
                s.spawn(move || {
                    let t = Instant::now();
                    let mut map = HashMap::new();
                    for m in mounts {
                        if let Some(d) = platform_disk(&m) {
                            map.insert(m, d);
                        }
                    }
                    (map, t.elapsed().as_micros())
                })
            });
            let h_cmds: Vec<_> = commands
                .iter()
                .filter_map(|m| {
                    let cmd = m.cmd.clone()?;
                    let timeout = m.timeout_ms.unwrap_or(1500);
                    Some(s.spawn(move || {
                        let out = run_shell_command(&cmd, timeout);
                        (cmd, out)
                    }))
                })
                .collect();

            // Fast synchronous /proc & env reads on main thread while worker threads finish
            if need_kernel {
                let t = Instant::now();
                kernel = platform_kernel();
                thread_timings.push(("kernel".into(), t.elapsed().as_micros()));
            }
            if need("uptime") {
                let t = Instant::now();
                uptime_secs = platform_uptime_secs();
                thread_timings.push(("uptime".into(), t.elapsed().as_micros()));
            }
            if need("shell") {
                let t = Instant::now();
                shell = platform_shell();
                thread_timings.push(("shell".into(), t.elapsed().as_micros()));
            }
            if need("de") {
                let t = Instant::now();
                de = platform_de();
                thread_timings.push(("de".into(), t.elapsed().as_micros()));
            }
            if need("wm") {
                let t = Instant::now();
                wm = platform_wm();
                thread_timings.push(("wm".into(), t.elapsed().as_micros()));
            }
            if need("terminal") {
                let t = Instant::now();
                terminal = platform_terminal();
                thread_timings.push(("terminal".into(), t.elapsed().as_micros()));
            }
            if need("display") || need("resolution") {
                let t = Instant::now();
                display = platform_display();
                thread_timings.push(("display".into(), t.elapsed().as_micros()));
            }
            if need("battery") {
                let t = Instant::now();
                battery = platform_battery();
                thread_timings.push(("battery".into(), t.elapsed().as_micros()));
            }
            if need("temperature") {
                let t = Instant::now();
                temp = platform_temperature_c();
                thread_timings.push(("temperature".into(), t.elapsed().as_micros()));
            }
            if need("loadavg") {
                let t = Instant::now();
                loadavg = platform_loadavg();
                thread_timings.push(("loadavg".into(), t.elapsed().as_micros()));
            }
            if need("locale") {
                locale = common::detect_locale();
            }

            if let Some(h) = h_host {
                if let Ok((v, us)) = h.join() {
                    host_model = v;
                    thread_timings.push(("host".into(), us));
                }
            }
            if let Some(h) = h_pkg {
                if let Ok((v, us)) = h.join() {
                    packages = v;
                    thread_timings.push(("packages".into(), us));
                }
            }
            if let Some(h) = h_gpu {
                if let Ok((v, us)) = h.join() {
                    gpus = v;
                    thread_timings.push(("gpu".into(), us));
                }
            }
            if let Some(h) = h_ip {
                if let Ok((v, us)) = h.join() {
                    local_ip = v;
                    thread_timings.push(("local_ip".into(), us));
                }
            }
            if let Some(h) = h_disks {
                if let Ok((map, us)) = h.join() {
                    disks_res = map;
                    thread_timings.push(("disk".into(), us));
                }
            }
            for h in h_cmds {
                if let Ok((cmd, out)) = h.join() {
                    if let Some(o) = out {
                        cmd_res.push((cmd, o));
                    }
                }
            }
        });

        // CPU & Memory
        let t_cm = Instant::now();
        let (cpu, mem, swap) = self.collect_cpu_mem(need("cpu"), need("memory") || need("swap"));
        thread_timings.push(("cpu+mem".into(), t_cm.elapsed().as_micros()));

        snap.host_model = host_model;
        snap.kernel = kernel;
        snap.uptime_secs = uptime_secs;
        snap.packages = packages;
        snap.shell = shell;
        snap.de = de;
        snap.wm = wm;
        snap.terminal = terminal;
        snap.display = display;
        snap.cpu = cpu;
        snap.gpus = gpus;
        snap.memory = mem;
        snap.swap = swap;
        snap.disks = disks_res;
        snap.battery = battery;
        snap.temperature_c = temp;
        snap.loadavg = loadavg;
        snap.local_ip = local_ip;
        snap.locale = locale;

        let now = Instant::now();
        for (cmd, out) in cmd_res {
            self.cmd_cache.insert(cmd.clone(), (out.clone(), now));
            snap.command_outputs.insert(cmd, out);
        }

        snap.timings_us.extend(thread_timings);
        snap.total_collect_us = t_all.elapsed().as_micros();
        snap
    }

    /// Ultra-fast incremental refresh of live dynamic stats during animation loop
    pub fn refresh_dynamic(&mut self, snap: &mut SystemSnapshot, cfg: &Config) {
        let enabled: HashSet<String> = cfg
            .modules
            .iter()
            .filter(|m| m.enabled)
            .map(|m| m.module_type.to_ascii_lowercase())
            .collect();

        if enabled.contains("uptime") {
            snap.uptime_secs = platform_uptime_secs();
        }
        let want_cpu = enabled.contains("cpu");
        let want_mem = enabled.contains("memory") || enabled.contains("swap");
        if want_cpu || want_mem {
            let (cpu, mem, swap) = self.collect_cpu_mem(want_cpu, want_mem);
            if want_cpu {
                if !cpu.name.is_empty() && cpu.name != "Unknown CPU" {
                    snap.cpu.name = cpu.name;
                }
                snap.cpu.cores = cpu.cores.max(snap.cpu.cores);
                if cpu.freq_ghz.is_some() {
                    snap.cpu.freq_ghz = cpu.freq_ghz;
                }
                snap.cpu.usage_percent = cpu.usage_percent;
            }
            if want_mem {
                snap.memory = mem;
                snap.swap = swap;
            }
        }
        if enabled.contains("battery") {
            snap.battery = platform_battery();
        }
        if enabled.contains("temperature") {
            snap.temperature_c = platform_temperature_c();
        }
        if enabled.contains("loadavg") {
            snap.loadavg = platform_loadavg();
        }

        // Refresh custom commands marked live = true if cache expired
        if cfg.general.allow_shell_commands {
            let now = Instant::now();
            for m in &cfg.modules {
                if m.enabled
                    && m.module_type.eq_ignore_ascii_case("command")
                    && m.live.unwrap_or(false)
                {
                    if let Some(ref cmd) = m.cmd {
                        let cache_ms = m.cache_ms.unwrap_or(5000);
                        let stale = self
                            .cmd_cache
                            .get(cmd)
                            .map(|(_, ts)| now.duration_since(*ts) >= Duration::from_millis(cache_ms))
                            .unwrap_or(true);
                        if stale {
                            if let Some(out) = run_shell_command(cmd, m.timeout_ms.unwrap_or(1000)) {
                                self.cmd_cache.insert(cmd.clone(), (out.clone(), now));
                                snap.command_outputs.insert(cmd.clone(), out);
                            }
                        }
                    }
                }
            }
        }
    }

    fn collect_cpu_mem(&mut self, want_cpu: bool, want_mem: bool) -> (CpuInfo, MemoryInfo, SwapInfo) {
        #[cfg(target_os = "linux")]
        {
            let mut cpu = if want_cpu {
                linux::detect_cpu_static()
            } else {
                CpuInfo::default()
            };
            if want_cpu {
                if let Some((total, idle)) = linux::read_cpu_stat() {
                    if let Some((pt, pi)) = self.prev_cpu_stat {
                        let dt = total.saturating_sub(pt);
                        let di = idle.saturating_sub(pi);
                        if dt > 0 {
                            cpu.usage_percent =
                                ((dt.saturating_sub(di)) as f64 / dt as f64 * 100.0) as f32;
                        }
                    }
                    self.prev_cpu_stat = Some((total, idle));
                }
            }
            let (mem, swap) = if want_mem {
                linux::detect_memory_and_swap()
            } else {
                (MemoryInfo::default(), SwapInfo::default())
            };
            (cpu, mem, swap)
        }

        #[cfg(target_os = "windows")]
        {
            if want_cpu {
                self.sys.refresh_cpu_all();
            }
            if want_mem {
                self.sys.refresh_memory();
            }
            let cpu = if want_cpu {
                windows::detect_cpu_from_sys(&self.sys)
            } else {
                CpuInfo::default()
            };
            let (mem, swap) = if want_mem {
                windows::detect_memory_and_swap(&self.sys)
            } else {
                (MemoryInfo::default(), SwapInfo::default())
            };
            (cpu, mem, swap)
        }

        #[cfg(target_os = "macos")]
        {
            if want_cpu {
                self.sys.refresh_cpu_all();
            }
            if want_mem {
                self.sys.refresh_memory();
            }
            let cpu = if want_cpu {
                macos::detect_cpu_from_sys(&self.sys)
            } else {
                CpuInfo::default()
            };
            let (mem, swap) = if want_mem {
                macos::detect_memory_and_swap(&self.sys)
            } else {
                (MemoryInfo::default(), SwapInfo::default())
            };
            (cpu, mem, swap)
        }
    }
}

fn run_shell_command(cmd: &str, _timeout_ms: u64) -> Option<String> {
    #[cfg(target_os = "windows")]
    let output = Command::new("cmd").args(["/C", cmd]).output().ok()?;
    #[cfg(not(target_os = "windows"))]
    let output = Command::new("sh").args(["-c", cmd]).output().ok()?;

    if !output.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let first_line = s.lines().next().unwrap_or("").trim().to_string();
    if first_line.is_empty() {
        None
    } else {
        Some(first_line)
    }
}

// Platform dispatchers
fn platform_os() -> OsInfo {
    #[cfg(target_os = "linux")]
    { linux::detect_os() }
    #[cfg(target_os = "windows")]
    { windows::detect_os() }
    #[cfg(target_os = "macos")]
    { macos::detect_os() }
}

fn platform_user_and_host() -> (String, String) {
    #[cfg(target_os = "linux")]
    { linux::detect_user_and_host() }
    #[cfg(target_os = "windows")]
    { windows::detect_user_and_host() }
    #[cfg(target_os = "macos")]
    { macos::detect_user_and_host() }
}

fn platform_host_model() -> Option<String> {
    #[cfg(target_os = "linux")]
    { linux::detect_host_model() }
    #[cfg(target_os = "windows")]
    { windows::detect_host_model() }
    #[cfg(target_os = "macos")]
    { macos::detect_host_model() }
}

fn platform_kernel() -> String {
    #[cfg(target_os = "linux")]
    { linux::detect_kernel() }
    #[cfg(target_os = "windows")]
    { windows::detect_kernel() }
    #[cfg(target_os = "macos")]
    { macos::detect_kernel() }
}

fn platform_uptime_secs() -> u64 {
    #[cfg(target_os = "linux")]
    { linux::detect_uptime_secs() }
    #[cfg(target_os = "windows")]
    { windows::detect_uptime_secs() }
    #[cfg(target_os = "macos")]
    { macos::detect_uptime_secs() }
}

fn platform_packages() -> Option<String> {
    #[cfg(target_os = "linux")]
    { linux::detect_packages() }
    #[cfg(target_os = "windows")]
    { windows::detect_packages() }
    #[cfg(target_os = "macos")]
    { macos::detect_packages() }
}

fn platform_shell() -> Option<String> {
    #[cfg(target_os = "linux")]
    { linux::detect_shell() }
    #[cfg(target_os = "windows")]
    { windows::detect_shell() }
    #[cfg(target_os = "macos")]
    { macos::detect_shell() }
}

fn platform_de() -> Option<String> {
    #[cfg(target_os = "linux")]
    { linux::detect_de() }
    #[cfg(target_os = "windows")]
    { windows::detect_de() }
    #[cfg(target_os = "macos")]
    { macos::detect_de() }
}

fn platform_wm() -> Option<String> {
    #[cfg(target_os = "linux")]
    { linux::detect_wm() }
    #[cfg(target_os = "windows")]
    { windows::detect_wm() }
    #[cfg(target_os = "macos")]
    { macos::detect_wm() }
}

fn platform_terminal() -> Option<String> {
    #[cfg(target_os = "linux")]
    { linux::detect_terminal() }
    #[cfg(target_os = "windows")]
    { windows::detect_terminal() }
    #[cfg(target_os = "macos")]
    { macos::detect_terminal() }
}

fn platform_display() -> Option<String> {
    #[cfg(target_os = "linux")]
    { linux::detect_display() }
    #[cfg(target_os = "windows")]
    { windows::detect_display() }
    #[cfg(target_os = "macos")]
    { macos::detect_display() }
}

fn platform_gpu() -> Vec<String> {
    #[cfg(target_os = "linux")]
    { linux::detect_gpu() }
    #[cfg(target_os = "windows")]
    { windows::detect_gpu() }
    #[cfg(target_os = "macos")]
    { macos::detect_gpu() }
}

fn platform_disk(mount: &str) -> Option<DiskInfo> {
    #[cfg(target_os = "linux")]
    { linux::detect_disk(mount) }
    #[cfg(target_os = "windows")]
    { windows::detect_disk(mount) }
    #[cfg(target_os = "macos")]
    { macos::detect_disk(mount) }
}

fn platform_battery() -> Option<BatteryInfo> {
    #[cfg(target_os = "linux")]
    { linux::detect_battery() }
    #[cfg(target_os = "windows")]
    { windows::detect_battery() }
    #[cfg(target_os = "macos")]
    { macos::detect_battery() }
}

fn platform_temperature_c() -> Option<f32> {
    #[cfg(target_os = "linux")]
    { linux::detect_temperature_c() }
    #[cfg(target_os = "windows")]
    { windows::detect_temperature_c() }
    #[cfg(target_os = "macos")]
    { macos::detect_temperature_c() }
}

fn platform_loadavg() -> Option<String> {
    #[cfg(target_os = "linux")]
    { linux::detect_loadavg() }
    #[cfg(target_os = "windows")]
    { windows::detect_loadavg() }
    #[cfg(target_os = "macos")]
    { macos::detect_loadavg() }
}
