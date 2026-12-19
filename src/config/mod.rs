pub mod presets;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::cli::Cli;
use crate::color::{Gradient, Rgb};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: GeneralConfig,
    pub animation: AnimationConfig,
    pub layout: LayoutConfig,
    pub border: BorderConfig,
    pub theme: ThemeConfig,
    pub logo: LogoConfig,
    pub bars: BarConfig,
    #[serde(default = "default_modules")]
    pub modules: Vec<ModuleConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            animation: AnimationConfig::default(),
            layout: LayoutConfig::default(),
            border: BorderConfig::default(),
            theme: ThemeConfig::default(),
            logo: LogoConfig::default(),
            bars: BarConfig::default(),
            modules: default_modules(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    /// Optional base preset (tokyo-night, catppuccin, nord, gruvbox, dracula, cyberpunk, minimal, retro-crt, compact, showcase)
    pub preset: Option<String>,
    /// Automatically reload config.toml in live loop mode whenever the file is modified
    pub live_reload: bool,
    /// Show module icons next to keys (false = ultra-clean text-only minimalist default)
    pub show_icons: bool,
    /// Use Nerd Font glyphs when show_icons = true (false = universal Unicode symbols)
    pub nerd_fonts: bool,
    /// Color output mode: "auto", "truecolor", "256", "16", "none"
    pub color_mode: String,
    /// Allow `type = "command"` modules to execute shell commands
    pub allow_shell_commands: bool,
    /// Temperature unit: "C" or "F"
    pub temp_unit: String,
    /// Byte display units: "binary" (GiB/MiB) or "decimal" (GB/MB)
    pub byte_units: String,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            preset: None,
            live_reload: true,
            show_icons: false,
            nerd_fonts: true,
            color_mode: "auto".into(),
            allow_shell_commands: true,
            temp_unit: "C".into(),
            byte_units: "binary".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationConfig {
    /// "loop" (default — spins until keypress/Ctrl+C), "intro" (spins briefly then stops), or "static" (instant single frame)
    pub mode: String,
    /// Target animation frames per second (1..=120)
    pub fps: u16,
    /// Duration in milliseconds when mode = "intro"
    pub duration_ms: u64,
    /// Global animation speed multiplier (e.g. 1.0 normal, 2.0 fast, 0.5 slow)
    pub speed: f32,
    /// Refresh dynamic modules (CPU%, RAM, Uptime, Disk, Temp, Battery, Clock) live while looping
    pub live_stats: bool,
    /// How often dynamic stats refresh in milliseconds
    pub live_stats_interval_ms: u64,
    /// Use alternate terminal screen buffer during live loop
    pub alternate_screen: bool,
    /// When exiting loop mode, keep a clean final frame in terminal scrollback
    pub leave_final_frame: bool,
    /// Show interactive hotkey hint bar below the card during live loop
    pub exit_hint: bool,
    /// Custom hint text shown below the frame during live loop
    pub exit_hint_text: String,
    /// Enable live hotkeys: Space (pause), r (reload), t (theme), m (logo mode), [/] (distro), b (border), q/Esc/Ctrl+C (quit)
    pub interactive_controls: bool,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            mode: "loop".into(),
            fps: 120,
            duration_ms: 2500,
            speed: 1.0,
            live_stats: true,
            live_stats_interval_ms: 1000,
            alternate_screen: false,
            leave_final_frame: true,
            exit_hint: false,
            exit_hint_text: " q quit · Space pause · t theme · m mode · [/] distro · b border · r reload ".into(),
            interactive_controls: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutConfig {
    /// Logo position relative to info panel: "left", "right", "top", "bottom", "none"
    pub position: String,
    /// Spacing between logo and info panel
    pub gap: usize,
    /// Inner padding: [all], [vertical, horizontal], or [top, right, bottom, left]
    pub padding: Vec<usize>,
    /// Outer margin: [all], [vertical, horizontal], or [top, right, bottom, left]
    pub margin: Vec<usize>,
    /// Vertical alignment of shorter pane: "top", "center", "bottom"
    pub vertical_align: String,
    /// Horizontal alignment of stacked panes: "left", "center", "right"
    pub horizontal_align: String,
    /// Fixed key column width (0 = auto-align to longest visible key)
    pub key_width: usize,
    /// Key text alignment inside key column: "left", "right"
    pub key_align: String,
    /// Separator placed between key and value
    pub separator: String,
    /// Maximum total rendered width (0 = auto fit terminal width)
    pub max_width: usize,
    /// Number of info columns (1 or 2)
    pub columns: usize,
    /// Gap between info columns when columns = 2
    pub column_gap: usize,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            position: "left".into(),
            gap: 3,
            padding: vec![0, 0],
            margin: vec![1, 2],
            vertical_align: "center".into(),
            horizontal_align: "center".into(),
            key_width: 0,
            key_align: "left".into(),
            separator: "  ".into(),
            max_width: 0,
            columns: 1,
            column_gap: 3,
        }
    }
}

