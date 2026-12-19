use crate::color::{ColorMode, Gradient};
use crate::config::{BarConfig, ThemeConfig};

/// Renders a richly styled progress bar for any 0..=100 percentage.
pub fn render_bar(
    percent: f32,
    bar_cfg: &BarConfig,
    width_override: Option<usize>,
    style_override: Option<&str>,
    theme: &ThemeConfig,
    gradient: &Gradient,
    color_mode: ColorMode,
    anim_phase: f32,
) -> String {
    let pct = percent.clamp(0.0, 100.0);
    let width = width_override.unwrap_or(bar_cfg.width).clamp(4, 60);
    let style = style_override
        .unwrap_or(&bar_cfg.style)
        .trim()
        .to_ascii_lowercase();

    let (default_filled, default_empty, default_lcap, default_rcap) = match style.as_str() {
        "blocks" => ("█", "░", "", ""),
        "line" => ("━", "─", "", ""),
        "dots" => ("●", "○", "", ""),
        "braille" => ("⣿", "⣀", "", ""),
        "ascii" => ("#", "-", "[", "]"),
        "custom" => (
            bar_cfg.filled.as_str(),
            bar_cfg.empty.as_str(),
            bar_cfg.left_cap.as_str(),
            bar_cfg.right_cap.as_str(),
        ),
        _ => ("█", "░", "", ""), // "smooth"
    };

    let lcap = if !bar_cfg.left_cap.is_empty() && style != "custom" {
        bar_cfg.left_cap.as_str()
    } else {
        default_lcap
    };
    let rcap = if !bar_cfg.right_cap.is_empty() && style != "custom" {
        bar_cfg.right_cap.as_str()
    } else {
        default_rcap
    };

    let fill_color_mode = bar_cfg.color_mode.trim().to_ascii_lowercase();
    let threshold_rgb = if pct >= bar_cfg.high_threshold {
        theme.danger_rgb()
    } else if pct >= bar_cfg.low_threshold {
        theme.warning_rgb()
    } else {
        theme.success_rgb()
    };
    let empty_rgb = theme.muted_rgb();

    let exact_fill = (pct / 100.0) * width as f32;
    let full_cells = (exact_fill.floor() as usize).min(width);
    let frac = exact_fill - full_cells as f32;

    const SMOOTH_PARTS: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];

    let mut out = String::with_capacity(width * 18 + 32);
    if !lcap.is_empty() {
        color_mode.write_fg(&mut out, theme.muted_rgb());
        out.push_str(lcap);
        color_mode.write_reset(&mut out);
    }

    for i in 0..width {
        let cell_rgb = match fill_color_mode.as_str() {
            "gradient" => {
                let t = if width <= 1 {
                    0.0
                } else {
                    i as f32 / (width - 1) as f32
                };
                gradient.sample_cyclic(t + anim_phase)
            }
            "solid" => theme.primary_rgb(),
            _ => threshold_rgb,
        };

        if i < full_cells {
            color_mode.write_fg(&mut out, cell_rgb);
            if i + 1 == full_cells && !bar_cfg.head.is_empty() && full_cells < width {
                out.push_str(&bar_cfg.head);
            } else {
                out.push_str(default_filled);
            }
        } else if i == full_cells && style == "smooth" && frac >= 0.125 {
            let sub_idx = ((frac * 8.0).floor() as usize).clamp(1, 7);
            color_mode.write_fg(&mut out, cell_rgb);
            out.push(SMOOTH_PARTS[sub_idx]);
        } else {
            color_mode.write_fg(&mut out, empty_rgb);
            out.push_str(default_empty);
        }
    }

    color_mode.write_reset(&mut out);

    if !rcap.is_empty() {
        color_mode.write_fg(&mut out, theme.muted_rgb());
        out.push_str(rcap);
        color_mode.write_reset(&mut out);
    }

    if bar_cfg.show_percent {
        out.push(' ');
        out.push_str(&color_mode.paint(&format!("{:.0}%", pct), threshold_rgb, "bold"));
    }

    out
}
