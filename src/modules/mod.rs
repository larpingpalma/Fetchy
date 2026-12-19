pub mod bars;

use chrono::Local;

use crate::color::{
    ColorMode, Gradient, Rgb, pad_visible_left, pad_visible_right, visible_width,
};
use crate::config::{Config, ModuleConfig, ThemeConfig};
use crate::modules::bars::render_bar;
use crate::sys::common::{format_bytes, format_uptime};
use crate::sys::SystemSnapshot;

pub const MODULE_CATALOG: &[(&str, &str)] = &[
    ("title", "Username@Hostname header line"),
    ("separator", "Horizontal divider line (supports gradient or custom text char)"),
    ("spacer", "Empty vertical spacer line"),
    ("section", "Styled section header (use `text = \"Hardware\"`)"),
    ("os", "Operating system & distro pretty name + architecture"),
    ("host", "Hardware manufacturer & model (DMI / BIOS / sysctl)"),
    ("kernel", "Kernel name and release version"),
    ("uptime", "System uptime (updates live in loop mode)"),
    ("packages", "Installed package counts across native & universal managers"),
    ("shell", "Active shell"),
    ("display", "Connected display resolution(s)"),
    ("de", "Desktop Environment"),
    ("wm", "Window Manager & session type (Wayland / X11 / DWM / Quartz)"),
    ("terminal", "Terminal emulator"),
    ("cpu", "CPU model, core count, frequency, live usage % + {bar}"),
    ("gpu", "GPU model(s)"),
    ("memory", "RAM used / total, percentage + {bar} (live)"),
    ("swap", "Swap used / total, percentage + {bar} (live)"),
    ("disk", "Disk usage for `mount` (default `/`) + {bar}"),
    ("battery", "Battery percentage & charging state + {bar} (live)"),
    ("temperature", "CPU/system temperature sensor (°C or °F, live)"),
    ("loadavg", "1m / 5m / 15m system load averages (live)"),
    ("local_ip", "Primary local network IP address"),
    ("locale", "System locale (LC_ALL / LANG)"),
    ("datetime", "Live local date & time (customizable `date_format`)"),
    ("colors", "Terminal color palette swatches (blocks/circles/pills/diamonds/hearts/bars)"),
    ("text", "Custom static/templated line with inline color tags"),
    ("command", "Custom shell command output (`cmd`, `cache_ms`, `live`)"),
];

enum RawRow {
    FullLine(String),
    Separator(Option<String>),
    KeyValue {
        icon: String,
        icon_color: Rgb,
        key: String,
        key_color: Rgb,
        value: String,
    },
}

