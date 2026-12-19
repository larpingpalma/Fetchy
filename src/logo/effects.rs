use crate::color::{ColorMode, Gradient, Rgb};
use crate::config::LogoConfig;
use crate::logo::spin2d::trim_blank_edges;
use crate::logo::spin3d::{
    rasterize_braille, rasterize_chars, rasterize_halfblock, sample_effect_color,
};

/// Colorize & animate any multi-line ASCII art with configurable visual shaders:
/// static, gradient_wave, rainbow, pulse, glitch, sparkle, typewriter
pub fn render_ascii_with_effect(
    ascii: &str,
    cfg: &LogoConfig,
    gradient: &Gradient,
    color_mode: ColorMode,
    elapsed_secs: f32,
    speed_mult: f32,
) -> Vec<String> {
    let lines = trim_blank_edges(ascii);
    if lines.is_empty() {
        return Vec::new();
    }
    let h = lines.len();
    let max_w = lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1)
        .max(1);

    let t = elapsed_secs * speed_mult;
    let phase = t * 0.35;
    let effect = cfg.effect.trim().to_ascii_lowercase();

    // Typewriter reveals characters progressively over ~1.4 seconds
    let total_chars = h * max_w;
    let reveal_limit = if effect == "typewriter" {
        ((t * 0.85 * total_chars as f32) as usize).min(total_chars)
    } else {
        usize::MAX
    };

    let mut out = Vec::with_capacity(h);
    let mut char_counter = 0usize;

    for (r, raw_line) in lines.iter().enumerate() {
        let mut chars: Vec<char> = raw_line.chars().collect();
        while chars.len() < max_w {
            chars.push(' ');
        }

        // Cyberpunk glitch horizontal shift on occasional scanlines
        let glitch_shift: isize = if effect == "glitch" {
            let tick = (t * 14.0).floor() as i32;
            let hash = pseudo_rand(r as u32 * 31 + tick as u32 * 97);
            if hash > 0.86 {
                ((hash - 0.93) * 28.0).round() as isize
            } else {
                0
            }
        } else {
            0
        };

        let v = if h <= 1 { 0.5 } else { r as f32 / (h - 1) as f32 };
        let mut line = String::with_capacity(max_w * 14);
        let mut last_rgb: Option<Rgb> = None;

        for c in 0..max_w {
            char_counter += 1;
            let src_idx = c as isize - glitch_shift;
            let mut ch = if src_idx >= 0 && (src_idx as usize) < chars.len() {
                chars[src_idx as usize]
            } else {
                ' '
            };

            if char_counter > reveal_limit {
                ch = ' ';
            }

            if ch == ' ' {
                if last_rgb.is_some() {
                    color_mode.write_reset(&mut line);
                    last_rgb = None;
                }
                line.push(' ');
                continue;
            }

            let u = if max_w <= 1 {
                0.5
            } else {
                c as f32 / (max_w - 1) as f32
            };

            let rgb = if effect == "glitch" && glitch_shift != 0 {
                // Chromatic aberration cyan/magenta flash
                if glitch_shift > 0 {
                    Rgb::new(0, 240, 255)
                } else {
                    Rgb::new(255, 0, 124)
                }
            } else {
                sample_effect_color(&effect, gradient, u, v, t, phase)
            };

            if effect == "glitch" && glitch_shift != 0 {
                let hval = pseudo_rand((c as u32 + 1) * 17 + (t * 20.0) as u32);
                if hval > 0.78 {
                    const GCHARS: &[char] = &['▓', '▒', '░', '/', '\\', '#', '%', '!'];
                    ch = GCHARS[(hval * 100.0) as usize % GCHARS.len()];
                }
            }

            if last_rgb != Some(rgb) {
                color_mode.write_fg(&mut line, rgb);
                last_rgb = Some(rgb);
            }
            line.push(ch);
        }
        if last_rgb.is_some() {
            color_mode.write_reset(&mut line);
        }
        out.push(line);
    }

    out
}

