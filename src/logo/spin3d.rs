use crate::color::{ColorMode, Gradient, Rgb};
use crate::config::LogoConfig;

#[derive(Debug, Clone, Copy)]
struct SurfacePoint {
    x: f32,
    y: f32,
    z: f32,
    nx: f32,
    ny: f32,
    nz: f32,
    u: f32, // normalized 0..1 x for gradient mapping
    v: f32, // normalized 0..1 y for gradient mapping
    is_side: bool,
}

#[derive(Debug, Clone)]
pub struct ExtrudedModel {
    points: Vec<SurfacePoint>,
}

impl ExtrudedModel {
    /// Build a dense 3D extruded surface point cloud from a 2D ASCII or silhouette grid.
    /// Non-whitespace / non-'.' characters become solid voxels.
    pub fn from_mask(mask: &str, depth_layers: usize, treat_dots_empty: bool) -> Self {
        let raw_lines: Vec<&str> = mask
            .lines()
            .skip_while(|l| l.trim().is_empty())
            .collect();
        let end = raw_lines
            .iter()
            .rposition(|l| !l.trim().is_empty())
            .map(|i| i + 1)
            .unwrap_or(0);
        let lines = &raw_lines[..end];
        if lines.is_empty() {
            return Self { points: Vec::new() };
        }

        let grid: Vec<Vec<bool>> = lines
            .iter()
            .map(|line| {
                line.chars()
                    .map(|c| {
                        if treat_dots_empty {
                            !c.is_whitespace() && c != '.'
                        } else {
                            !c.is_whitespace()
                        }
                    })
                    .collect()
            })
            .collect();

        let h = grid.len();
        let w = grid.iter().map(|r| r.len()).max().unwrap_or(0);
        if w == 0 || h == 0 {
            return Self { points: Vec::new() };
        }

        let is_solid = |gx: isize, gy: isize| -> bool {
            if gy < 0 || gy as usize >= h || gx < 0 {
                return false;
            }
            let row = &grid[gy as usize];
            if gx as usize >= row.len() {
                return false;
            }
            row[gx as usize]
        };

        let max_dim = (w.max(h) as f32).max(1.0);
        let scale = 1.85 / max_dim;
        let cx = (w as f32 - 1.0) * 0.5;
        let cy = (h as f32 - 1.0) * 0.5;

        let depth = depth_layers.clamp(1, 14) as f32;
        let half_z = (depth * 0.055).clamp(0.06, 0.55);
        let z_steps = ((depth * 3.0) as usize).clamp(4, 30);

        let mut points = Vec::with_capacity(w * h * 8);

        // Supersample 2x2 per cell for gap-free Braille & Half-Block rendering
        let sub_offsets = [-0.25f32, 0.25f32];

        for y in 0..h {
            for x in 0..w {
                if !is_solid(x as isize, y as isize) {
                    continue;
                }
                let u = if w <= 1 { 0.5 } else { x as f32 / (w - 1) as f32 };
                let v = if h <= 1 { 0.5 } else { y as f32 / (h - 1) as f32 };

                // Check exposed neighbors for side walls & subtle edge bevel normal
                let n_left = !is_solid(x as isize - 1, y as isize);
                let n_right = !is_solid(x as isize + 1, y as isize);
                let n_up = !is_solid(x as isize, y as isize - 1);
                let n_down = !is_solid(x as isize, y as isize + 1);
                let edge_nx = (n_right as i32 - n_left as i32) as f32;
                let edge_ny = (n_down as i32 - n_up as i32) as f32;

                // Front & back faces
                for &oy in &sub_offsets {
                    for &ox in &sub_offsets {
                        let px = (x as f32 + ox - cx) * scale;
                        let py = (y as f32 + oy - cy) * scale;

                        // Slight bevel on boundary cells makes 3D highlights pop!
                        let (fnx, fny, fnz) = normalize3(edge_nx * 0.25, edge_ny * 0.25, 1.0);
                        points.push(SurfacePoint {
                            x: px,
                            y: py,
                            z: half_z,
                            nx: fnx,
                            ny: fny,
                            nz: fnz,
                            u,
                            v,
                            is_side: false,
                        });
                        points.push(SurfacePoint {
                            x: px,
                            y: py,
                            z: -half_z,
                            nx: fnx,
                            ny: fny,
                            nz: -fnz,
                            u,
                            v,
                            is_side: false,
                        });
                    }
                }

                // Side extrusion walls along exposed borders
                if n_left || n_right || n_up || n_down {
                    let (snx, sny, _) = normalize3(edge_nx, edge_ny, 0.0);
                    let px = (x as f32 - cx) * scale;
                    let py = (y as f32 - cy) * scale;
                    for zi in 0..=z_steps {
                        let t = zi as f32 / z_steps as f32;
                        let pz = -half_z + 2.0 * half_z * t;
                        points.push(SurfacePoint {
                            x: px + edge_nx * 0.35 * scale,
                            y: py + edge_ny * 0.35 * scale,
                            z: pz,
                            nx: snx,
                            ny: sny,
                            nz: 0.0,
                            u,
                            v,
                            is_side: true,
                        });
                    }
                }
            }
        }

        Self { points }
    }

