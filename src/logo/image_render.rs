use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Cursor};
use std::path::Path;

use base64::Engine as _;
use image::codecs::gif::GifDecoder;
use image::imageops::FilterType;
use image::{AnimationDecoder, DynamicImage, GenericImageView, ImageFormat, RgbaImage};

use crate::color::{ColorMode, Rgb};
use crate::config::LogoConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageProtocol {
    Kitty,
    Sixel,
    ITerm2,
    HalfBlock,
    Braille,
    Ascii,
}

impl ImageProtocol {
    pub fn resolve(spec: &str, animated_or_bordered: bool) -> Self {
        match spec.trim().to_ascii_lowercase().as_str() {
            "kitty" => Self::Kitty,
            "sixel" => Self::Sixel,
            "iterm2" | "iterm" | "wezterm" => Self::ITerm2,
            "halfblock" | "half" | "blocks" => Self::HalfBlock,
            "braille" => Self::Braille,
            "ascii" => Self::Ascii,
            _ => Self::detect(animated_or_bordered),
        }
    }

    pub fn detect(prefer_cell_based: bool) -> Self {
        if !prefer_cell_based {
            if std::env::var_os("KITTY_WINDOW_ID").is_some()
                || std::env::var("TERM")
                    .map(|t| t.contains("kitty"))
                    .unwrap_or(false)
            {
                return Self::Kitty;
            }
            if std::env::var_os("ITERM_SESSION_ID").is_some()
                || std::env::var_os("WEZTERM_EXECUTABLE").is_some()
            {
                return Self::ITerm2;
            }
            if let Ok(term) = std::env::var("TERM") {
                let t = term.to_ascii_lowercase();
                if t.contains("sixel") || t.contains("foot") || t.contains("mlterm") {
                    return Self::Sixel;
                }
            }
        }
        // Universal crisp TrueColor Unicode half-block works cleanly inside borders & animations everywhere!
        Self::HalfBlock
    }
}

#[derive(Debug, Clone)]
pub struct DecodedMediaFrame {
    pub lines: Vec<String>,
    pub raw_overlay: Option<String>,
    pub delay_ms: u64,
}

#[derive(Debug, Clone)]
pub struct MediaAnimation {
    pub frames: Vec<DecodedMediaFrame>,
    pub total_duration_ms: u64,
}

impl MediaAnimation {
    pub fn load_static_image(
        path: &Path,
        cfg: &LogoConfig,
        color_mode: ColorMode,
        has_border: bool,
    ) -> Result<Self, String> {
        let img = image::open(path)
            .map_err(|e| format!("Failed to open image '{}': {}", path.display(), e))?;
        let proto = ImageProtocol::resolve(&cfg.image_protocol, has_border);
        let frame = encode_image_frame(&img, cfg, proto, color_mode, 100);
        Ok(Self {
            total_duration_ms: 100,
            frames: vec![frame],
        })
    }

    pub fn load_gif(
        path: &Path,
        cfg: &LogoConfig,
        color_mode: ColorMode,
        has_border: bool,
    ) -> Result<Self, String> {
        let file = File::open(path)
            .map_err(|e| format!("Failed to open GIF '{}': {}", path.display(), e))?;
        let decoder = GifDecoder::new(BufReader::new(file))
            .map_err(|e| format!("Invalid GIF '{}': {}", path.display(), e))?;
        let raw_frames = decoder
            .into_frames()
            .collect_frames()
            .map_err(|e| format!("Failed decoding GIF frames: {}", e))?;

        if raw_frames.is_empty() {
            return Err("GIF contains no frames".into());
        }

        // Animated GIFs default to HalfBlock inside borders for tear-free 30-60 FPS rendering
        let proto = ImageProtocol::resolve(&cfg.image_protocol, true || has_border);
        let mut frames = Vec::with_capacity(raw_frames.len());
        let mut total_ms = 0u64;

        for f in raw_frames {
            let (num, den) = f.delay().numer_denom_ms();
            let delay_ms = if den == 0 {
                80
            } else {
                ((num as f64 / den as f64).round() as u64).clamp(20, 2000)
            };
            let dyn_img = DynamicImage::ImageRgba8(f.into_buffer());
            let encoded = encode_image_frame(&dyn_img, cfg, proto, color_mode, delay_ms);
            total_ms += delay_ms;
            frames.push(encoded);
        }

        Ok(Self {
            frames,
            total_duration_ms: total_ms.max(1),
        })
    }

