use crate::color::{ColorMode, Gradient, Rgb, pad_visible_right, visible_width};
use crate::config::{BorderConfig, ThemeConfig};

pub const BORDER_STYLES: &[&str] = &[
    "rounded", "single", "double", "heavy", "dashed", "ascii", "block", "none",
];

#[derive(Debug, Clone)]
pub struct BorderChars {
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

impl BorderChars {
    pub fn from_config(cfg: &BorderConfig) -> Option<Self> {
        match cfg.style.trim().to_ascii_lowercase().as_str() {
            "none" | "off" => None,
            "single" => Some(Self::from_strs("┌", "┐", "└", "┘", "─", "│", "┬", "┴", "├", "┤")),
            "double" => Some(Self::from_strs("╔", "╗", "╚", "╝", "═", "║", "╦", "╩", "╠", "╣")),
            "heavy" | "thick" => Some(Self::from_strs("┏", "┓", "┗", "┛", "━", "┃", "┳", "┻", "┣", "┫")),
            "dashed" => Some(Self::from_strs("╭", "╮", "╰", "╯", "┄", "┆", "┬", "┴", "├", "┤")),
            "ascii" => Some(Self::from_strs("+", "+", "+", "+", "-", "|", "+", "+", "+", "+")),
            "block" => Some(Self::from_strs("▛", "▜", "▙", "▟", "▀", "█", "▀", "▄", "█", "█")),
            "custom" => Some(Self {
                tl: cfg.custom_chars.tl.clone(),
                tr: cfg.custom_chars.tr.clone(),
                bl: cfg.custom_chars.bl.clone(),
                br: cfg.custom_chars.br.clone(),
                h: cfg.custom_chars.h.clone(),
                v: cfg.custom_chars.v.clone(),
                tm: cfg.custom_chars.tm.clone(),
                bm: cfg.custom_chars.bm.clone(),
                lm: cfg.custom_chars.lm.clone(),
                rm: cfg.custom_chars.rm.clone(),
            }),
            _ => Some(Self::from_strs("╭", "╮", "╰", "╯", "─", "│", "┬", "┴", "├", "┤")), // rounded
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn from_strs(
        tl: &str,
        tr: &str,
        bl: &str,
        br: &str,
        h: &str,
        v: &str,
        tm: &str,
        bm: &str,
        lm: &str,
        rm: &str,
    ) -> Self {
        Self {
            tl: tl.into(),
            tr: tr.into(),
            bl: bl.into(),
            br: br.into(),
            h: h.into(),
            v: v.into(),
            tm: tm.into(),
            bm: bm.into(),
            lm: lm.into(),
            rm: rm.into(),
        }
    }
}

pub enum BorderPaint<'a> {
    Solid(Rgb),
    Gradient {
        grad: &'a Gradient,
        angle: f32,
        phase: f32,
    },
}

impl<'a> BorderPaint<'a> {
    pub fn from_config(
        border_cfg: &BorderConfig,
        theme: &ThemeConfig,
        grad: &'a Gradient,
        phase: f32,
    ) -> Self {
        if border_cfg.color.trim().eq_ignore_ascii_case("gradient") {
            Self::Gradient {
                grad,
                angle: theme.gradient_angle,
                phase,
            }
        } else {
            Self::Solid(theme.resolve_color(&border_cfg.color, theme.border_rgb()))
        }
    }

    pub fn color_at(&self, x: usize, y: usize, w: usize, h: usize) -> Rgb {
        match self {
            Self::Solid(rgb) => *rgb,
            Self::Gradient { grad, angle, phase } => grad.sample_2d(x, y, w, h, *angle, *phase),
        }
    }
}

/// Wraps a rectangular grid of already-rendered lines in a styled box with optional title,
/// footer, and an optional vertical divider column (`split_col`) or horizontal divider row (`split_row`).
#[allow(clippy::too_many_arguments)]
pub fn wrap_box(
    inner_lines: &[String],
    inner_width: usize,
    chars: &BorderChars,
    paint: &BorderPaint<'_>,
    theme: &ThemeConfig,
    color_mode: ColorMode,
    title: &str,
    title_align: &str,
    footer: &str,
    footer_align: &str,
    split_col: Option<usize>,
    split_row: Option<usize>,
) -> Vec<String> {
    let total_w = inner_width + 2;
    let total_h = inner_lines.len() + 2;
    let mut out = Vec::with_capacity(total_h);

    // Top border
    out.push(build_horizontal_edge(
        0,
        total_w,
        total_h,
        &chars.tl,
        &chars.h,
        &chars.tr,
        &chars.tm,
        split_col,
        title,
        title_align,
        paint,
        theme,
        color_mode,
    ));

    // Middle lines
    for (i, line) in inner_lines.iter().enumerate() {
        let y = i + 1;
        if split_row == Some(i) {
            out.push(build_horizontal_edge(
                y,
                total_w,
                total_h,
                &chars.lm,
                &chars.h,
                &chars.rm,
                &chars.h,
                None,
                "",
                "left",
                paint,
                theme,
                color_mode,
            ));
            continue;
        }
        let left_c = paint.color_at(0, y, total_w, total_h);
        let right_c = paint.color_at(total_w.saturating_sub(1), y, total_w, total_h);
        let left = color_mode.paint(&chars.v, left_c, "");
        let right = color_mode.paint(&chars.v, right_c, "");
        let padded = pad_visible_right(line, inner_width);
        out.push(format!("{}{}{}", left, padded, right));
    }

    // Bottom border
    out.push(build_horizontal_edge(
        total_h.saturating_sub(1),
        total_w,
        total_h,
        &chars.bl,
        &chars.h,
        &chars.br,
        &chars.bm,
        split_col,
        footer,
        footer_align,
        paint,
        theme,
        color_mode,
    ));

    out
}

#[allow(clippy::too_many_arguments)]
fn build_horizontal_edge(
    y: usize,
    total_w: usize,
    total_h: usize,
    left_ch: &str,
    fill_ch: &str,
    right_ch: &str,
    tee_ch: &str,
    split_col: Option<usize>,
    label: &str,
    align: &str,
    paint: &BorderPaint<'_>,
    theme: &ThemeConfig,
    color_mode: ColorMode,
) -> String {
    let inner_w = total_w.saturating_sub(2);
    let label_clean = label.trim_matches('\n');
    let label_w = visible_width(label_clean);
    let has_label = !label_clean.is_empty() && label_w + 2 <= inner_w;

    let label_start = if has_label {
        match align.trim().to_ascii_lowercase().as_str() {
            "center" => (inner_w.saturating_sub(label_w)) / 2,
            "right" => inner_w.saturating_sub(label_w + 1),
            _ => 1,
        }
    } else {
        usize::MAX
    };

    let mut out = String::with_capacity(total_w * 14);
    let lc = paint.color_at(0, y, total_w, total_h);
    out.push_str(&color_mode.paint(left_ch, lc, ""));

    let mut x = 0usize;
    while x < inner_w {
        if has_label && x == label_start {
            let styled_label = color_mode.paint(label_clean, theme.primary_rgb(), &theme.title_style);
            out.push_str(&styled_label);
            x += label_w;
            continue;
        }
        let col_x = x + 1;
        let c = paint.color_at(col_x, y, total_w, total_h);
        if split_col == Some(x) {
            out.push_str(&color_mode.paint(tee_ch, c, ""));
        } else {
            out.push_str(&color_mode.paint(fill_ch, c, ""));
        }
        x += 1;
    }

    let rc = paint.color_at(total_w.saturating_sub(1), y, total_w, total_h);
    out.push_str(&color_mode.paint(right_ch, rc, ""));
    out
}
