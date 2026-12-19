pub mod border;
pub mod loop_runner;

use crate::color::{
    ColorMode, pad_visible_center, pad_visible_left, pad_visible_right, truncate_visible,
    visible_width,
};
use crate::config::Config;
use crate::logo::LogoEngine;
use crate::modules::{expand_global_vars, render_modules};
use crate::render::border::{BorderChars, BorderPaint, wrap_box};
use crate::sys::SystemSnapshot;

pub struct RenderedFrame {
    pub lines: Vec<String>,
    pub raw_overlay: Option<GraphicsOverlay>,
}

pub struct GraphicsOverlay {
    pub payload: String,
    pub col: usize,
    pub row: usize,
}

/// Composes a single complete frame: Logo + Info Modules + Columns + Padding + Borders + Margins!
pub fn compose_frame(
    cfg: &Config,
    snap: &SystemSnapshot,
    logo_engine: &LogoEngine,
    color_mode: ColorMode,
    elapsed_secs: f32,
    term_width: usize,
) -> RenderedFrame {
    let gradient = cfg.theme.gradient();
    let anim_phase = if cfg.theme.gradient_animate {
        elapsed_secs * cfg.animation.speed * 0.25
    } else {
        0.0
    };

    let resolved_distro = logo_engine.resolved_distro();
    let caption = expand_global_vars(&cfg.logo.caption, snap, resolved_distro);
    let rendered_logo = logo_engine.render(cfg, color_mode, elapsed_secs, &caption);
    let mut info_lines = render_modules(cfg, snap, resolved_distro, color_mode, anim_phase);

    // Optional 2-column info layout!
    if cfg.layout.columns >= 2 && info_lines.len() >= 6 {
        info_lines = pack_two_columns(&info_lines, cfg.layout.column_gap);
    }

    let border_chars = BorderChars::from_config(&cfg.border);
    let border_target = cfg.border.target.trim().to_ascii_lowercase();
    let border_paint = BorderPaint::from_config(&cfg.border, &cfg.theme, &gradient, anim_phase);

    let title = expand_global_vars(&cfg.border.title, snap, resolved_distro);
    let footer = expand_global_vars(&cfg.border.footer, snap, resolved_distro);

    let mut logo_lines = rendered_logo.lines;
    let mut logo_w = rendered_logo.width;
    let mut info_w = info_lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);

    let mut overlay_col = 0usize;
    let mut overlay_row = 0usize;

    // Optional per-panel borders (`target = "panels"`, `"info"`, or `"logo"`)
    if let Some(ref bchars) = border_chars {
        if (border_target == "panels" || border_target == "logo") && !logo_lines.is_empty() {
            let padded_logo = apply_inner_pad(&logo_lines, logo_w, 0, 1, 0, 1);
            logo_w += 2;
            logo_lines = wrap_box(
                &padded_logo,
                logo_w,
                bchars,
                &border_paint,
                &cfg.theme,
                color_mode,
                if border_target == "logo" { &title } else { "" },
                &cfg.border.title_align,
                "",
                &cfg.border.footer_align,
                None,
                None,
            );
            logo_w += 2;
            overlay_col += 2;
            overlay_row += 1;
        }
        if border_target == "panels" || border_target == "info" {
            let (pt, pr, pb, pl) = cfg.layout.padding_trbl();
            let padded_info = apply_inner_pad(&info_lines, info_w, pt, pr, pb, pl);
            info_w += pl + pr;
            info_lines = wrap_box(
                &padded_info,
                info_w,
                bchars,
                &border_paint,
                &cfg.theme,
                color_mode,
                &title,
                &cfg.border.title_align,
                &footer,
                &cfg.border.footer_align,
                None,
                None,
            );
            info_w += 2;
        }
    }

    let pos = cfg.layout.position.trim().to_ascii_lowercase();
    let has_logo = !logo_lines.is_empty() && pos != "none";
    let (pad_t, pad_r, pad_b, pad_l) = if border_target == "panels" || border_target == "info" {
        (0, 0, 0, 0)
    } else {
        cfg.layout.padding_trbl()
    };

    let use_outer_border = border_chars.is_some() && border_target == "outer";
    let use_divider = use_outer_border && cfg.border.divider && has_logo;
    let gap = cfg.layout.gap;

    let (body_lines, body_w, split_col, split_row) = if !has_logo {
        let padded = apply_inner_pad(&info_lines, info_w, pad_t, pad_r, pad_b, pad_l);
        (padded, info_w + pad_l + pad_r, None, None)
    } else if pos == "top" || pos == "bottom" {
        let inner_w = logo_w.max(info_w);
        let h_align = cfg.layout.horizontal_align.trim().to_ascii_lowercase();
        let align_line = |s: &str, w: usize| -> String {
            match h_align.as_str() {
                "left" => pad_visible_right(s, w),
                "right" => pad_visible_left(s, w),
                _ => pad_visible_center(s, w),
            }
        };
        let aligned_logo: Vec<String> = logo_lines.iter().map(|l| align_line(l, inner_w)).collect();
        let aligned_info: Vec<String> = info_lines.iter().map(|l| align_line(l, inner_w)).collect();

        let mut combined = Vec::new();
        let mut s_row = None;
        if pos == "top" {
            let logo_left_off = match h_align.as_str() {
                "left" => 0,
                "right" => inner_w.saturating_sub(logo_w),
                _ => inner_w.saturating_sub(logo_w) / 2,
            };
            overlay_col += pad_l + logo_left_off;
            overlay_row += pad_t;
            combined.extend(aligned_logo);
            if use_divider {
                s_row = Some(combined.len() + pad_t);
                combined.push(String::new());
            } else {
                for _ in 0..gap.min(3) {
                    combined.push(" ".repeat(inner_w));
                }
            }
            combined.extend(aligned_info);
        } else {
            combined.extend(aligned_info);
            if use_divider {
                s_row = Some(combined.len() + pad_t);
                combined.push(String::new());
            } else {
                for _ in 0..gap.min(3) {
                    combined.push(" ".repeat(inner_w));
                }
            }
            let logo_left_off = match h_align.as_str() {
                "left" => 0,
                "right" => inner_w.saturating_sub(logo_w),
                _ => inner_w.saturating_sub(logo_w) / 2,
            };
            overlay_col += pad_l + logo_left_off;
            overlay_row += pad_t + combined.len();
            combined.extend(aligned_logo);
        }
        let padded = apply_inner_pad(&combined, inner_w, pad_t, pad_r, pad_b, pad_l);
        (padded, inner_w + pad_l + pad_r, None, s_row)
    } else {
        // Side-by-side ("left" or "right")
        let total_h = logo_lines.len().max(info_lines.len());
        let (logo_voff, info_voff) = compute_v_offsets(
            logo_lines.len(),
            info_lines.len(),
            total_h,
            &cfg.layout.vertical_align,
        );

        let logo_right = pos == "right";
        let div_pad_l = (gap / 2).max(1);
        let div_pad_r = (gap - div_pad_l).max(1);
        let sep_w = if use_divider {
            div_pad_l + 1 + div_pad_r
        } else {
            gap
        };
        let content_w = logo_w + sep_w + info_w;
        let full_w = content_w + pad_l + pad_r;
        let total_box_h = total_h + pad_t + pad_b + 2;

        let s_col = if use_divider {
            if logo_right {
                Some(pad_l + info_w + div_pad_l)
            } else {
                Some(pad_l + logo_w + div_pad_l)
            }
        } else {
            None
        };

        overlay_row += pad_t + logo_voff;
        overlay_col += if logo_right {
            pad_l + info_w + sep_w
        } else {
            pad_l
        };

        let mut rows = Vec::with_capacity(total_h + pad_t + pad_b);
        let blank_logo = " ".repeat(logo_w);
        let blank_info = " ".repeat(info_w);

        let build_sep = |row_idx: usize| -> String {
            if use_divider {
                if let Some(ref bchars) = border_chars {
                    let sx = s_col.unwrap_or(0) + 1;
                    let sy = row_idx + 1;
                    let c = border_paint.color_at(sx, sy, full_w + 2, total_box_h);
                    return format!(
                        "{}{}{}",
                        " ".repeat(div_pad_l),
                        color_mode.paint(&bchars.v, c, ""),
                        " ".repeat(div_pad_r)
                    );
                }
            }
            " ".repeat(sep_w)
        };

        for r in 0..pad_t {
            let sep = build_sep(r);
            let line = if logo_right {
                format!("{}{}{}{}{}", " ".repeat(pad_l), blank_info, sep, blank_logo, " ".repeat(pad_r))
            } else {
                format!("{}{}{}{}{}", " ".repeat(pad_l), blank_logo, sep, blank_info, " ".repeat(pad_r))
            };
            rows.push(line);
        }

        for r in 0..total_h {
            let l_str = if r >= logo_voff && r - logo_voff < logo_lines.len() {
                pad_visible_right(&logo_lines[r - logo_voff], logo_w)
            } else {
                blank_logo.clone()
            };
            let i_str = if r >= info_voff && r - info_voff < info_lines.len() {
                pad_visible_right(&info_lines[r - info_voff], info_w)
            } else {
                blank_info.clone()
            };
            let sep = build_sep(pad_t + r);
            let line = if logo_right {
                format!("{}{}{}{}{}", " ".repeat(pad_l), i_str, sep, l_str, " ".repeat(pad_r))
            } else {
                format!("{}{}{}{}{}", " ".repeat(pad_l), l_str, sep, i_str, " ".repeat(pad_r))
            };
            rows.push(line);
        }

        for r in 0..pad_b {
            let sep = build_sep(pad_t + total_h + r);
            let line = if logo_right {
                format!("{}{}{}{}{}", " ".repeat(pad_l), blank_info, sep, blank_logo, " ".repeat(pad_r))
            } else {
                format!("{}{}{}{}{}", " ".repeat(pad_l), blank_logo, sep, blank_info, " ".repeat(pad_r))
            };
            rows.push(line);
        }

        (rows, full_w, s_col, None)
    };

    let mut final_lines = if use_outer_border {
        overlay_col += 1;
        overlay_row += 1;
        wrap_box(
            &body_lines,
            body_w,
            border_chars.as_ref().unwrap(),
            &border_paint,
            &cfg.theme,
            color_mode,
            &title,
            &cfg.border.title_align,
            &footer,
            &cfg.border.footer_align,
            split_col,
            split_row,
        )
    } else {
        body_lines
    };

    // Apply outer margin
    let (mt, _mr, mb, ml) = cfg.layout.margin_trbl();
    if ml > 0 {
        let prefix = " ".repeat(ml);
        for l in &mut final_lines {
            *l = format!("{}{}", prefix, l);
        }
        overlay_col += ml;
    }
    if mt > 0 {
        let mut with_top = vec![String::new(); mt];
        with_top.extend(final_lines);
        final_lines = with_top;
        overlay_row += mt;
    }
    for _ in 0..mb {
        final_lines.push(String::new());
    }

    // Clamp to max_width or terminal width so lines never wrap awkwardly
    let effective_max = if cfg.layout.max_width > 0 {
        cfg.layout.max_width.min(term_width.max(20))
    } else {
        term_width.max(20)
    };
    for l in &mut final_lines {
        if visible_width(l) > effective_max {
            *l = truncate_visible(l, effective_max);
        }
    }

    let raw_overlay = rendered_logo.raw_overlay.map(|payload| GraphicsOverlay {
        payload,
        col: overlay_col,
        row: overlay_row,
    });

    RenderedFrame {
        lines: final_lines,
        raw_overlay,
    }
}