    pub fn frame_at(&self, elapsed_ms: u64) -> &DecodedMediaFrame {
        if self.frames.len() <= 1 {
            return &self.frames[0];
        }
        let pos = elapsed_ms % self.total_duration_ms;
        let mut acc = 0u64;
        for f in &self.frames {
            acc += f.delay_ms;
            if pos < acc {
                return f;
            }
        }
        &self.frames[0]
    }
}

fn target_grid(img: &DynamicImage, cfg: &LogoConfig) -> (usize, usize) {
    let max_cols = cfg.width.clamp(8, 120);
    let max_rows = cfg.height.clamp(4, 60);
    if !cfg.preserve_aspect {
        return (max_cols, max_rows);
    }
    let (iw, ih) = img.dimensions();
    if iw == 0 || ih == 0 {
        return (max_cols, max_rows);
    }
    // Terminal character cell is roughly 1:2 (width:height)
    let img_aspect = iw as f32 / ih as f32;
    let box_aspect = max_cols as f32 / (max_rows as f32 * 2.0);
    if img_aspect >= box_aspect {
        let cols = max_cols;
        let rows = ((cols as f32 / img_aspect) * 0.5).round().max(1.0) as usize;
        (cols, rows.min(max_rows))
    } else {
        let rows = max_rows;
        let cols = ((rows as f32 * 2.0) * img_aspect).round().max(1.0) as usize;
        (cols.min(max_cols), rows)
    }
}

fn encode_image_frame(
    img: &DynamicImage,
    cfg: &LogoConfig,
    proto: ImageProtocol,
    color_mode: ColorMode,
    delay_ms: u64,
) -> DecodedMediaFrame {
    let (cols, rows) = target_grid(img, cfg);
    match proto {
        ImageProtocol::HalfBlock => {
            let rgba = img
                .resize_exact(cols as u32, (rows * 2) as u32, FilterType::Triangle)
                .to_rgba8();
            let lines = render_rgba_halfblock(&rgba, cols, rows, color_mode);
            DecodedMediaFrame {
                lines,
                raw_overlay: None,
                delay_ms,
            }
        }
        ImageProtocol::Braille => {
            let rgba = img
                .resize_exact((cols * 2) as u32, (rows * 4) as u32, FilterType::Triangle)
                .to_rgba8();
            let lines = render_rgba_braille(&rgba, cols, rows, color_mode);
            DecodedMediaFrame {
                lines,
                raw_overlay: None,
                delay_ms,
            }
        }
        ImageProtocol::Ascii => {
            let rgba = img
                .resize_exact(cols as u32, rows as u32, FilterType::Triangle)
                .to_rgba8();
            let ramp = if cfg.shade_chars.is_empty() {
                " .:-=+*#%@"
            } else {
                cfg.shade_chars.as_str()
            };
            let lines = render_rgba_ascii(&rgba, cols, rows, ramp, color_mode);
            DecodedMediaFrame {
                lines,
                raw_overlay: None,
                delay_ms,
            }
        }
        ImageProtocol::Kitty => {
            let px_w = (cols * 10).min(480) as u32;
            let px_h = (rows * 20).min(480) as u32;
            let resized = img.resize_exact(px_w, px_h, FilterType::Triangle).to_rgba8();
            let payload = encode_kitty_rgba(&resized, cols, rows);
            let placeholder = vec![" ".repeat(cols); rows];
            DecodedMediaFrame {
                lines: placeholder,
                raw_overlay: Some(payload),
                delay_ms,
            }
        }
        ImageProtocol::ITerm2 => {
            let px_w = (cols * 10).min(480) as u32;
            let px_h = (rows * 20).min(480) as u32;
            let resized = img.resize_exact(px_w, px_h, FilterType::Triangle);
            let payload = encode_iterm2_png(&resized, cols, rows);
            let placeholder = vec![" ".repeat(cols); rows];
            DecodedMediaFrame {
                lines: placeholder,
                raw_overlay: Some(payload),
                delay_ms,
            }
        }
        ImageProtocol::Sixel => {
            let px_w = (cols * 8).min(360) as u32;
            let px_h = ((rows * 16).min(360) / 6 * 6).max(6) as u32;
            let resized = img.resize_exact(px_w, px_h, FilterType::Triangle).to_rgba8();
            let payload = encode_sixel_rgba(&resized);
            let placeholder = vec![" ".repeat(cols); rows];
            DecodedMediaFrame {
                lines: placeholder,
                raw_overlay: Some(payload),
                delay_ms,
            }
        }
    }
}