/// Real-time 3D spinning torus ("donut") supporting braille, halfblock, blocks, and ascii!
pub fn render_donut_frame(
    cfg: &LogoConfig,
    gradient: &Gradient,
    color_mode: ColorMode,
    elapsed_secs: f32,
    speed_mult: f32,
) -> Vec<String> {
    let cols = cfg.width.clamp(14, 100);
    let rows = cfg.height.clamp(8, 50);
    let render_mode = cfg.render_mode.trim().to_ascii_lowercase();
    let (pw, ph) = match render_mode.as_str() {
        "braille" => (cols * 2, rows * 4),
        "halfblock" => (cols, rows * 2),
        _ => (cols, rows),
    };

    let mut zbuf = vec![f32::NEG_INFINITY; pw * ph];
    let mut lbuf = vec![0.0f32; pw * ph];
    let mut cbuf = vec![Rgb::default(); pw * ph];
    let mut hit = vec![false; pw * ph];

    let t = elapsed_secs * cfg.spin_speed * speed_mult;
    let a = t * 1.15;
    let b = t * 0.72;
    let (sin_a, cos_a) = a.sin_cos();
    let (sin_b, cos_b) = b.sin_cos();

    let r1 = 0.55f32;
    let r2 = 1.15f32;
    let k2 = 4.6f32;

    let x_aspect = match render_mode.as_str() {
        "braille" | "halfblock" => 1.0f32,
        _ => 1.9f32,
    };
    let min_dim = (pw as f32 / x_aspect).min(ph as f32);
    let k1 = min_dim * k2 * 0.29;
    let half_w = pw as f32 * 0.5;
    let half_h = ph as f32 * 0.5;

    let effect = cfg.effect.trim().to_ascii_lowercase();
    let phase = t * 0.35;

    let theta_steps = 72;
    let phi_steps = 110;
    for ti in 0..theta_steps {
        let theta = ti as f32 * std::f32::consts::TAU / theta_steps as f32;
        let (sin_t, cos_t) = theta.sin_cos();
        let circle_x = r2 + r1 * cos_t;
        let circle_y = r1 * sin_t;

        for pi in 0..phi_steps {
            let phi = pi as f32 * std::f32::consts::TAU / phi_steps as f32;
            let (sin_p, cos_p) = phi.sin_cos();

            let x = circle_x * (cos_b * cos_p + sin_a * sin_b * sin_p) - circle_y * cos_a * sin_b;
            let y = circle_x * (sin_b * cos_p - sin_a * cos_b * sin_p) + circle_y * cos_a * cos_b;
            let z = k2 + cos_a * circle_x * sin_p + circle_y * sin_a;
            let ooz = 1.0 / z;

            let xp = (half_w + k1 * ooz * x * x_aspect).round() as isize;
            let yp = (half_h - k1 * ooz * y).round() as isize;
            if xp < 0 || yp < 0 || xp as usize >= pw || yp as usize >= ph {
                continue;
            }
            let idx = yp as usize * pw + xp as usize;
            if ooz <= zbuf[idx] {
                continue;
            }

            let l = cos_p * cos_t * sin_b
                - cos_a * cos_t * sin_p
                - sin_a * sin_t
                + cos_b * (cos_a * sin_t - cos_t * sin_a * sin_p);
            let lum = ((l + 1.0) * 0.52).clamp(0.14, 1.2);
            let u = xp as f32 / pw as f32;
            let v = yp as f32 / ph as f32;
            let base = sample_effect_color(&effect, gradient, u, v, t, phase);

            zbuf[idx] = ooz;
            lbuf[idx] = lum;
            cbuf[idx] = base.scale(lum);
            hit[idx] = true;
        }
    }

    match render_mode.as_str() {
        "braille" => rasterize_braille(cols, rows, &hit, &cbuf, color_mode),
        "halfblock" => rasterize_halfblock(cols, rows, &hit, &cbuf, color_mode),
        "blocks" => rasterize_chars(cols, rows, &hit, &lbuf, &cbuf, " ░▒▓█", color_mode),
        _ => {
            let ramp = if cfg.shade_chars.is_empty() {
                ".,-~:;=!*#$@"
            } else {
                cfg.shade_chars.as_str()
            };
            rasterize_chars(cols, rows, &hit, &lbuf, &cbuf, ramp, color_mode)
        }
    }
}

