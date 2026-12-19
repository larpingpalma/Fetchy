use crate::color::{ColorMode, Gradient};
use crate::config::LogoConfig;
use crate::logo::spin3d::sample_effect_color;

/// Renders a clean, centered 2D Y-axis spinning ASCII logo!
/// Trims common leading whitespace so the spin axis stays dead-center,
/// applies smooth horizontal foreshortening + subtle edge shading,
/// and mirrors ASCII glyphs (or displays optional `backside_text`) on the reverse face.
pub fn render_spin2d_frame(
    ascii: &str,
    cfg: &LogoConfig,
    gradient: &Gradient,
    color_mode: ColorMode,
    elapsed_secs: f32,
    speed_mult: f32,
) -> Vec<String> {
    let trimmed = trim_blank_edges(ascii);
    if trimmed.is_empty() {
        return Vec::new();
    }

    // Strip shared leading indent so the rotation axis passes through the true visual center
    let min_indent = trimmed
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().take_while(|c| *c == ' ').count())
        .min()
        .unwrap_or(0);

    let raw_lines: Vec<Vec<char>> = trimmed
        .into_iter()
        .map(|l| l.chars().skip(min_indent).collect())
        .collect();

    let h = raw_lines.len();
    let max_w = raw_lines
        .iter()
        .map(|r| {
            r.iter()
                .rposition(|c| !c.is_whitespace())
                .map(|i| i + 1)
                .unwrap_or(0)
        })
        .max()
        .unwrap_or(1)
        .max(1);

    let t = elapsed_secs * cfg.spin_speed * speed_mult;
    let angle = t * 0.72;
    let cos_a = angle.cos();
    let facing_back = cos_a < 0.0;
    let scale_x = cos_a.abs();
    // Subtle, clean lighting falloff as the flat logo angles away from the viewer
    let shade = 0.58 + 0.42 * scale_x;
    let effect = cfg.effect.trim().to_ascii_lowercase();
    let phase = t * 0.30;

    // Optional backside art
    let back_lines: Option<Vec<Vec<char>>> = if facing_back && !cfg.backside_text.trim().is_empty() {
        let bt = trim_blank_edges(&cfg.backside_text);
        let bi = bt
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.chars().take_while(|c| *c == ' ').count())
            .min()
            .unwrap_or(0);
        Some(bt.into_iter().map(|l| l.chars().skip(bi).collect()).collect())
    } else {
        None
    };

    let target_w = ((max_w as f32 * scale_x).round() as usize).max(1);
    let pad_left = (max_w.saturating_sub(target_w)) / 2;
    let pad_right = max_w.saturating_sub(target_w + pad_left);
    let edge_on = scale_x < 0.06;

    let mut out = Vec::with_capacity(h);
    for r in 0..h {
        let mut line = String::with_capacity(max_w * 12);
        for _ in 0..pad_left {
            line.push(' ');
        }

        let src_row: &[char] = if let Some(ref bl) = back_lines {
            let offset = h.saturating_sub(bl.len()) / 2;
            if r >= offset && r - offset < bl.len() {
                &bl[r - offset]
            } else {
                &[]
            }
        } else {
            &raw_lines[r]
        };

        let v = if h <= 1 { 0.5 } else { r as f32 / (h - 1) as f32 };

        // Crisp thin vertical edge when passing cleanly through 90° / 270°
        if edge_on {
            let has_ink = src_row.iter().any(|c| !c.is_whitespace());
            if has_ink {
                let c = sample_effect_color(&effect, gradient, 0.5, v, t, phase).scale(0.85);
                color_mode.write_fg(&mut line, c);
                line.push('│');
                color_mode.write_reset(&mut line);
            } else {
                line.push(' ');
            }
            for _ in 0..pad_right {
                line.push(' ');
            }
            out.push(line);
            continue;
        }

        let src_len = if back_lines.is_some() {
            src_row.len().max(1)
        } else {
            max_w
        };

        let mut last_rgb = None;
        for c in 0..target_w {
            let u = if target_w <= 1 {
                0.5
            } else {
                c as f32 / (target_w - 1) as f32
            };
            let sample_u = if facing_back && back_lines.is_none() {
                1.0 - u
            } else {
                u
            };
            let src_idx = ((sample_u * (src_len.saturating_sub(1)) as f32).round() as usize)
                .min(src_len.saturating_sub(1));
            let mut ch = src_row.get(src_idx).copied().unwrap_or(' ');
            if facing_back && back_lines.is_none() {
                ch = mirror_ascii_char(ch);
            }

            if ch == ' ' {
                if last_rgb.is_some() {
                    color_mode.write_reset(&mut line);
                    last_rgb = None;
                }
                line.push(' ');
            } else {
                let base = sample_effect_color(&effect, gradient, u, v, t, phase);
                let rgb = base.scale(shade);
                if last_rgb != Some(rgb) {
                    color_mode.write_fg(&mut line, rgb);
                    last_rgb = Some(rgb);
                }
                line.push(ch);
            }
        }
        if last_rgb.is_some() {
            color_mode.write_reset(&mut line);
        }
        for _ in 0..pad_right {
            line.push(' ');
        }
        out.push(line);
    }

    out
}

pub fn trim_blank_edges(s: &str) -> Vec<&str> {
    let lines: Vec<&str> = s.lines().collect();
    let start = lines
        .iter()
        .position(|l| !l.trim().is_empty())
        .unwrap_or(lines.len());
    let end = lines
        .iter()
        .rposition(|l| !l.trim().is_empty())
        .map(|i| i + 1)
        .unwrap_or(start);
    if start >= end {
        Vec::new()
    } else {
        lines[start..end].to_vec()
    }
}

fn mirror_ascii_char(c: char) -> char {
    match c {
        '/' => '\\',
        '\\' => '/',
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '╭' => '╮',
        '╮' => '╭',
        '╰' => '╯',
        '╯' => '╰',
        '▟' => '▙',
        '▙' => '▟',
        '▛' => '▜',
        '▜' => '▛',
        '▗' => '▖',
        '▖' => '▗',
        '▝' => '▘',
        '▘' => '▝',
        _ => c,
    }
}