fn render_rgba_halfblock(rgba: &RgbaImage, cols: usize, rows: usize, color_mode: ColorMode) -> Vec<String> {
    let mut lines = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut line = String::with_capacity(cols * 24);
        for c in 0..cols {
            let p_top = rgba.get_pixel(c as u32, (r * 2) as u32).0;
            let p_bot = rgba.get_pixel(c as u32, (r * 2 + 1) as u32).0;
            let top_vis = p_top[3] >= 48;
            let bot_vis = p_bot[3] >= 48;
            let ct = Rgb::new(p_top[0], p_top[1], p_top[2]);
            let cb = Rgb::new(p_bot[0], p_bot[1], p_bot[2]);

            match (top_vis, bot_vis) {
                (false, false) => line.push(' '),
                (true, false) => {
                    color_mode.write_fg(&mut line, ct);
                    line.push('▀');
                    color_mode.write_reset(&mut line);
                }
                (false, true) => {
                    color_mode.write_fg(&mut line, cb);
                    line.push('▄');
                    color_mode.write_reset(&mut line);
                }
                (true, true) => {
                    color_mode.write_fg_bg(&mut line, ct, cb);
                    line.push('▀');
                    color_mode.write_reset(&mut line);
                }
            }
        }
        lines.push(line);
    }
    lines
}

fn render_rgba_braille(rgba: &RgbaImage, cols: usize, rows: usize, color_mode: ColorMode) -> Vec<String> {
    const DOT_BITS: [[u8; 2]; 4] = [
        [0x01, 0x08],
        [0x02, 0x10],
        [0x04, 0x20],
        [0x40, 0x80],
    ];
    let mut lines = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut line = String::with_capacity(cols * 16);
        for c in 0..cols {
            let mut bits = 0u8;
            let mut sr = 0u32;
            let mut sg = 0u32;
            let mut sb = 0u32;
            let mut count = 0u32;
            for dy in 0..4 {
                for dx in 0..2 {
                    let p = rgba.get_pixel((c * 2 + dx) as u32, (r * 4 + dy) as u32).0;
                    let rgb = Rgb::new(p[0], p[1], p[2]);
                    if p[3] >= 48 && rgb.luminance() > 0.14 {
                        bits |= DOT_BITS[dy][dx];
                        sr += p[0] as u32;
                        sg += p[1] as u32;
                        sb += p[2] as u32;
                        count += 1;
                    }
                }
            }
            if count == 0 {
                line.push(' ');
            } else {
                let avg = Rgb::new(
                    (sr / count) as u8,
                    (sg / count) as u8,
                    (sb / count) as u8,
                );
                color_mode.write_fg(&mut line, avg);
                line.push(char::from_u32(0x2800 + bits as u32).unwrap_or(' '));
                color_mode.write_reset(&mut line);
            }
        }
        lines.push(line);
    }
    lines
}

fn render_rgba_ascii(
    rgba: &RgbaImage,
    cols: usize,
    rows: usize,
    ramp: &str,
    color_mode: ColorMode,
) -> Vec<String> {
    let chars: Vec<char> = ramp.chars().collect();
    let max_i = chars.len().saturating_sub(1);
    let mut lines = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut line = String::with_capacity(cols * 14);
        for c in 0..cols {
            let p = rgba.get_pixel(c as u32, r as u32).0;
            if p[3] < 48 {
                line.push(' ');
                continue;
            }
            let rgb = Rgb::new(p[0], p[1], p[2]);
            let ci = ((rgb.luminance() * max_i as f32).round() as usize).min(max_i);
            color_mode.write_fg(&mut line, rgb);
            line.push(chars[ci]);
            color_mode.write_reset(&mut line);
        }
        lines.push(line);
    }
    lines
}