/// Animated digital rain inside the logo box, subtly illuminating the distro silhouette!
pub fn render_matrix_frame(
    silhouette: &str,
    cfg: &LogoConfig,
    gradient: &Gradient,
    color_mode: ColorMode,
    elapsed_secs: f32,
    speed_mult: f32,
) -> Vec<String> {
    let cols = cfg.width.clamp(14, 100);
    let rows = cfg.height.clamp(8, 50);
    let t = elapsed_secs * speed_mult * cfg.spin_speed;

    // Sample distro silhouette to highlight rain glyphs inside the distro shape!
    let mask_lines: Vec<Vec<bool>> = trim_blank_edges(silhouette)
        .into_iter()
        .map(|l| l.chars().map(|c| !c.is_whitespace() && c != '.').collect())
        .collect();
    let mh = mask_lines.len();
    let mw = mask_lines.iter().map(|r| r.len()).max().unwrap_or(0);

    const GLYPHS: &[char] = &[
        '0', '1', 'ｱ', 'ｲ', 'ｳ', 'ｴ', 'ｵ', 'ｶ', 'ｷ', 'ｸ', 'ｹ', 'ｺ', 'ｻ', 'ｼ', 'ｽ', 'ｾ', 'ｿ',
        'ﾀ', 'ﾁ', 'ﾂ', 'ﾃ', 'ﾄ', 'ﾅ', 'ﾆ', 'ﾇ', 'ﾈ', 'ﾉ', 'ﾊ', 'ﾋ', 'ﾌ', 'ﾍ', 'ﾎ', 'Z', 'X',
        ':', '+', '*',
    ];

    let mut out = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut line = String::with_capacity(cols * 14);
        let mut last_rgb: Option<Rgb> = None;

        for c in 0..cols {
            let col_seed = pseudo_rand(c as u32 * 131 + 7);
            let col_speed = 6.0 + col_seed * 10.0;
            let trail_len = 4.0 + pseudo_rand(c as u32 * 53 + 19) * 7.0;
            let period = rows as f32 + trail_len + 4.0;
            let head = (t * col_speed + col_seed * 40.0).rem_euclid(period) - 2.0;
            let dist = head - r as f32;

            // Check if this cell lies inside the distro logo silhouette
            let in_mask = if mh > 0 && mw > 0 {
                let my = (r * mh) / rows;
                let mx = (c * mw) / cols;
                mask_lines
                    .get(my)
                    .and_then(|row| row.get(mx))
                    .copied()
                    .unwrap_or(false)
            } else {
                false
            };

            let tick = (t * 7.0 + c as f32 * 1.7 + r as f32 * 0.9) as u32;
            let gidx = ((pseudo_rand(tick * 29 + c as u32 * 11 + r as u32 * 3) * GLYPHS.len() as f32)
                as usize)
                % GLYPHS.len();

            if dist >= 0.0 && dist < trail_len {
                let intensity = 1.0 - (dist / trail_len);
                let ch = GLYPHS[gidx];
                let rgb = if dist < 1.0 {
                    Rgb::new(235, 255, 245)
                } else {
                    let base = gradient.sample_cyclic(r as f32 / rows as f32 + t * 0.25);
                    let boost = if in_mask { 1.15 } else { 0.72 };
                    base.scale((0.28 + 0.8 * intensity) * boost)
                };
                if last_rgb != Some(rgb) {
                    color_mode.write_fg(&mut line, rgb);
                    last_rgb = Some(rgb);
                }
                line.push(ch);
            } else if in_mask {
                let base = gradient.sample_cyclic(r as f32 / rows as f32 + t * 0.2);
                let rgb = base.scale(0.55);
                if last_rgb != Some(rgb) {
                    color_mode.write_fg(&mut line, rgb);
                    last_rgb = Some(rgb);
                }
                line.push(GLYPHS[gidx]);
            } else {
                if last_rgb.is_some() {
                    color_mode.write_reset(&mut line);
                    last_rgb = None;
                }
                line.push(' ');
            }
        }
        if last_rgb.is_some() {
            color_mode.write_reset(&mut line);
        }
        out.push(line);
    }
    out
}

#[inline]
fn pseudo_rand(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277803737);
    x ^= x >> 22;
    (x as f32) / (u32::MAX as f32)
}