    pub fn render_frame(
        &self,
        cfg: &LogoConfig,
        gradient: &Gradient,
        color_mode: ColorMode,
        elapsed_secs: f32,
        speed_mult: f32,
    ) -> Vec<String> {
        let cols = cfg.width.clamp(12, 120);
        let rows = cfg.height.clamp(6, 60);
        if self.points.is_empty() {
            return vec![" ".repeat(cols); rows];
        }

        let t = elapsed_secs * cfg.spin_speed * speed_mult;
        let (ax, ay, az) = compute_angles(&cfg.spin_axis, t, cfg.tilt_x, cfg.tilt_z);
        let (sin_x, cos_x) = ax.sin_cos();
        let (sin_y, cos_y) = ay.sin_cos();
        let (sin_z, cos_z) = az.sin_cos();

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

        // Directional key light + soft fill
        let (lx, ly, lz) = normalize3(0.45, -0.55, 0.78);
        let camera_dist = 3.4f32;
        // Aspect compensation: terminal chars are ~2x taller than wide
        // For braille (2x4 per char): subpixel aspect is (1/2) vs (2/4) = 1:1!
        // For halfblock (1x2 per char): subpixel aspect is 1:1!
        // For ascii/blocks (1x1 per char): pixels are ~2x taller than wide.
        let x_aspect = match render_mode.as_str() {
            "braille" | "halfblock" => 1.0f32,
            _ => 1.9f32,
        };
        let min_dim = (pw as f32 / x_aspect).min(ph as f32);
        let fov = min_dim * 1.48;
        let half_w = pw as f32 * 0.5;
        let half_h = ph as f32 * 0.5;

        let effect = cfg.effect.trim().to_ascii_lowercase();
        let phase = t * 0.35;

        for p in &self.points {
            // Rotate Y -> X -> Z
            let (rx, ry, rz) = rotate_xyz(p.x, p.y, p.z, sin_x, cos_x, sin_y, cos_y, sin_z, cos_z);
            let denom = camera_dist - rz;
            if denom <= 0.3 {
                continue;
            }
            let inv_z = 1.0 / denom;
            let sx = (half_w + rx * fov * x_aspect * inv_z).round() as isize;
            let sy = (half_h + ry * fov * inv_z).round() as isize;
            if sx < 0 || sy < 0 || sx as usize >= pw || sy as usize >= ph {
                continue;
            }
            let idx = sy as usize * pw + sx as usize;
            if inv_z <= zbuf[idx] {
                continue;
            }

            let (rnx, rny, rnz) =
                rotate_xyz(p.nx, p.ny, p.nz, sin_x, cos_x, sin_y, cos_y, sin_z, cos_z);

            // Two-sided lighting so back face is also nicely illuminated
            let mut ndotl = rnx * lx + rny * ly + rnz * lz;
            if ndotl < 0.0 && !p.is_side {
                ndotl = -ndotl * 0.85;
            }
            let diffuse = ndotl.max(0.0);
            // Specular highlight
            let spec = diffuse.powf(6.0) * 0.45;
            let side_boost = if p.is_side { 0.82 } else { 1.0 };
            let lum = ((0.22 + 0.78 * diffuse + spec) * side_boost).clamp(0.12, 1.25);

            let base_rgb = sample_effect_color(&effect, gradient, p.u, p.v, t, phase);
            let shaded = base_rgb.scale(lum);

            zbuf[idx] = inv_z;
            lbuf[idx] = lum;
            cbuf[idx] = shaded;
            hit[idx] = true;
        }

        match render_mode.as_str() {
            "braille" => rasterize_braille(cols, rows, &hit, &cbuf, color_mode),
            "halfblock" => rasterize_halfblock(cols, rows, &hit, &cbuf, color_mode),
            "blocks" => rasterize_chars(cols, rows, &hit, &lbuf, &cbuf, " ░▒▓█", color_mode),
            _ => {
                let ramp = if cfg.shade_chars.is_empty() {
                    " .:-=+*#%@"
                } else {
                    cfg.shade_chars.as_str()
                };
                rasterize_chars(cols, rows, &hit, &lbuf, &cbuf, ramp, color_mode)
            }
        }
    }
}