/// Kitty Graphics Protocol chunked base64 RGBA transmission
fn encode_kitty_rgba(rgba: &RgbaImage, cols: usize, rows: usize) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(rgba.as_raw());
    let bytes = b64.as_bytes();
    let chunk_size = 4096;
    let mut out = String::with_capacity(b64.len() + 256);
    let total_chunks = bytes.chunks(chunk_size).len();

    for (i, chunk) in bytes.chunks(chunk_size).enumerate() {
        let more = if i + 1 < total_chunks { 1 } else { 0 };
        let chunk_str = std::str::from_utf8(chunk).unwrap_or("");
        if i == 0 {
            out.push_str(&format!(
                "\x1b_Ga=T,f=32,s={},v={},c={},r={},q=2,m={};{}\x1b\\",
                rgba.width(),
                rgba.height(),
                cols,
                rows,
                more,
                chunk_str
            ));
        } else {
            out.push_str(&format!("\x1b_Gm={};{}\x1b\\", more, chunk_str));
        }
    }
    out
}

/// iTerm2 / WezTerm Inline Image Protocol (PNG base64)
fn encode_iterm2_png(img: &DynamicImage, cols: usize, rows: usize) -> String {
    let mut png_bytes = Vec::new();
    let mut cursor = Cursor::new(&mut png_bytes);
    if img.write_to(&mut cursor, ImageFormat::Png).is_err() {
        return String::new();
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);
    format!(
        "\x1b]1337;File=inline=1;width={};height={};preserveAspectRatio=1:{}\x07",
        cols, rows, b64
    )
}

/// Native pure-Rust 64-color quantized Sixel encoder with RLE compression
fn encode_sixel_rgba(rgba: &RgbaImage) -> String {
    let w = rgba.width() as usize;
    let h = rgba.height() as usize;
    let mut palette_map: HashMap<(u8, u8, u8), usize> = HashMap::new();
    let mut palette: Vec<(u8, u8, u8)> = Vec::new();
    let mut indexed = vec![Option::<usize>::None; w * h];

    // Quantize to 4x4x4 = 64 color cube (fast & clean for terminal logos)
    for y in 0..h {
        for x in 0..w {
            let p = rgba.get_pixel(x as u32, y as u32).0;
            if p[3] < 48 {
                continue;
            }
            let qr = (p[0] / 64) * 85;
            let qg = (p[1] / 64) * 85;
            let qb = (p[2] / 64) * 85;
            let idx = *palette_map.entry((qr, qg, qb)).or_insert_with(|| {
                let id = palette.len();
                palette.push((qr, qg, qb));
                id
            });
            indexed[y * w + x] = Some(idx);
        }
    }

    let mut out = String::with_capacity(w * h);
    out.push_str("\x1bP0;1q");
    for (idx, (r, g, b)) in palette.iter().enumerate() {
        let rp = (*r as u16 * 100) / 255;
        let gp = (*g as u16 * 100) / 255;
        let bp = (*b as u16 * 100) / 255;
        out.push_str(&format!("#{};2;{};{};{}", idx, rp, gp, bp));
    }

    for band in (0..h).step_by(6) {
        let mut first_in_band = true;
        for color_idx in 0..palette.len() {
            let mut row_bits = vec![0u8; w];
            let mut any = false;
            for x in 0..w {
                let mut mask = 0u8;
                for dy in 0..6 {
                    let yy = band + dy;
                    if yy < h && indexed[yy * w + x] == Some(color_idx) {
                        mask |= 1 << dy;
                        any = true;
                    }
                }
                row_bits[x] = mask;
            }
            if !any {
                continue;
            }
            if !first_in_band {
                out.push('$');
            }
            first_in_band = false;
            out.push_str(&format!("#{}", color_idx));
            // RLE encode sixel characters
            let mut x = 0;
            while x < w {
                let b = row_bits[x];
                let mut run = 1usize;
                while x + run < w && row_bits[x + run] == b {
                    run += 1;
                }
                let ch = (b + 63) as char;
                if run >= 4 {
                    out.push_str(&format!("!{}{}", run, ch));
                } else {
                    for _ in 0..run {
                        out.push(ch);
                    }
                }
                x += run;
            }
        }
        if band + 6 < h {
            out.push('-');
        }
    }
    out.push_str("\x1b\\");
    out
}
