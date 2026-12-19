use crate::config::Config;

pub struct PresetInfo {
    pub name: &'static str,
    pub description: &'static str,
}

pub const PRESETS: &[PresetInfo] = &[
    PresetInfo {
        name: "tokyo-night",
        description: "Default sleek dark palette with indigo-violet-cyan gradient, rounded frame, and 3D spinning logo",
    },
    PresetInfo {
        name: "catppuccin",
        description: "Catppuccin Mocha pastels (mauve, sapphire, peach, green) with soft rounded panels",
    },
    PresetInfo {
        name: "nord",
        description: "Arctic Nord frost blues and crisp single-line borders",
    },
    PresetInfo {
        name: "gruvbox",
        description: "Warm retro Gruvbox Dark palette with earthy amber/aqua accents and heavy frame",
    },
    PresetInfo {
        name: "dracula",
        description: "Vibrant Dracula purple, pink, and cyan neon theme with double borders",
    },
    PresetInfo {
        name: "cyberpunk",
        description: "High-voltage neon magenta/cyan/yellow with 3D braille spinner and animated gradients",
    },
    PresetInfo {
        name: "minimal",
        description: "Borderless, ultra-clean layout with refined spacing and subtle accents",
    },
    PresetInfo {
        name: "retro-crt",
        description: "Phosphor terminal green with ASCII progress bars, double borders, and classic hacker vibe",
    },
    PresetInfo {
        name: "compact",
        description: "Tight, minimal-padding layout ideal for narrow panes or quick glances",
    },
    PresetInfo {
        name: "showcase",
        description: "Full 2-column live dashboard with gradient borders, braille 3D logo, and rich telemetry",
    },
];