pub fn compute_angles(axis: &str, t: f32, tilt_x: f32, tilt_z: f32) -> (f32, f32, f32) {
    match axis.trim().to_ascii_lowercase().as_str() {
        "x" => (t * 0.75, tilt_x, tilt_z),
        "z" => (tilt_x, 0.0, t * 0.75),
        "xy" => (tilt_x + (t * 0.4).sin() * 0.45, t * 0.75, tilt_z),
        "xyz" => (tilt_x + t * 0.4, t * 0.75, tilt_z + t * 0.25),
        "wobble" => (
            tilt_x + (t * 0.75).sin() * 0.35,
            (t * 0.65).cos() * 0.65,
            tilt_z + (t * 0.5).sin() * 0.15,
        ),
        _ => (tilt_x, t * 0.75, tilt_z), // default "y" calm turntable spin
    }
}

#[inline]
pub fn rotate_xyz(
    x: f32,
    y: f32,
    z: f32,
    sin_x: f32,
    cos_x: f32,
    sin_y: f32,
    cos_y: f32,
    sin_z: f32,
    cos_z: f32,
) -> (f32, f32, f32) {
    // Rotate around Y
    let x1 = x * cos_y + z * sin_y;
    let y1 = y;
    let z1 = -x * sin_y + z * cos_y;
    // Rotate around X
    let x2 = x1;
    let y2 = y1 * cos_x - z1 * sin_x;
    let z2 = y1 * sin_x + z1 * cos_x;
    // Rotate around Z
    let x3 = x2 * cos_z - y2 * sin_z;
    let y3 = x2 * sin_z + y2 * cos_z;
    (x3, y3, z2)
}

#[inline]
fn normalize3(x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    let len = (x * x + y * y + z * z).sqrt();
    if len <= 1e-6 {
        (0.0, 0.0, 1.0)
    } else {
        (x / len, y / len, z / len)
    }
}

pub fn sample_effect_color(
    effect: &str,
    gradient: &Gradient,
    u: f32,
    v: f32,
    t: f32,
    phase: f32,
) -> Rgb {
    match effect {
        "rainbow" => Rgb::from_hsv((u * 180.0 + v * 120.0 + t * 90.0) % 360.0, 0.85, 1.0),
        "pulse" => {
            let p = 0.65 + 0.35 * (t * 2.8).sin();
            gradient.sample((u + v) * 0.5).scale(p)
        }
        "sparkle" => {
            let base = gradient.sample_cyclic((u + v) * 0.5 + phase * 0.5);
            let h = ((u * 37.0 + v * 73.0 + (t * 6.0).floor() * 19.0).sin() * 43758.5453).fract().abs();
            if h > 0.965 {
                Rgb::new(255, 255, 255)
            } else {
                base
            }
        }
        "static" => gradient.sample((u * 0.4 + v * 0.6).clamp(0.0, 1.0)),
        _ => gradient.sample_cyclic((u * 0.55 + v * 0.45) + phase),
    }
}