fn compute_v_offsets(
    logo_h: usize,
    info_h: usize,
    total_h: usize,
    align: &str,
) -> (usize, usize) {
    match align.trim().to_ascii_lowercase().as_str() {
        "top" => (0, 0),
        "bottom" => (total_h - logo_h, total_h - info_h),
        _ => ((total_h - logo_h) / 2, (total_h - info_h) / 2),
    }
}

fn apply_inner_pad(
    lines: &[String],
    width: usize,
    pt: usize,
    pr: usize,
    pb: usize,
    pl: usize,
) -> Vec<String> {
    let full_w = width + pl + pr;
    let mut out = Vec::with_capacity(lines.len() + pt + pb);
    for _ in 0..pt {
        out.push(" ".repeat(full_w));
    }
    let lpad = " ".repeat(pl);
    let rpad = " ".repeat(pr);
    for l in lines {
        out.push(format!("{}{}{}", lpad, pad_visible_right(l, width), rpad));
    }
    for _ in 0..pb {
        out.push(" ".repeat(full_w));
    }
    out
}

fn pack_two_columns(lines: &[String], gap: usize) -> Vec<String> {
    // Keep header (first 2 lines: title + separator) full-width if present, split remaining into 2 columns
    let header_len = if lines.len() > 4 { 2 } else { 0 };
    let (head, body) = lines.split_at(header_len);
    let mid = body.len().div_ceil(2);
    let (left, right) = body.split_at(mid);

    let left_w = left.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let spacer = " ".repeat(gap.max(2));

    let mut out = Vec::with_capacity(head.len() + left.len());
    out.extend_from_slice(head);
    for i in 0..left.len() {
        let l = pad_visible_right(&left[i], left_w);
        if let Some(r) = right.get(i) {
            out.push(format!("{}{}{}", l, spacer, r));
        } else {
            out.push(l);
        }
    }
    out
}