pub fn apply_preset(cfg: &mut Config, name: &str) -> bool {
    match name.trim().to_ascii_lowercase().as_str() {
        "tokyo-night" | "tokyonight" | "default" => {
            cfg.theme.primary = "#7aa2f7".into();
            cfg.theme.secondary = "#bb9af7".into();
            cfg.theme.accent = "#7dcfff".into();
            cfg.theme.text = "#c0caf5".into();
            cfg.theme.muted = "#565f89".into();
            cfg.theme.border = "#414868".into();
            cfg.theme.success = "#9ece6a".into();
            cfg.theme.warning = "#e0af68".into();
            cfg.theme.danger = "#f7768e".into();
            cfg.theme.gradient = vec!["#7aa2f7".into(), "#bb9af7".into(), "#7dcfff".into()];
            cfg.border.style = "rounded".into();
            cfg.border.target = "outer".into();
            cfg.border.color = "gradient".into();
            cfg.border.divider = true;
            cfg.layout.padding = vec![1, 2];
            true
        }
        "catppuccin" | "catppuccin-mocha" | "mocha" => {
            cfg.theme.primary = "#cba6f7".into();
            cfg.theme.secondary = "#f5c2e7".into();
            cfg.theme.accent = "#89dceb".into();
            cfg.theme.text = "#cdd6f4".into();
            cfg.theme.muted = "#6c7086".into();
            cfg.theme.border = "#585b70".into();
            cfg.theme.success = "#a6e3a1".into();
            cfg.theme.warning = "#f9e2af".into();
            cfg.theme.danger = "#f38ba8".into();
            cfg.theme.gradient = vec![
                "#cba6f7".into(),
                "#f5c2e7".into(),
                "#fab387".into(),
                "#89dceb".into(),
            ];
            cfg.border.style = "rounded".into();
            cfg.border.target = "outer".into();
            cfg.border.color = "gradient".into();
            cfg.border.divider = true;
            cfg.layout.padding = vec![1, 2];
            cfg.bars.style = "smooth".into();
            true
        }
        "nord" => {
            cfg.theme.primary = "#88c0d0".into();
            cfg.theme.secondary = "#81a1c1".into();
            cfg.theme.accent = "#8fbcbb".into();
            cfg.theme.text = "#eceff4".into();
            cfg.theme.muted = "#616e88".into();
            cfg.theme.border = "#4c566a".into();
            cfg.theme.success = "#a3be8c".into();
            cfg.theme.warning = "#ebcb8b".into();
            cfg.theme.danger = "#bf616a".into();
            cfg.theme.gradient = vec!["#8fbcbb".into(), "#88c0d0".into(), "#5e81ac".into()];
            cfg.border.style = "single".into();
            cfg.border.target = "outer".into();
            cfg.border.color = "#81a1c1".into();
            cfg.layout.padding = vec![1, 2];
            cfg.bars.style = "line".into();
            true
        }
        "gruvbox" => {
            cfg.theme.primary = "#fabd2f".into();
            cfg.theme.secondary = "#fe8019".into();
            cfg.theme.accent = "#8ec07c".into();
            cfg.theme.text = "#ebdbb2".into();
            cfg.theme.muted = "#928374".into();
            cfg.theme.border = "#665c54".into();
            cfg.theme.success = "#b8bb26".into();
            cfg.theme.warning = "#fabd2f".into();
            cfg.theme.danger = "#fb4934".into();
            cfg.theme.gradient = vec!["#fb4934".into(), "#fe8019".into(), "#fabd2f".into(), "#b8bb26".into()];
            cfg.border.style = "heavy".into();
            cfg.border.target = "outer".into();
            cfg.border.color = "#d79921".into();
            cfg.layout.padding = vec![1, 2];
            cfg.bars.style = "blocks".into();
            true
        }
        "dracula" => {
            cfg.theme.primary = "#bd93f9".into();
            cfg.theme.secondary = "#ff79c6".into();
            cfg.theme.accent = "#8be9fd".into();
            cfg.theme.text = "#f8f8f2".into();
            cfg.theme.muted = "#6272a4".into();
            cfg.theme.border = "#44475a".into();
            cfg.theme.success = "#50fa7b".into();
            cfg.theme.warning = "#f1fa8c".into();
            cfg.theme.danger = "#ff5555".into();
            cfg.theme.gradient = vec!["#bd93f9".into(), "#ff79c6".into(), "#8be9fd".into()];
            cfg.border.style = "double".into();
            cfg.border.target = "outer".into();
            cfg.border.color = "gradient".into();
            cfg.border.divider = true;
            cfg.layout.padding = vec![1, 2];
            true
        }
        "cyberpunk" | "neon" => {
            cfg.theme.primary = "#ff007c".into();
            cfg.theme.secondary = "#00f0ff".into();
            cfg.theme.accent = "#fcee09".into();
            cfg.theme.text = "#e8f6ff".into();
            cfg.theme.muted = "#6c5b8e".into();
            cfg.theme.border = "#ff007c".into();
            cfg.theme.success = "#00ff9f".into();
            cfg.theme.warning = "#fcee09".into();
            cfg.theme.danger = "#ff2a6d".into();
            cfg.theme.gradient = vec!["#ff007c".into(), "#00f0ff".into(), "#fcee09".into()];
            cfg.theme.gradient_animate = true;
            cfg.border.style = "heavy".into();
            cfg.border.target = "outer".into();
            cfg.border.color = "gradient".into();
            cfg.border.divider = true;
            cfg.layout.padding = vec![1, 2];
            cfg.logo.logo_type = "spin3d".into();
            cfg.logo.render_mode = "braille".into();
            cfg.logo.effect = "gradient_wave".into();
            cfg.logo.spin_axis = "xy".into();
            cfg.bars.style = "smooth".into();
            cfg.bars.color_mode = "gradient".into();
            true
        }
        "minimal" | "clean" => {
            cfg.theme.primary = "#89b4fa".into();
            cfg.theme.secondary = "#a6adc8".into();
            cfg.theme.accent = "#94e2d5".into();
            cfg.theme.text = "#cdd6f4".into();
            cfg.theme.muted = "#585b70".into();
            cfg.theme.border = "#45475a".into();
            cfg.theme.gradient = vec!["#89b4fa".into(), "#94e2d5".into()];
            cfg.border.style = "none".into();
            cfg.border.target = "none".into();
            cfg.border.divider = false;
            cfg.layout.separator = "  ".into();
            cfg.layout.padding = vec![0, 0];
            cfg.logo.logo_type = "spin2d".into();
            cfg.logo.effect = "static".into();
            cfg.bars.style = "line".into();
            true
        }
        "retro-crt" | "crt" | "hacker" => {
            cfg.theme.primary = "#33ff66".into();
            cfg.theme.secondary = "#00cc44".into();
            cfg.theme.accent = "#88ffaa".into();
            cfg.theme.text = "#33ff66".into();
            cfg.theme.muted = "#1a7a33".into();
            cfg.theme.border = "#22aa44".into();
            cfg.theme.success = "#33ff66".into();
            cfg.theme.warning = "#ccff33".into();
            cfg.theme.danger = "#ff5533".into();
            cfg.theme.gradient = vec!["#00cc44".into(), "#33ff66".into(), "#99ffbb".into()];
            cfg.border.style = "double".into();
            cfg.border.target = "outer".into();
            cfg.border.color = "#33ff66".into();
            cfg.layout.padding = vec![1, 2];
            cfg.logo.logo_type = "spin3d".into();
            cfg.logo.render_mode = "ascii".into();
            cfg.logo.effect = "pulse".into();
            cfg.logo.colors = vec!["#33ff66".into(), "#00aa33".into()];
            cfg.bars.style = "ascii".into();
            cfg.bars.color_mode = "solid".into();
            true
        }
        "compact" => {
            cfg.border.style = "rounded".into();
            cfg.border.target = "outer".into();
            cfg.border.divider = false;
            cfg.layout.gap = 2;
            cfg.layout.padding = vec![0, 1];
            cfg.layout.separator = " ".into();
            cfg.logo.width = 22;
            cfg.logo.height = 11;
            cfg.bars.width = 10;
            true
        }
        "showcase" | "dashboard" => {
            cfg.theme.primary = "#7aa2f7".into();
            cfg.theme.secondary = "#bb9af7".into();
            cfg.theme.accent = "#2ac3de".into();
            cfg.theme.gradient = vec![
                "#7aa2f7".into(),
                "#bb9af7".into(),
                "#f7768e".into(),
                "#2ac3de".into(),
            ];
            cfg.theme.gradient_animate = true;
            cfg.border.style = "double".into();
            cfg.border.target = "outer".into();
            cfg.border.color = "gradient".into();
            cfg.border.divider = true;
            cfg.border.title = " ✦ {user}@{host} ✦ ".into();
            cfg.border.title_align = "center".into();
            cfg.border.footer = " fetchy • {os_name} • {time} ".into();
            cfg.border.footer_align = "right".into();
            cfg.layout.columns = 2;
            cfg.layout.padding = vec![1, 2];
            cfg.layout.gap = 3;
            cfg.logo.logo_type = "spin3d".into();
            cfg.logo.render_mode = "braille".into();
            cfg.logo.effect = "gradient_wave".into();
            cfg.logo.width = 34;
            cfg.logo.height = 17;
            cfg.bars.style = "smooth".into();
            cfg.bars.width = 12;
            true
        }
        _ => false,
    }
}