pub fn rasterize_braille(
    cols: usize,
    rows: usize,
    hit: &[bool],
    cbuf: &[Rgb],
    color_mode: ColorMode,
) -> Vec<String> {
    let pw = cols * 2;
    // Braille dot bit mapping for (dx, dy) in 2x4 cell
    const DOT_BITS: [[u8; 2]; 4] = [
        [0x01, 0x08],
        [0x02, 0x10],
        [0x04, 0x20],
        [0x40, 0x80],
    ];
    let mut lines = Vec::with_capacity(rows);

    for r in 0..rows {
        let mut line = String::with_capacity(cols * 14);
        let mut last_rgb: Option<Rgb> = None;
        for c in 0..cols {
            let mut bits = 0u8;
            let mut sr = 0u32;
            let mut sg = 0u32;
            let mut sb = 0u32;
            let mut count = 0u32;
            for dy in 0..4 {
                for dx in 0..2 {
                    let idx = (r * 4 + dy) * pw + (c * 2 + dx);
                    if hit[idx] {
                        bits |= DOT_BITS[dy][dx];
                        let px = cbuf[idx];
                        sr += px.r as u32;
                        sg += px.g as u32;
                        sb += px.b as u32;
                        count += 1;
                    }
                }
            }
            if count == 0 {
                if last_rgb.is_some() {
                    color_mode.write_reset(&mut line);
                    last_rgb = None;
                }
                line.push(' ');
            } else {
                let avg = Rgb::new(
                    (sr / count) as u8,
                    (sg / count) as u8,
                    (sb / count) as u8,
                );
                if last_rgb != Some(avg) {
                    color_mode.write_fg(&mut line, avg);
                    last_rgb = Some(avg);
                }
                let ch = char::from_u32(0x2800 + bits as u32).unwrap_or(' ');
                line.push(ch);
            }
        }
        if last_rgb.is_some() {
            color_mode.write_reset(&mut line);
        }
        lines.push(line);
    }
    lines
}

pub fn rasterize_halfblock(
    cols: usize,
    rows: usize,
    hit: &[bool],
    cbuf: &[Rgb],
    color_mode: ColorMode,
) -> Vec<String> {
    let mut lines = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut line = String::with_capacity(cols * 22);
        for c in 0..cols {
            let i_top = (r * 2) * cols + c;
            let i_bot = (r * 2 + 1) * cols + c;
            match (hit[i_top], hit[i_bot]) {
                (false, false) => line.push(' '),
                (true, false) => {
                    color_mode.write_fg(&mut line, cbuf[i_top]);
                    line.push('▀');
                    color_mode.write_reset(&mut line);
                }
                (false, true) => {
                    color_mode.write_fg(&mut line, cbuf[i_bot]);
                    line.push('▄');
                    color_mode.write_reset(&mut line);
                }
                (true, true) => {
                    color_mode.write_fg_bg(&mut line, cbuf[i_top], cbuf[i_bot]);
                    line.push('▀');
                    color_mode.write_reset(&mut line);
                }
            }
        }
        lines.push(line);
    }
    lines
}

pub fn rasterize_chars(
    cols: usize,
    rows: usize,
    hit: &[bool],
    lbuf: &[f32],
    cbuf: &[Rgb],
    ramp: &str,
    color_mode: ColorMode,
) -> Vec<String> {
    let chars: Vec<char> = ramp.chars().collect();
    let max_i = chars.len().saturating_sub(1);
    let mut lines = Vec::with_capacity(rows);

    for r in 0..rows {
        let mut line = String::with_capacity(cols * 14);
        let mut last_rgb: Option<Rgb> = None;
        for c in 0..cols {
            let idx = r * cols + c;
            if !hit[idx] {
                if last_rgb.is_some() {
                    color_mode.write_reset(&mut line);
                    last_rgb = None;
                }
                line.push(' ');
            } else {
                let norm = (lbuf[idx] / 1.15).clamp(0.08, 1.0);
                let ci = ((norm * max_i as f32).round() as usize).clamp(1.min(max_i), max_i);
                let ch = chars[ci];
                let rgb = cbuf[idx];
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
        lines.push(line);
    }
    lines
}