impl LayoutConfig {
    pub fn padding_trbl(&self) -> (usize, usize, usize, usize) {
        expand_trbl(&self.padding, (1, 2, 1, 2))
    }

    pub fn margin_trbl(&self) -> (usize, usize, usize, usize) {
        expand_trbl(&self.margin, (0, 1, 0, 1))
    }
}

fn expand_trbl(v: &[usize], default: (usize, usize, usize, usize)) -> (usize, usize, usize, usize) {
    match v.len() {
        0 => default,
        1 => (v[0], v[0], v[0], v[0]),
        2 => (v[0], v[1], v[0], v[1]),
        3 => (v[0], v[1], v[2], v[1]),
        _ => (v[0], v[1], v[2], v[3]),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BorderConfig {
    /// "rounded", "single", "double", "heavy", "dashed", "ascii", "block", "none", "custom"
    pub style: String,
    /// Where borders apply: "outer", "panels", "info", "logo", "none"
    pub target: String,
    /// Border color: named color, #RRGGBB, theme token, or "gradient"
    pub color: String,
    /// Optional templated top title (e.g. " {user}@{host} ")
    pub title: String,
    /// "left", "center", "right"
    pub title_align: String,
    /// Optional templated bottom footer (e.g. " fetchy • {os_name} ")
    pub footer: String,
    /// "left", "center", "right"
    pub footer_align: String,
    /// Draw inner divider line between logo and info when target = "outer"
    pub divider: bool,
    /// Custom box-drawing characters when style = "custom"
    pub custom_chars: CustomBorderChars,
}

impl Default for BorderConfig {
    fn default() -> Self {
        Self {
            style: "none".into(),
            target: "none".into(),
            color: "muted".into(),
            title: String::new(),
            title_align: "left".into(),
            footer: String::new(),
            footer_align: "right".into(),
            divider: false,
            custom_chars: CustomBorderChars::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomBorderChars {
    pub tl: String,
    pub tr: String,
    pub bl: String,
    pub br: String,
    pub h: String,
    pub v: String,
    pub tm: String,
    pub bm: String,
    pub lm: String,
    pub rm: String,
}

impl Default for CustomBorderChars {
    fn default() -> Self {
        Self {
            tl: "╭".into(),
            tr: "╮".into(),
            bl: "╰".into(),
            br: "╯".into(),
            h: "─".into(),
            v: "│".into(),
            tm: "┬".into(),
            bm: "┴".into(),
            lm: "├".into(),
            rm: "┤".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeConfig {
    pub primary: String,
    pub secondary: String,
    pub accent: String,
    pub text: String,
    pub muted: String,
    pub border: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
    pub gradient: Vec<String>,
    pub gradient_angle: f32,
    pub gradient_animate: bool,
    pub key_style: String,
    pub title_style: String,
    pub value_style: String,
    pub separator_color: String,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            primary: "#7aa2f7".into(),
            secondary: "#bb9af7".into(),
            accent: "#7dcfff".into(),
            text: "#c0caf5".into(),
            muted: "#565f89".into(),
            border: "#414868".into(),
            success: "#9ece6a".into(),
            warning: "#e0af68".into(),
            danger: "#f7768e".into(),
            gradient: vec![
                "#7aa2f7".into(),
                "#bb9af7".into(),
                "#7dcfff".into(),
            ],
            gradient_angle: 35.0,
            gradient_animate: false,
            key_style: "bold".into(),
            title_style: "bold".into(),
            value_style: String::new(),
            separator_color: "muted".into(),
        }
    }
}

impl ThemeConfig {
    pub fn resolve_color(&self, spec: &str, fallback: Rgb) -> Rgb {
        let s = spec.trim();
        if s.is_empty() {
            return fallback;
        }
        match s.to_ascii_lowercase().as_str() {
            "primary" => Rgb::parse(&self.primary).unwrap_or(fallback),
            "secondary" => Rgb::parse(&self.secondary).unwrap_or(fallback),
            "accent" => Rgb::parse(&self.accent).unwrap_or(fallback),
            "text" => Rgb::parse(&self.text).unwrap_or(fallback),
            "muted" => Rgb::parse(&self.muted).unwrap_or(fallback),
            "border" => Rgb::parse(&self.border).unwrap_or(fallback),
            "success" => Rgb::parse(&self.success).unwrap_or(fallback),
            "warning" => Rgb::parse(&self.warning).unwrap_or(fallback),
            "danger" => Rgb::parse(&self.danger).unwrap_or(fallback),
            _ => Rgb::parse(s).unwrap_or(fallback),
        }
    }

    pub fn primary_rgb(&self) -> Rgb {
        Rgb::parse(&self.primary).unwrap_or(Rgb::new(122, 162, 247))
    }
    pub fn secondary_rgb(&self) -> Rgb {
        Rgb::parse(&self.secondary).unwrap_or(Rgb::new(187, 154, 247))
    }
    pub fn accent_rgb(&self) -> Rgb {
        Rgb::parse(&self.accent).unwrap_or(Rgb::new(125, 207, 255))
    }
    pub fn text_rgb(&self) -> Rgb {
        Rgb::parse(&self.text).unwrap_or(Rgb::new(192, 202, 245))
    }
    pub fn muted_rgb(&self) -> Rgb {
        Rgb::parse(&self.muted).unwrap_or(Rgb::new(86, 95, 137))
    }
    pub fn border_rgb(&self) -> Rgb {
        Rgb::parse(&self.border).unwrap_or(Rgb::new(65, 72, 104))
    }
    pub fn success_rgb(&self) -> Rgb {
        Rgb::parse(&self.success).unwrap_or(Rgb::new(158, 206, 106))
    }
    pub fn warning_rgb(&self) -> Rgb {
        Rgb::parse(&self.warning).unwrap_or(Rgb::new(224, 175, 104))
    }
    pub fn danger_rgb(&self) -> Rgb {
        Rgb::parse(&self.danger).unwrap_or(Rgb::new(247, 118, 142))
    }

    pub fn gradient(&self) -> Gradient {
        Gradient::from_specs(
            &self.gradient,
            &[self.primary_rgb(), self.secondary_rgb(), self.accent_rgb()],
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LogoConfig {
    /// "spin3d", "spin2d", "ascii", "image", "gif", "frames", "donut", "matrix", "none"
    #[serde(rename = "type")]
    pub logo_type: String,
    /// "auto" or explicit distro ID (arch, ubuntu, debian, fedora, nixos, gentoo, manjaro, opensuse, alpine, void, mint, pop, endeavouros, kali, cachyos, bazzite, linux, windows, macos, rust)
    pub distro: String,
    /// Rasterizer for spin3d / donut / effects: "braille", "halfblock", "blocks", "ascii"
    pub render_mode: String,
    /// Logo viewport width in terminal columns
    pub width: usize,
    /// Logo viewport height in terminal rows
    pub height: usize,
    /// 3D spin axis: "y", "xy", "xyz", "x", "z", "wobble"
    pub spin_axis: String,
    /// Initial X tilt in radians for 3D spinner
    pub tilt_x: f32,
    /// Initial Z tilt in radians for 3D spinner
    pub tilt_z: f32,
    /// 3D extrusion thickness (1..12)
    pub depth: usize,
    /// Rotation speed multiplier for spinning modes
    pub spin_speed: f32,
    /// Custom luminance shade characters from dark to bright for ASCII 3D/effects
    pub shade_chars: String,
    /// Color / visual shader effect: "gradient_wave", "static", "rainbow", "pulse", "glitch", "sparkle", "typewriter"
    pub effect: String,
    /// Override logo colors / gradient stops (empty = automatic distro brand colors)
    pub colors: Vec<String>,
    /// File or directory path for image, gif, custom ASCII (.txt), or frame folder
    pub source: String,
    /// Image terminal protocol: "auto", "kitty", "sixel", "iterm2", "halfblock", "braille", "ascii"
    pub image_protocol: String,
    /// Preserve image aspect ratio
    pub preserve_aspect: bool,
    /// Inline ASCII art directly inside config.toml
    pub inline: String,
    /// Inline animation frames directly inside config.toml (for type = "frames")
    pub inline_frames: Vec<String>,
    /// Frame separator delimiter when loading a multi-frame text file
    pub frame_delimiter: String,
    /// Optional caption displayed centered underneath the logo
    pub caption: String,
    /// Inner logo padding [vertical, horizontal]
    pub padding: Vec<usize>,
    /// Optional custom backside text when spin2d flips to the back
    pub backside_text: String,
}

impl Default for LogoConfig {
    fn default() -> Self {
        Self {
            logo_type: "spin2d".into(),
            distro: "auto".into(),
            render_mode: "braille".into(),
            width: 28,
            height: 14,
            spin_axis: "y".into(),
            tilt_x: 0.22,
            tilt_z: 0.0,
            depth: 5,
            spin_speed: 1.0,
            shade_chars: " .:-=+*#%@".into(),
            effect: "static".into(),
            colors: Vec::new(),
            source: String::new(),
            image_protocol: "auto".into(),
            preserve_aspect: true,
            inline: String::new(),
            inline_frames: Vec::new(),
            frame_delimiter: "---FRAME---".into(),
            caption: String::new(),
            padding: vec![0, 0],
            backside_text: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BarConfig {
    pub width: usize,
    /// "smooth", "blocks", "line", "dots", "braille", "ascii", "custom"
    pub style: String,
    pub filled: String,
    pub empty: String,
    pub head: String,
    pub left_cap: String,
    pub right_cap: String,
    /// "threshold", "gradient", "solid"
    pub color_mode: String,
    pub low_threshold: f32,
    pub high_threshold: f32,
    pub show_percent: bool,
}

impl Default for BarConfig {
    fn default() -> Self {
        Self {
            width: 14,
            style: "smooth".into(),
            filled: "█".into(),
            empty: "░".into(),
            head: String::new(),
            left_cap: String::new(),
            right_cap: String::new(),
            color_mode: "threshold".into(),
            low_threshold: 55.0,
            high_threshold: 80.0,
            show_percent: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ModuleConfig {
    /// Module kind: title, separator, spacer, section, os, host, kernel, uptime, packages, shell,
    /// display, de, wm, terminal, cpu, gpu, memory, swap, disk, battery, temperature, loadavg,
    /// local_ip, locale, datetime, colors, text, command
    #[serde(rename = "type")]
    pub module_type: String,
    pub enabled: bool,
    pub key: Option<String>,
    pub icon: Option<String>,
    pub icon_color: Option<String>,
    pub key_color: Option<String>,
    pub value_color: Option<String>,
    pub format: Option<String>,
    pub hide_if_empty: bool,
    /// Whether dynamic refresh updates this module in live loop mode
    pub live: Option<bool>,
    /// Optional condition: e.g. "os == linux", "os != windows"
    pub condition: Option<String>,
    /// For `disk`: mount path (e.g. "/", "C:\\", or "all")
    pub mount: Option<String>,
    /// For `command`: shell command string
    pub cmd: Option<String>,
    /// For `command`: timeout in ms
    pub timeout_ms: Option<u64>,
    /// For `command`: cache duration in ms during live loop
    pub cache_ms: Option<u64>,
    /// For `text` / `section` / `separator`: literal content or custom fill char
    pub text: Option<String>,
    /// For `colors`: style ("blocks", "circles", "pills", "diamonds", "hearts", "bars", "custom")
    pub palette_style: Option<String>,
    /// For `colors`: custom symbol string when palette_style = "custom"
    pub palette_symbol: Option<String>,
    /// For `colors`: 8 or 16
    pub palette_count: Option<usize>,
    /// For `datetime`: chrono strftime format (default "%Y-%m-%d %H:%M:%S")
    pub date_format: Option<String>,
    /// Per-module bar overrides
    pub bar_width: Option<usize>,
    pub bar_style: Option<String>,
}

impl Default for ModuleConfig {
    fn default() -> Self {
        Self {
            module_type: "text".into(),
            enabled: true,
            key: None,
            icon: None,
            icon_color: None,
            key_color: None,
            value_color: None,
            format: None,
            hide_if_empty: true,
            live: None,
            condition: None,
            mount: None,
            cmd: None,
            timeout_ms: None,
            cache_ms: None,
            text: None,
            palette_style: None,
            palette_symbol: None,
            palette_count: None,
            date_format: None,
            bar_width: None,
            bar_style: None,
        }
    }
}

impl ModuleConfig {
    pub fn simple(module_type: &str) -> Self {
        Self {
            module_type: module_type.into(),
            ..Self::default()
        }
    }

    pub fn with_format(module_type: &str, format: &str) -> Self {
        Self {
            module_type: module_type.into(),
            format: Some(format.into()),
            ..Self::default()
        }
    }
}

pub fn default_modules() -> Vec<ModuleConfig> {
    vec![
        ModuleConfig::simple("title"),
        ModuleConfig::simple("separator"),
        ModuleConfig::simple("os"),
        ModuleConfig::simple("kernel"),
        ModuleConfig::simple("uptime"),
        ModuleConfig::simple("packages"),
        ModuleConfig::simple("shell"),
        ModuleConfig::simple("wm"),
        ModuleConfig::simple("terminal"),
        ModuleConfig::with_format("cpu", "{name} ({cores}c)"),
        ModuleConfig::simple("gpu"),
        ModuleConfig::with_format("memory", "{used} / {total} ({percent}%)"),
        ModuleConfig::with_format("disk", "{used} / {total} ({percent}%)"),
        ModuleConfig::simple("battery"),
        ModuleConfig::simple("spacer"),
        ModuleConfig::simple("colors"),
    ]
}

pub fn default_config_path() -> PathBuf {
    // Prefer ~/.config/fetchy/config.toml if it already exists (shared dotfiles across Linux/WSL/Windows)
    if let Some(home) = dirs::home_dir() {
        let xdg_like = home.join(".config").join("fetchy").join("config.toml");
        if xdg_like.exists() {
            return xdg_like;
        }
    }
    if let Some(cfg_dir) = dirs::config_dir() {
        return cfg_dir.join("fetchy").join("config.toml");
    }
    PathBuf::from("fetchy.toml")
}

/// Recursive TOML table merge: values in `overlay` overwrite keys in `base`.
fn merge_toml(base: &mut toml::Value, overlay: toml::Value) {
    match (base, overlay) {
        (toml::Value::Table(base_map), toml::Value::Table(overlay_map)) => {
            for (k, v) in overlay_map {
                match base_map.get_mut(&k) {
                    Some(existing) => merge_toml(existing, v),
                    None => {
                        base_map.insert(k, v);
                    }
                }
            }
        }
        (base_slot, overlay_val) => {
            *base_slot = overlay_val;
        }
    }
}

pub fn load_config(path: &Path, cli: &Cli) -> Result<(Config, Option<SystemTime>), String> {
    let mut mtime = None;
    let user_val: Option<toml::Value> = if path.exists() {
        mtime = fs::metadata(path).ok().and_then(|m| m.modified().ok());
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read config '{}': {}", path.display(), e))?;
        let parsed: toml::Value = toml::from_str(&raw)
            .map_err(|e| format!("Invalid TOML in '{}': {}", path.display(), e))?;
        Some(parsed)
    } else {
        None
    };

    // Determine preset name (CLI --preset overrides config [general].preset)
    let config_preset = user_val
        .as_ref()
        .and_then(|v| v.get("general"))
        .and_then(|g| g.get("preset"))
        .and_then(|p| p.as_str())
        .map(|s| s.to_string());

    let mut base_cfg = Config::default();
    if let Some(ref preset_name) = config_preset {
        presets::apply_preset(&mut base_cfg, preset_name);
    }

    let mut cfg: Config = if let Some(overlay) = user_val {
        let mut base_val = toml::Value::try_from(&base_cfg)
            .map_err(|e| format!("Failed serializing default config: {}", e))?;
        merge_toml(&mut base_val, overlay);
        base_val
            .try_into()
            .map_err(|e| format!("Config schema error in '{}': {}", path.display(), e))?
    } else {
        base_cfg
    };

    // CLI --preset applies cleanly on top of file config
    if let Some(ref cli_preset) = cli.preset {
        if !presets::apply_preset(&mut cfg, cli_preset) {
            return Err(format!(
                "Unknown preset '{}'. Run `fetchy --list-presets` to see available presets.",
                cli_preset
            ));
        }
    }

    apply_cli_overrides(&mut cfg, cli);
    Ok((cfg, mtime))
}

pub fn apply_cli_overrides(cfg: &mut Config, cli: &Cli) {
    if cli.static_mode {
        cfg.animation.mode = "static".into();
    } else if cli.loop_mode {
        cfg.animation.mode = "loop".into();
    } else if cli.intro {
        cfg.animation.mode = "intro".into();
    }

    if let Some(ref logo) = cli.logo {
        cfg.logo.logo_type = logo.clone();
    }
    if let Some(ref distro) = cli.distro {
        cfg.logo.distro = distro.clone();
    }
    if let Some(ref img) = cli.image {
        cfg.logo.logo_type = "image".into();
        cfg.logo.source = img.to_string_lossy().to_string();
    }
    if let Some(ref gif) = cli.gif {
        cfg.logo.logo_type = "gif".into();
        cfg.logo.source = gif.to_string_lossy().to_string();
    }
    if let Some(ref proto) = cli.image_protocol {
        cfg.logo.image_protocol = proto.clone();
    }
    if let Some(ref rm) = cli.render_mode {
        cfg.logo.render_mode = rm.clone();
    }
    if let Some(ref eff) = cli.effect {
        cfg.logo.effect = eff.clone();
    }
    if let Some(ref border) = cli.border {
        cfg.border.style = border.clone();
        if border.eq_ignore_ascii_case("none") {
            cfg.border.target = "none".into();
        } else if cfg.border.target.eq_ignore_ascii_case("none") {
            cfg.border.target = "outer".into();
        }
    }
    if let Some(ref pos) = cli.position {
        cfg.layout.position = pos.clone();
    }
    if let Some(fps) = cli.fps {
        cfg.animation.fps = fps.clamp(1, 120);
    }
    if cli.no_color {
        cfg.general.color_mode = "none".into();
    }
    if cli.icons {
        cfg.general.show_icons = true;
    } else if cli.no_icons {
        cfg.general.show_icons = false;
        cfg.general.nerd_fonts = false;
    }
}

pub fn generate_starter_config_toml() -> String {
    r##"# ============================================================================
#  FETCHY — Minimalist by Default, Infinitely Customizable in One File
# ============================================================================
#  Edit & save while Fetchy is running in live loop mode: changes hot-reload!
#  Run `fetchy --list-presets`, `--list-distros`, `--list-modules` to explore.
# ============================================================================

[general]
# Optional base preset (any setting below overrides the preset):
# "minimal", "tokyo-night", "catppuccin", "nord", "gruvbox",
# "dracula", "cyberpunk", "retro-crt", "compact", "showcase"
# preset = "minimal"

live_reload = true           # Hot-reload this file automatically in live mode
show_icons = false           # Set true to show icons next to module labels
nerd_fonts = true            # When show_icons = true: Nerd Fonts vs Unicode symbols
color_mode = "auto"          # "auto", "truecolor", "256", "16", "none"
allow_shell_commands = true  # Allow [[modules]] with type = "command"
temp_unit = "C"              # "C" or "F"
byte_units = "binary"        # "binary" (GiB/MiB) or "decimal" (GB/MB)

[animation]
mode = "loop"                # "loop" (default), "intro", or "static" (instant)
fps = 120                    # Smooth 1..120 FPS
duration_ms = 2500           # Used when mode = "intro"
speed = 1.0                  # Global animation speed multiplier
live_stats = true            # Live-update CPU%, RAM, Disk, Temp, Uptime, Clock
live_stats_interval_ms = 1000
alternate_screen = false     # true = fullscreen alt buffer; false = inline
leave_final_frame = true     # Leave a clean final frame when exiting loop
exit_hint = false            # Set true to display interactive hotkey hint bar
interactive_controls = true  # Space=pause, t=theme, m=mode, [/]=distro, b=border, r=reload, q=quit

[layout]
position = "left"            # "left", "right", "top", "bottom", "none"
gap = 3                      # Gap between logo and info panel
padding = [0, 0]             # Inner padding: [all], [v, h], or [t, r, b, l]
margin = [1, 2]              # Outer margin around the layout
vertical_align = "center"    # "top", "center", "bottom"
horizontal_align = "center"  # "left", "center", "right" (for top/bottom layout)
key_width = 0                # 0 = auto-align keys; >0 = fixed column width
key_align = "left"           # "left" or "right"
separator = "  "             # Divider between key and value (e.g. "  ", " › ", " │ ")
max_width = 0                # 0 = auto terminal width
columns = 1                  # 1 or 2 info columns
column_gap = 3

[border]
style = "none"               # "none", "rounded", "single", "double", "heavy", "dashed", "ascii", "block", "custom"
target = "none"              # "none", "outer", "panels", "info", "logo"
color = "muted"              # "gradient", "#RRGGBB", named color, or theme token
title = ""                   # Optional top border title, e.g. " {user}@{host} "
title_align = "left"         # "left", "center", "right"
footer = ""                  # Optional bottom border footer, e.g. " fetchy "
footer_align = "right"
divider = false              # Inner divider between logo & info when target = "outer"

# Used when style = "custom":
[border.custom_chars]
tl = "╭"
tr = "╮"
bl = "╰"
br = "╯"
h  = "─"
v  = "│"
tm = "┬"
bm = "┴"
lm = "├"
rm = "┤"

[theme]
primary = "#7aa2f7"
secondary = "#bb9af7"
accent = "#7dcfff"
text = "#c0caf5"
muted = "#565f89"
border = "#414868"
success = "#9ece6a"
warning = "#e0af68"
danger = "#f7768e"
gradient = ["#7aa2f7", "#bb9af7", "#7dcfff"]
gradient_angle = 35.0        # Degrees (0 = horizontal, 90 = vertical, 45 = diagonal)
gradient_animate = false     # Set true for smooth flowing gradient animation
key_style = "bold"           # bold, italic, dim, underline (combinable: "bold+italic")
title_style = "bold"
value_style = ""
separator_color = "muted"

[logo]
# Logo types:
#   "spin2d"  -> Clean flat 2D spinning distro logo (or custom ASCII!) [DEFAULT]
#   "ascii"   -> Classic distro or custom ASCII art
#   "image"   -> PNG/JPG/WebP/BMP via Kitty, Sixel, iTerm2, or Half-Block fallback
#   "gif"     -> Animated GIF playback in your terminal!
#   "frames"  -> Custom frame-by-frame ASCII animation (folder, delimiter file, or inline_frames)
#   "spin3d"  -> 3D extruded spinning logo (braille / halfblock / blocks / ascii)
#   "donut"   -> Classic 3D spinning torus
#   "matrix"  -> Falling digital rain inside the logo viewport
#   "none"    -> Hide logo
type = "spin2d"

# "auto" detects your OS/distro, or force one:
# arch, ubuntu, debian, fedora, nixos, gentoo, manjaro, opensuse, alpine,
# void, mint, pop, endeavouros, kali, cachyos, bazzite, linux, windows, macos, rust
distro = "auto"

# Color/shader effect: "static", "gradient_wave", "rainbow", "pulse", "glitch", "sparkle", "typewriter"
effect = "static"
spin_speed = 1.0
colors = []                  # Leave empty [] for automatic distro brand colors

# Used for "image", "gif", custom "ascii", or "frames":
source = ""
image_protocol = "auto"      # "auto", "kitty", "sixel", "iterm2", "halfblock", "braille", "ascii"
preserve_aspect = true
width = 28
height = 14
caption = ""                 # Optional caption under the logo
backside_text = ""           # Optional custom text on the reverse side during spin2d

# Optional 3D settings (when type = "spin3d" or "donut"):
render_mode = "braille"      # "braille", "halfblock", "blocks", "ascii"
spin_axis = "y"              # "y", "xy", "xyz", "x", "z", "wobble"
tilt_x = 0.22
tilt_z = 0.0
depth = 5
shade_chars = " .:-=+*#%@"

# Inline custom ASCII or frame-by-frame animation:
inline = ""
inline_frames = []
frame_delimiter = "---FRAME---"

[bars]
width = 12
style = "smooth"             # "smooth", "blocks", "line", "dots", "braille", "ascii", "custom"
filled = "█"
empty = "░"
head = ""
left_cap = ""
right_cap = ""
color_mode = "threshold"     # "threshold", "gradient", "solid"
low_threshold = 55.0
high_threshold = 80.0
show_percent = false

# ============================================================================
#  MODULES — Reorder, remove, duplicate, add {bar}s, or invent custom ones!
#  Inline color/style tags inside `format`:
#    {#f7768e}red text{reset}, {primary}, {accent}, {bold}, {dim}, {italic}
# ============================================================================

[[modules]]
type = "title"

[[modules]]
type = "separator"

[[modules]]
type = "os"

[[modules]]
type = "kernel"

[[modules]]
type = "uptime"

[[modules]]
type = "packages"

[[modules]]
type = "shell"

[[modules]]
type = "wm"

[[modules]]
type = "terminal"

[[modules]]
type = "cpu"
format = "{name} ({cores}c)"

[[modules]]
type = "gpu"

[[modules]]
type = "memory"
format = "{used} / {total} ({percent}%)"
# Want a progress bar? Use: format = "{used} / {total} ({percent}%) {bar}"

[[modules]]
type = "disk"
mount = "/"
format = "{used} / {total} ({percent}%)"

[[modules]]
type = "battery"
hide_if_empty = true

# Optional modules (uncomment any to enable!):
# [[modules]]
# type = "host"
# [[modules]]
# type = "temperature"
# [[modules]]
# type = "local_ip"
# [[modules]]
# type = "datetime"
# key = "Time"
# date_format = "%H:%M:%S"
# [[modules]]
# type = "command"
# key = "Git"
# cmd = "git rev-parse --abbrev-ref HEAD"
# cache_ms = 10000

[[modules]]
type = "spacer"

[[modules]]
type = "colors"
palette_style = "circles"    # "blocks", "circles", "pills", "diamonds", "hearts", "bars", "custom"
palette_count = 8            # 8 or 16
"##
    .to_string()
}