pub fn render_modules(
    cfg: &Config,
    snap: &SystemSnapshot,
    resolved_distro: &str,
    color_mode: ColorMode,
    anim_phase: f32,
) -> Vec<String> {
    let gradient = cfg.theme.gradient();
    let decimal = cfg.general.byte_units.eq_ignore_ascii_case("decimal");
    let show_icons = cfg.general.show_icons;
    let use_nf = cfg.general.nerd_fonts;

    let mut rows: Vec<RawRow> = Vec::with_capacity(cfg.modules.len());
    let mut title_w: Option<usize> = None;

    for m in &cfg.modules {
        if !m.enabled {
            continue;
        }
        if let Some(ref cond) = m.condition {
            if !eval_condition(cond) {
                continue;
            }
        }

        let mtype = m.module_type.trim().to_ascii_lowercase();
        match mtype.as_str() {
            "spacer" => {
                rows.push(RawRow::FullLine(String::new()));
            }
            "separator" => {
                rows.push(RawRow::Separator(m.text.clone()));
            }
            "title" => {
                let tpl = m
                    .format
                    .as_deref()
                    .unwrap_or("{primary}{bold}{user}{muted}@{secondary}{bold}{host}{reset}");
                let rendered = expand_inline_tags(
                    &expand_global_vars(tpl, snap, resolved_distro),
                    &cfg.theme,
                    color_mode,
                );
                title_w = Some(visible_width(&rendered));
                rows.push(RawRow::FullLine(rendered));
            }
            "section" => {
                let label = m.text.as_deref().or(m.key.as_deref()).unwrap_or("Section");
                let styled = color_mode.paint(
                    &format!("── {} ──", label),
                    cfg.theme.resolve_color(
                        m.key_color.as_deref().unwrap_or("accent"),
                        cfg.theme.accent_rgb(),
                    ),
                    "bold",
                );
                rows.push(RawRow::FullLine(styled));
            }
            "colors" => {
                let swatches = render_color_swatches(m, color_mode);
                rows.push(RawRow::FullLine(swatches));
            }
            "text" => {
                let raw = m
                    .text
                    .as_deref()
                    .or(m.format.as_deref())
                    .unwrap_or("");
                let expanded = expand_inline_tags(
                    &expand_global_vars(raw, snap, resolved_distro),
                    &cfg.theme,
                    color_mode,
                );
                if let Some(ref key) = m.key {
                    let (def_icon, def_key, def_col) = default_meta("text", use_nf);
                    rows.push(make_kv(m, key, def_icon, def_key, def_col, expanded, &cfg.theme, show_icons));
                } else {
                    rows.push(RawRow::FullLine(expanded));
                }
            }
            _ => {
                let (def_icon, def_key, def_col) = default_meta(&mtype, use_nf);
                let val_opt = eval_module_value(
                    &mtype,
                    m,
                    cfg,
                    snap,
                    resolved_distro,
                    decimal,
                    &gradient,
                    color_mode,
                    anim_phase,
                );
                match val_opt {
                    Some(v) if !v.trim().is_empty() => {
                        let key_str = m.key.as_deref().unwrap_or(def_key);
                        rows.push(make_kv(
                            m,
                            key_str,
                            def_icon,
                            def_key,
                            def_col,
                            v,
                            &cfg.theme,
                            show_icons,
                        ));
                    }
                    _ => {
                        if !m.hide_if_empty {
                            let key_str = m.key.as_deref().unwrap_or(def_key);
                            let na = color_mode.paint("N/A", cfg.theme.muted_rgb(), "dim");
                            rows.push(make_kv(
                                m,
                                key_str,
                                def_icon,
                                def_key,
                                def_col,
                                na,
                                &cfg.theme,
                                show_icons,
                            ));
                        }
                    }
                }
            }
        }
    }

    // Compute auto key+icon column width for crisp alignment!
    let auto_key_w = rows
        .iter()
        .filter_map(|r| match r {
            RawRow::KeyValue { icon, key, .. } => {
                let iw = visible_width(icon);
                let kw = visible_width(key);
                Some(if iw > 0 && kw > 0 { iw + 1 + kw } else { iw + kw })
            }
            _ => None,
        })
        .max()
        .unwrap_or(8);

    let key_col_w = if cfg.layout.key_width > 0 {
        cfg.layout.key_width
    } else {
        auto_key_w
    };

    let sep_rgb = cfg
        .theme
        .resolve_color(&cfg.theme.separator_color, cfg.theme.muted_rgb());
    let styled_sep = color_mode.paint(&cfg.layout.separator, sep_rgb, "");
    let key_right = cfg.layout.key_align.eq_ignore_ascii_case("right");

    // Pre-compute rendered non-separator lines to size separators accurately
    let mut rendered_lines: Vec<Option<String>> = Vec::with_capacity(rows.len());
    let mut max_content_w = 24usize;

    for row in &rows {
        match row {
            RawRow::FullLine(s) => {
                max_content_w = max_content_w.max(visible_width(s));
                rendered_lines.push(Some(s.clone()));
            }
            RawRow::Separator(_) => {
                rendered_lines.push(None);
            }
            RawRow::KeyValue {
                icon,
                icon_color,
                key,
                key_color,
                value,
            } => {
                let mut label = String::new();
                if !icon.is_empty() {
                    label.push_str(&color_mode.paint(icon, *icon_color, ""));
                    if !key.is_empty() {
                        label.push(' ');
                    }
                }
                if !key.is_empty() {
                    label.push_str(&color_mode.paint(key, *key_color, &cfg.theme.key_style));
                }
                let aligned_label = if key_right {
                    pad_visible_left(&label, key_col_w)
                } else {
                    pad_visible_right(&label, key_col_w)
                };
                let full = format!("{}{}{}", aligned_label, styled_sep, value);
                max_content_w = max_content_w.max(visible_width(&full));
                rendered_lines.push(Some(full));
            }
        }
    }

    let sep_w = title_w.unwrap_or_else(|| max_content_w.clamp(16, 32)).clamp(10, 44);
    let mut out = Vec::with_capacity(rows.len());
    for (idx, item) in rendered_lines.into_iter().enumerate() {
        if let Some(line) = item {
            out.push(line);
        } else if let RawRow::Separator(custom) = &rows[idx] {
            let pat = custom.as_deref().unwrap_or("─");
            let pat_w = visible_width(pat).max(1);
            let reps = (sep_w / pat_w).max(1);
            let raw_sep = pat.repeat(reps);
            let painted = if cfg.border.color.eq_ignore_ascii_case("gradient")
                && !cfg.border.target.eq_ignore_ascii_case("none")
            {
                color_mode.paint_gradient(&raw_sep, &gradient, anim_phase, "")
            } else {
                color_mode.paint(&raw_sep, cfg.theme.muted_rgb(), "")
            };
            out.push(painted);
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn make_kv(
    m: &ModuleConfig,
    key_str: &str,
    def_icon: &str,
    _def_key: &str,
    def_col_token: &str,
    value: String,
    theme: &ThemeConfig,
    show_icons: bool,
) -> RawRow {
    let icon = match m.icon.as_deref() {
        Some(custom) => custom.to_string(),
        None if show_icons => def_icon.to_string(),
        None => String::new(),
    };
    let base_col = theme.resolve_color(def_col_token, theme.primary_rgb());
    let icon_color = m
        .icon_color
        .as_deref()
        .map(|s| theme.resolve_color(s, base_col))
        .unwrap_or(base_col);
    let key_color = m
        .key_color
        .as_deref()
        .map(|s| theme.resolve_color(s, theme.primary_rgb()))
        .unwrap_or_else(|| theme.primary_rgb());
    RawRow::KeyValue {
        icon,
        icon_color,
        key: key_str.to_string(),
        key_color,
        value,
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_module_value(
    mtype: &str,
    m: &ModuleConfig,
    cfg: &Config,
    snap: &SystemSnapshot,
    resolved_distro: &str,
    decimal: bool,
    gradient: &Gradient,
    color_mode: ColorMode,
    anim_phase: f32,
) -> Option<String> {
    let val_rgb = m
        .value_color
        .as_deref()
        .map(|s| cfg.theme.resolve_color(s, cfg.theme.text_rgb()))
        .unwrap_or_else(|| cfg.theme.text_rgb());

    let paint_val = |s: String| -> String {
        if s.contains('\x1b') {
            s
        } else {
            color_mode.paint(&s, val_rgb, &cfg.theme.value_style)
        }
    };

    match mtype {
        "os" => {
            let tpl = m.format.as_deref().unwrap_or("{name} ({arch})");
            let s = tpl
                .replace("{name}", &snap.os.pretty_name)
                .replace("{distro}", &snap.os.distro_id)
                .replace("{arch}", &snap.os.arch);
            Some(paint_val(expand_inline_tags(&s, &cfg.theme, color_mode)))
        }
        "host" => {
            let model = snap.host_model.as_ref()?;
            let tpl = m.format.as_deref().unwrap_or("{value}");
            let s = tpl.replace("{value}", model);
            Some(paint_val(expand_inline_tags(&s, &cfg.theme, color_mode)))
        }
        "kernel" => {
            if snap.kernel.is_empty() {
                return None;
            }
            let tpl = m.format.as_deref().unwrap_or("{value}");
            let s = tpl.replace("{value}", &snap.kernel);
            Some(paint_val(expand_inline_tags(&s, &cfg.theme, color_mode)))
        }
        "uptime" => {
            let up = format_uptime(snap.uptime_secs);
            let tpl = m.format.as_deref().unwrap_or("{value}");
            let s = tpl.replace("{value}", &up);
            Some(paint_val(expand_inline_tags(&s, &cfg.theme, color_mode)))
        }
        "packages" => {
            let p = snap.packages.as_ref()?;
            let tpl = m.format.as_deref().unwrap_or("{value}");
            Some(paint_val(expand_inline_tags(
                &tpl.replace("{value}", p),
                &cfg.theme,
                color_mode,
            )))
        }
        "shell" => {
            let s = snap.shell.as_ref()?;
            let tpl = m.format.as_deref().unwrap_or("{value}");
            Some(paint_val(expand_inline_tags(
                &tpl.replace("{value}", s),
                &cfg.theme,
                color_mode,
            )))
        }
        "display" | "resolution" => {
            let d = snap.display.as_ref()?;
            let tpl = m.format.as_deref().unwrap_or("{value}");
            Some(paint_val(expand_inline_tags(
                &tpl.replace("{value}", d),
                &cfg.theme,
                color_mode,
            )))
        }
        "de" => {
            let d = snap.de.as_ref()?;
            let tpl = m.format.as_deref().unwrap_or("{value}");
            Some(paint_val(expand_inline_tags(
                &tpl.replace("{value}", d),
                &cfg.theme,
                color_mode,
            )))
        }
        "wm" => {
            let w = snap.wm.as_ref()?;
            let tpl = m.format.as_deref().unwrap_or("{value}");
            Some(paint_val(expand_inline_tags(
                &tpl.replace("{value}", w),
                &cfg.theme,
                color_mode,
            )))
        }
        "terminal" => {
            let t = snap.terminal.as_ref()?;
            let tpl = m.format.as_deref().unwrap_or("{value}");
            Some(paint_val(expand_inline_tags(
                &tpl.replace("{value}", t),
                &cfg.theme,
                color_mode,
            )))
        }
        "cpu" => {
            if snap.cpu.name.is_empty() {
                return None;
            }
            let freq = snap
                .cpu
                .freq_ghz
                .map(|f| format!("{:.2} GHz", f))
                .unwrap_or_default();
            let pct = snap.cpu.usage_percent.clamp(0.0, 100.0);
            let bar = render_bar(
                pct,
                &cfg.bars,
                m.bar_width,
                m.bar_style.as_deref(),
                &cfg.theme,
                gradient,
                color_mode,
                anim_phase,
            );
            let tpl = m
                .format
                .as_deref()
                .unwrap_or("{name} ({cores}c) @ {freq} {percent}% {bar}");
            let mut s = tpl
                .replace("{name}", &snap.cpu.name)
                .replace("{cores}", &snap.cpu.cores.to_string())
                .replace("{freq}", &freq)
                .replace("{percent}", &format!("{:.0}", pct))
                .replace("{bar}", &bar);
            if freq.is_empty() {
                s = s.replace(" @  ", " ").replace("@ ", "");
            }
            Some(apply_base_text_color(
                &expand_inline_tags(&s, &cfg.theme, color_mode),
                val_rgb,
                &cfg.theme.value_style,
                color_mode,
            ))
        }
        "gpu" => {
            if snap.gpus.is_empty() {
                return None;
            }
            let joined = snap.gpus.join(", ");
            let tpl = m.format.as_deref().unwrap_or("{value}");
            Some(paint_val(expand_inline_tags(
                &tpl.replace("{value}", &joined),
                &cfg.theme,
                color_mode,
            )))
        }
        "memory" => {
            if snap.memory.total == 0 {
                return None;
            }
            let used = format_bytes(snap.memory.used, decimal);
            let total = format_bytes(snap.memory.total, decimal);
            let pct = snap.memory.percent();
            let bar = render_bar(
                pct,
                &cfg.bars,
                m.bar_width,
                m.bar_style.as_deref(),
                &cfg.theme,
                gradient,
                color_mode,
                anim_phase,
            );
            let tpl = m
                .format
                .as_deref()
                .unwrap_or("{used} / {total} ({percent}%) {bar}");
            let s = tpl
                .replace("{used}", &used)
                .replace("{total}", &total)
                .replace("{percent}", &format!("{:.0}", pct))
                .replace("{bar}", &bar);
            Some(apply_base_text_color(
                &expand_inline_tags(&s, &cfg.theme, color_mode),
                val_rgb,
                &cfg.theme.value_style,
                color_mode,
            ))
        }
        "swap" => {
            if snap.swap.total == 0 {
                return None;
            }
            let used = format_bytes(snap.swap.used, decimal);
            let total = format_bytes(snap.swap.total, decimal);
            let pct = snap.swap.percent();
            let bar = render_bar(
                pct,
                &cfg.bars,
                m.bar_width,
                m.bar_style.as_deref(),
                &cfg.theme,
                gradient,
                color_mode,
                anim_phase,
            );
            let tpl = m
                .format
                .as_deref()
                .unwrap_or("{used} / {total} ({percent}%) {bar}");
            let s = tpl
                .replace("{used}", &used)
                .replace("{total}", &total)
                .replace("{percent}", &format!("{:.0}", pct))
                .replace("{bar}", &bar);
            Some(apply_base_text_color(
                &expand_inline_tags(&s, &cfg.theme, color_mode),
                val_rgb,
                &cfg.theme.value_style,
                color_mode,
            ))
        }
        "disk" => {
            let mount_key = m.mount.as_deref().unwrap_or("/");
            let disk = snap.disks.get(mount_key).or_else(|| snap.disks.values().next())?;
            if disk.total == 0 {
                return None;
            }
            let used = format_bytes(disk.used, decimal);
            let total = format_bytes(disk.total, decimal);
            let pct = disk.percent();
            let bar = render_bar(
                pct,
                &cfg.bars,
                m.bar_width,
                m.bar_style.as_deref(),
                &cfg.theme,
                gradient,
                color_mode,
                anim_phase,
            );
            let tpl = m
                .format
                .as_deref()
                .unwrap_or("{used} / {total} ({percent}%) {bar}");
            let s = tpl
                .replace("{used}", &used)
                .replace("{total}", &total)
                .replace("{mount}", &disk.mount)
                .replace("{percent}", &format!("{:.0}", pct))
                .replace("{bar}", &bar);
            Some(apply_base_text_color(
                &expand_inline_tags(&s, &cfg.theme, color_mode),
                val_rgb,
                &cfg.theme.value_style,
                color_mode,
            ))
        }
        "battery" => {
            let b = snap.battery.as_ref()?;
            let bar = render_bar(
                b.percent,
                &cfg.bars,
                m.bar_width,
                m.bar_style.as_deref(),
                &cfg.theme,
                gradient,
                color_mode,
                anim_phase,
            );
            let tpl = m
                .format
                .as_deref()
                .unwrap_or("{percent}% [{status}] {bar}");
            let s = tpl
                .replace("{percent}", &format!("{:.0}", b.percent))
                .replace("{status}", &b.status)
                .replace("{bar}", &bar);
            Some(apply_base_text_color(
                &expand_inline_tags(&s, &cfg.theme, color_mode),
                val_rgb,
                &cfg.theme.value_style,
                color_mode,
            ))
        }
        "temperature" => {
            let c = snap.temperature_c?;
            let (val, unit) = if cfg.general.temp_unit.eq_ignore_ascii_case("F") {
                (c * 9.0 / 5.0 + 32.0, "°F")
            } else {
                (c, "°C")
            };
            let temp_rgb = if c >= 80.0 {
                cfg.theme.danger_rgb()
            } else if c >= 65.0 {
                cfg.theme.warning_rgb()
            } else {
                cfg.theme.success_rgb()
            };
            let formatted = format!("{:.1}{}", val, unit);
            Some(color_mode.paint(&formatted, temp_rgb, "bold"))
        }
        "loadavg" => {
            let la = snap.loadavg.as_ref()?;
            Some(paint_val(la.clone()))
        }
        "local_ip" => {
            let ip = snap.local_ip.as_ref()?;
            Some(paint_val(ip.clone()))
        }
        "locale" => {
            let loc = snap.locale.as_ref()?;
            Some(paint_val(loc.clone()))
        }
        "datetime" => {
            let fmt = m.date_format.as_deref().unwrap_or("%Y-%m-%d %H:%M:%S");
            let now = Local::now().format(fmt).to_string();
            Some(paint_val(now))
        }
        "command" => {
            let cmd = m.cmd.as_ref()?;
            let out = snap.command_outputs.get(cmd)?;
            let tpl = m.format.as_deref().unwrap_or("{value}");
            let s = expand_global_vars(&tpl.replace("{value}", out), snap, resolved_distro);
            Some(paint_val(expand_inline_tags(&s, &cfg.theme, color_mode)))
        }
        _ => None,
    }
}

fn apply_base_text_color(s: &str, rgb: Rgb, style: &str, color_mode: ColorMode) -> String {
    if color_mode == ColorMode::None {
        return s.to_string();
    }
    let mut prefix = String::new();
    color_mode.write_style(&mut prefix, style);
    color_mode.write_fg(&mut prefix, rgb);
    let mut out = String::with_capacity(s.len() + prefix.len() + 8);
    out.push_str(&prefix);
    out.push_str(&s.replace("\x1b[0m", &format!("\x1b[0m{}", prefix)));
    color_mode.write_reset(&mut out);
    out
}

fn render_color_swatches(m: &ModuleConfig, color_mode: ColorMode) -> String {
    let style = m
        .palette_style
        .as_deref()
        .unwrap_or("circles")
        .trim()
        .to_ascii_lowercase();
    let count = m.palette_count.unwrap_or(8).clamp(4, 16);
    let sym = match style.as_str() {
        "blocks" => "███",
        "pills" => "━━━ ",
        "diamonds" => "◆ ",
        "hearts" => "♥ ",
        "bars" => "▉ ",
        "custom" => m.palette_symbol.as_deref().unwrap_or("● "),
        _ => "● ", // circles
    };

    const SWATCH_RGBS: [Rgb; 16] = [
        Rgb::new(65, 72, 104),
        Rgb::new(247, 118, 142),
        Rgb::new(158, 206, 106),
        Rgb::new(224, 175, 104),
        Rgb::new(122, 162, 247),
        Rgb::new(187, 154, 247),
        Rgb::new(125, 207, 255),
        Rgb::new(192, 202, 245),
        Rgb::new(86, 95, 137),
        Rgb::new(255, 137, 157),
        Rgb::new(178, 232, 128),
        Rgb::new(245, 200, 125),
        Rgb::new(148, 185, 255),
        Rgb::new(210, 178, 255),
        Rgb::new(155, 226, 255),
        Rgb::new(240, 244, 255),
    ];

    let mut out = String::with_capacity(count * 24);
    for &rgb in SWATCH_RGBS.iter().take(count) {
        color_mode.write_fg(&mut out, rgb);
        out.push_str(sym);
    }
    color_mode.write_reset(&mut out);
    out.trim_end().to_string()
}

pub fn expand_global_vars(s: &str, snap: &SystemSnapshot, resolved_distro: &str) -> String {
    if !s.contains('{') {
        return s.to_string();
    }
    let mut out = s
        .replace("{user}", &snap.user)
        .replace("{host}", &snap.host)
        .replace("{os_name}", &snap.os.pretty_name)
        .replace("{distro}", resolved_distro)
        .replace("{arch}", &snap.os.arch)
        .replace("{kernel}", &snap.kernel)
        .replace("{uptime}", &format_uptime(snap.uptime_secs));
    if out.contains("{time}") || out.contains("{date}") {
        let now = Local::now();
        if out.contains("{time}") {
            out = out.replace("{time}", &now.format("%H:%M:%S").to_string());
        }
        if out.contains("{date}") {
            out = out.replace("{date}", &now.format("%Y-%m-%d").to_string());
        }
    }
    out
}

/// Expands inline color/style tags inside format strings:
/// `{#RRGGBB}`, `{primary}`, `{secondary}`, `{accent}`, `{text}`, `{muted}`,
/// `{success}`, `{warning}`, `{danger}`, `{bold}`, `{italic}`, `{dim}`, `{underline}`, `{reset}`
pub fn expand_inline_tags(s: &str, theme: &ThemeConfig, color_mode: ColorMode) -> String {
    let mut out = String::with_capacity(s.len() + 32);
    let mut rest = s;
    let mut used_ansi = false;

    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('}') {
            let tag = &after_open[..close];
            let lower = tag.trim().to_ascii_lowercase();
            let handled = match lower.as_str() {
                "reset" | "/" => {
                    color_mode.write_reset(&mut out);
                    true
                }
                "bold" | "italic" | "dim" | "underline" | "reverse" | "strike" => {
                    color_mode.write_style(&mut out, &lower);
                    used_ansi = true;
                    true
                }
                "primary" | "secondary" | "accent" | "text" | "muted" | "border" | "success"
                | "warning" | "danger" => {
                    let c = theme.resolve_color(&lower, theme.text_rgb());
                    color_mode.write_fg(&mut out, c);
                    used_ansi = true;
                    true
                }
                _ if tag.starts_with('#') => {
                    if let Some(c) = Rgb::parse(tag) {
                        color_mode.write_fg(&mut out, c);
                        used_ansi = true;
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            };

            if !handled {
                out.push('{');
                out.push_str(tag);
                out.push('}');
            }
            rest = &after_open[close + 1..];
        } else {
            out.push_str(&rest[open..]);
            rest = "";
        }
    }
    out.push_str(rest);
    if used_ansi {
        color_mode.write_reset(&mut out);
    }
    out
}

fn eval_condition(cond: &str) -> bool {
    let current_os = std::env::consts::OS; // "linux", "windows", "macos"
    let c = cond.trim().to_ascii_lowercase();
    if let Some((lhs, rhs)) = c.split_once("==") {
        if lhs.trim() == "os" {
            return current_os == rhs.trim().trim_matches('"').trim_matches('\'');
        }
    }
    if let Some((lhs, rhs)) = c.split_once("!=") {
        if lhs.trim() == "os" {
            return current_os != rhs.trim().trim_matches('"').trim_matches('\'');
        }
    }
    true
}

fn default_meta(mtype: &str, nerd_fonts: bool) -> (&'static str, &'static str, &'static str) {
    match mtype {
        "os" => (if nerd_fonts { "󰌽" } else { "◆" }, "OS", "primary"),
        "host" => (if nerd_fonts { "󰇅" } else { "◈" }, "Host", "secondary"),
        "kernel" => (if nerd_fonts { "󰒋" } else { "▸" }, "Kernel", "accent"),
        "uptime" => (if nerd_fonts { "󰅐" } else { "◷" }, "Uptime", "success"),
        "packages" => (if nerd_fonts { "󰏖" } else { "▪" }, "Packages", "warning"),
        "shell" => (if nerd_fonts { "" } else { "❯" }, "Shell", "primary"),
        "display" | "resolution" => (if nerd_fonts { "󰍹" } else { "▭" }, "Display", "accent"),
        "de" => (if nerd_fonts { "󰧨" } else { "❖" }, "DE", "secondary"),
        "wm" => (if nerd_fonts { "" } else { "⊞" }, "WM", "secondary"),
        "terminal" => (if nerd_fonts { "" } else { "▸" }, "Terminal", "accent"),
        "cpu" => (if nerd_fonts { "" } else { "▣" }, "CPU", "primary"),
        "gpu" => (if nerd_fonts { "󰢮" } else { "▦" }, "GPU", "secondary"),
        "memory" => (if nerd_fonts { "󰍛" } else { "▤" }, "Memory", "accent"),
        "swap" => (if nerd_fonts { "󰓡" } else { "⇄" }, "Swap", "muted"),
        "disk" => (if nerd_fonts { "󰋊" } else { "◧" }, "Disk", "warning"),
        "battery" => (if nerd_fonts { "󰁹" } else { "▮" }, "Battery", "success"),
        "temperature" => (if nerd_fonts { "" } else { "△" }, "Temp", "danger"),
        "loadavg" => (if nerd_fonts { "󰊚" } else { "≈" }, "Load", "accent"),
        "local_ip" => (if nerd_fonts { "󰩟" } else { "◎" }, "Local IP", "primary"),
        "locale" => (if nerd_fonts { "󰗊" } else { "◌" }, "Locale", "muted"),
        "datetime" => (if nerd_fonts { "󰃰" } else { "◷" }, "Time", "accent"),
        "command" => (if nerd_fonts { "󰆍" } else { "❯" }, "Cmd", "secondary"),
        _ => (if nerd_fonts { "✦" } else { "•" }, "Info", "primary"),
    }
}
