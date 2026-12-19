use std::fmt::Write as _;
use unicode_width::UnicodeWidthChar;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| -> u8 {
            (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
        }
    }

    pub fn scale(self, factor: f32) -> Self {
        let f = factor.max(0.0);
        Self {
            r: ((self.r as f32 * f).round().clamp(0.0, 255.0)) as u8,
            g: ((self.g as f32 * f).round().clamp(0.0, 255.0)) as u8,
            b: ((self.b as f32 * f).round().clamp(0.0, 255.0)) as u8,
        }
    }

    pub fn luminance(self) -> f32 {
        (0.2126 * self.r as f32 + 0.7152 * self.g as f32 + 0.0722 * self.b as f32) / 255.0
    }

    pub fn from_hsv(h_deg: f32, s: f32, v: f32) -> Self {
        let h = ((h_deg % 360.0) + 360.0) % 360.0;
        let s = s.clamp(0.0, 1.0);
        let v = v.clamp(0.0, 1.0);
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;
        let (r1, g1, b1) = match h as u32 {
            0..=59 => (c, x, 0.0),
            60..=119 => (x, c, 0.0),
            120..=179 => (0.0, c, x),
            180..=239 => (0.0, x, c),
            240..=299 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        Self {
            r: ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            g: ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            b: ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        }
    }

    pub fn parse(spec: &str) -> Option<Self> {
        let s = spec.trim();
        if let Some(hex) = s.strip_prefix('#') {
            return parse_hex(hex);
        }
        match s.to_ascii_lowercase().as_str() {
            "black" => Some(Self::new(26, 27, 38)),
            "red" => Some(Self::new(247, 118, 142)),
            "green" => Some(Self::new(158, 206, 106)),
            "yellow" => Some(Self::new(224, 175, 104)),
            "blue" => Some(Self::new(122, 162, 247)),
            "magenta" | "purple" => Some(Self::new(187, 154, 247)),
            "cyan" => Some(Self::new(125, 207, 255)),
            "white" => Some(Self::new(220, 224, 232)),
            "gray" | "grey" => Some(Self::new(120, 128, 158)),
            "orange" => Some(Self::new(255, 158, 100)),
            "pink" => Some(Self::new(255, 121, 198)),
            "bright_black" => Some(Self::new(86, 95, 137)),
            "bright_red" => Some(Self::new(255, 137, 157)),
            "bright_green" => Some(Self::new(175, 235, 130)),
            "bright_yellow" => Some(Self::new(245, 200, 125)),
            "bright_blue" => Some(Self::new(145, 185, 255)),
            "bright_magenta" => Some(Self::new(208, 178, 255)),
            "bright_cyan" => Some(Self::new(150, 225, 255)),
            "bright_white" => Some(Self::new(255, 255, 255)),
            _ => {
                if s.len() == 6 && s.chars().all(|c| c.is_ascii_hexdigit()) {
                    parse_hex(s)
                } else {
                    None
                }
            }
        }
    }

    /// Nearest xterm-256 color index
    pub fn to_ansi256(self) -> u8 {
        if self.r == self.g && self.g == self.b {
            if self.r < 8 {
                return 16;
            }
            if self.r > 248 {
                return 231;
            }
            return (((self.r as u16 - 8) * 24) / 247) as u8 + 232;
        }
        let r = (self.r as u16 * 5 / 255) as u8;
        let g = (self.g as u16 * 5 / 255) as u8;
        let b = (self.b as u16 * 5 / 255) as u8;
        16 + 36 * r + 6 * g + b
    }

    /// Nearest standard 16-color SGR foreground code (30-37, 90-97)
    pub fn to_ansi16_fg(self) -> u8 {
        let palette: [(u8, Rgb); 16] = [
            (30, Rgb::new(0, 0, 0)),
            (31, Rgb::new(170, 0, 0)),
            (32, Rgb::new(0, 170, 0)),
            (33, Rgb::new(170, 170, 0)),
            (34, Rgb::new(0, 0, 170)),
            (35, Rgb::new(170, 0, 170)),
            (36, Rgb::new(0, 170, 170)),
            (37, Rgb::new(170, 170, 170)),
            (90, Rgb::new(85, 85, 85)),
            (91, Rgb::new(255, 85, 85)),
            (92, Rgb::new(85, 255, 85)),
            (93, Rgb::new(255, 255, 85)),
            (94, Rgb::new(85, 85, 255)),
            (95, Rgb::new(255, 85, 255)),
            (96, Rgb::new(85, 255, 255)),
            (97, Rgb::new(255, 255, 255)),
        ];
        let mut best_code = 37;
        let mut best_dist = i32::MAX;
        for (code, p) in palette {
            let dr = self.r as i32 - p.r as i32;
            let dg = self.g as i32 - p.g as i32;
            let db = self.b as i32 - p.b as i32;
            let d = dr * dr + dg * dg + db * db;
            if d < best_dist {
                best_dist = d;
                best_code = code;
            }
        }
        best_code
    }
}

fn parse_hex(hex: &str) -> Option<Rgb> {
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Rgb::new(r, g, b))
    } else if hex.len() == 3 {
        let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
        let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
        let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
        Some(Rgb::new(r, g, b))
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    TrueColor,
    Ansi256,
    Ansi16,
    None,
}

impl ColorMode {
    pub fn resolve(config_mode: &str, force_no_color: bool) -> Self {
        if force_no_color || std::env::var_os("NO_COLOR").is_some() {
            return Self::None;
        }
        match config_mode.trim().to_ascii_lowercase().as_str() {
            "none" | "off" | "false" => Self::None,
            "16" | "ansi16" | "basic" => Self::Ansi16,
            "256" | "ansi256" => Self::Ansi256,
            "truecolor" | "24bit" | "rgb" => Self::TrueColor,
            _ => Self::detect(),
        }
    }

    pub fn detect() -> Self {
        if std::env::var_os("NO_COLOR").is_some() {
            return Self::None;
        }
        if let Ok(ct) = std::env::var("COLORTERM") {
            let ct = ct.to_ascii_lowercase();
            if ct.contains("truecolor") || ct.contains("24bit") {
                return Self::TrueColor;
            }
        }
        if std::env::var_os("WT_SESSION").is_some()
            || std::env::var_os("KITTY_WINDOW_ID").is_some()
            || std::env::var_os("WEZTERM_EXECUTABLE").is_some()
            || std::env::var_os("ITERM_SESSION_ID").is_some()
            || std::env::var_os("GHOSTTY_RESOURCES_DIR").is_some()
        {
            return Self::TrueColor;
        }
        if let Ok(term) = std::env::var("TERM") {
            let t = term.to_ascii_lowercase();
            if t == "dumb" {
                return Self::None;
            }
            if t.contains("truecolor") || t.contains("direct") || t.contains("kitty") || t.contains("alacritty") {
                return Self::TrueColor;
            }
            if t.contains("256color") {
                return Self::Ansi256;
            }
        }
        // Modern Windows Terminal & Linux terminals default cleanly to TrueColor
        Self::TrueColor
    }

    pub fn write_fg(self, out: &mut String, rgb: Rgb) {
        match self {
            Self::None => {}
            Self::TrueColor => {
                let _ = write!(out, "\x1b[38;2;{};{};{}m", rgb.r, rgb.g, rgb.b);
            }
            Self::Ansi256 => {
                let _ = write!(out, "\x1b[38;5;{}m", rgb.to_ansi256());
            }
            Self::Ansi16 => {
                let _ = write!(out, "\x1b[{}m", rgb.to_ansi16_fg());
            }
        }
    }

    #[allow(dead_code)]
    pub fn write_bg(self, out: &mut String, rgb: Rgb) {
        match self {
            Self::None => {}
            Self::TrueColor => {
                let _ = write!(out, "\x1b[48;2;{};{};{}m", rgb.r, rgb.g, rgb.b);
            }
            Self::Ansi256 => {
                let _ = write!(out, "\x1b[48;5;{}m", rgb.to_ansi256());
            }
            Self::Ansi16 => {
                let _ = write!(out, "\x1b[{}m", rgb.to_ansi16_fg() + 10);
            }
        }
    }

    pub fn write_fg_bg(self, out: &mut String, fg: Rgb, bg: Rgb) {
        match self {
            Self::None => {}
            Self::TrueColor => {
                let _ = write!(
                    out,
                    "\x1b[38;2;{};{};{};48;2;{};{};{}m",
                    fg.r, fg.g, fg.b, bg.r, bg.g, bg.b
                );
            }
            Self::Ansi256 => {
                let _ = write!(
                    out,
                    "\x1b[38;5;{};48;5;{}m",
                    fg.to_ansi256(),
                    bg.to_ansi256()
                );
            }
            Self::Ansi16 => {
                let _ = write!(
                    out,
                    "\x1b[{};{}m",
                    fg.to_ansi16_fg(),
                    bg.to_ansi16_fg() + 10
                );
            }
        }
    }

    pub fn write_style(self, out: &mut String, style: &str) {
        if self == Self::None {
            return;
        }
        for tok in style.split(|c: char| c.is_whitespace() || c == ',' || c == '+') {
            match tok.trim().to_ascii_lowercase().as_str() {
                "bold" | "b" => out.push_str("\x1b[1m"),
                "dim" | "faint" => out.push_str("\x1b[2m"),
                "italic" | "i" => out.push_str("\x1b[3m"),
                "underline" | "u" => out.push_str("\x1b[4m"),
                "reverse" | "invert" => out.push_str("\x1b[7m"),
                "strike" => out.push_str("\x1b[9m"),
                _ => {}
            }
        }
    }

    pub fn write_reset(self, out: &mut String) {
        if self != Self::None {
            out.push_str("\x1b[0m");
        }
    }

    pub fn paint(self, text: &str, fg: Rgb, style: &str) -> String {
        if self == Self::None || text.is_empty() {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len() + 24);
        self.write_style(&mut out, style);
        self.write_fg(&mut out, fg);
        out.push_str(text);
        self.write_reset(&mut out);
        out
    }

    pub fn paint_gradient(
        self,
        text: &str,
        gradient: &Gradient,
        phase: f32,
        style: &str,
    ) -> String {
        if self == Self::None || text.is_empty() {
            return text.to_string();
        }
        let chars: Vec<char> = text.chars().collect();
        let len = chars.len().max(1);
        let mut out = String::with_capacity(text.len() * 12);
        self.write_style(&mut out, style);
        for (i, ch) in chars.iter().enumerate() {
            if ch.is_whitespace() {
                out.push(*ch);
                continue;
            }
            let t = if len <= 1 {
                0.0
            } else {
                i as f32 / (len - 1) as f32
            };
            let c = gradient.sample_cyclic(t + phase);
            self.write_fg(&mut out, c);
            out.push(*ch);
        }
        self.write_reset(&mut out);
        out
    }
}

#[derive(Debug, Clone)]
pub struct Gradient {
    pub stops: Vec<Rgb>,
}

impl Gradient {
    pub fn new(stops: Vec<Rgb>) -> Self {
        if stops.is_empty() {
            Self {
                stops: vec![Rgb::new(122, 162, 247), Rgb::new(187, 154, 247)],
            }
        } else {
            Self { stops }
        }
    }

    pub fn from_specs(specs: &[String], fallback: &[Rgb]) -> Self {
        let parsed: Vec<Rgb> = specs.iter().filter_map(|s| Rgb::parse(s)).collect();
        if parsed.is_empty() {
            Self::new(fallback.to_vec())
        } else {
            Self::new(parsed)
        }
    }

    pub fn sample(&self, t: f32) -> Rgb {
        if self.stops.len() == 1 {
            return self.stops[0];
        }
        let t = t.clamp(0.0, 1.0);
        let scaled = t * (self.stops.len() - 1) as f32;
        let idx = (scaled.floor() as usize).min(self.stops.len() - 2);
        let frac = scaled - idx as f32;
        self.stops[idx].lerp(self.stops[idx + 1], frac)
    }

    /// Seamless ping-pong cyclic sampling for smooth infinite gradient wave animations
    pub fn sample_cyclic(&self, t: f32) -> Rgb {
        let mut u = t.rem_euclid(2.0);
        if u > 1.0 {
            u = 2.0 - u;
        }
        self.sample(u)
    }

    pub fn sample_2d(&self, x: usize, y: usize, w: usize, h: usize, angle_deg: f32, phase: f32) -> Rgb {
        let nx = if w <= 1 { 0.5 } else { x as f32 / (w - 1) as f32 };
        let ny = if h <= 1 { 0.5 } else { y as f32 / (h - 1) as f32 };
        let rad = angle_deg.to_radians();
        let dx = rad.cos();
        let dy = rad.sin();
        let proj = ((nx - 0.5) * dx + (ny - 0.5) * dy) + 0.5;
        self.sample_cyclic(proj + phase)
    }
}

/// Strip ANSI CSI, OSC, DCS, and APC sequences
#[allow(dead_code)]
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    chars.next();
                    while let Some(nc) = chars.next() {
                        if ('@'..='~').contains(&nc) {
                            break;
                        }
                    }
                }
                Some(']') | Some('_') | Some('P') => {
                    chars.next();
                    while let Some(nc) = chars.next() {
                        if nc == '\x07' {
                            break;
                        }
                        if nc == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    chars.next();
                }
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Terminal display width ignoring ANSI/escape sequences
pub fn visible_width(s: &str) -> usize {
    let mut width = 0usize;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    chars.next();
                    while let Some(nc) = chars.next() {
                        if ('@'..='~').contains(&nc) {
                            break;
                        }
                    }
                }
                Some(']') | Some('_') | Some('P') => {
                    chars.next();
                    while let Some(nc) = chars.next() {
                        if nc == '\x07' {
                            break;
                        }
                        if nc == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    chars.next();
                }
                None => {}
            }
        } else {
            width += c.width().unwrap_or(0);
        }
    }
    width
}

pub fn pad_visible_right(s: &str, target: usize) -> String {
    let w = visible_width(s);
    if w >= target {
        s.to_string()
    } else {
        let mut out = String::with_capacity(s.len() + target - w);
        out.push_str(s);
        for _ in 0..(target - w) {
            out.push(' ');
        }
        out
    }
}

pub fn pad_visible_left(s: &str, target: usize) -> String {
    let w = visible_width(s);
    if w >= target {
        s.to_string()
    } else {
        let mut out = String::with_capacity(s.len() + target - w);
        for _ in 0..(target - w) {
            out.push(' ');
        }
        out.push_str(s);
        out
    }
}

pub fn pad_visible_center(s: &str, target: usize) -> String {
    let w = visible_width(s);
    if w >= target {
        s.to_string()
    } else {
        let rem = target - w;
        let left = rem / 2;
        let right = rem - left;
        let mut out = String::with_capacity(s.len() + rem);
        for _ in 0..left {
            out.push(' ');
        }
        out.push_str(s);
        for _ in 0..right {
            out.push(' ');
        }
        out
    }
}

/// Truncate an ANSI-styled string to `max_cols` visible columns, preserving escape codes cleanly.
pub fn truncate_visible(s: &str, max_cols: usize) -> String {
    if max_cols == 0 {
        return String::new();
    }
    let mut out = String::with_capacity(s.len().min(max_cols * 4));
    let mut width = 0usize;
    let mut had_ansi = false;
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            had_ansi = true;
            out.push(c);
            match chars.peek().copied() {
                Some('[') => {
                    out.push(chars.next().unwrap());
                    while let Some(nc) = chars.next() {
                        out.push(nc);
                        if ('@'..='~').contains(&nc) {
                            break;
                        }
                    }
                }
                Some(']') | Some('_') | Some('P') => {
                    out.push(chars.next().unwrap());
                    while let Some(nc) = chars.next() {
                        out.push(nc);
                        if nc == '\x07' {
                            break;
                        }
                        if nc == '\x1b' && chars.peek() == Some(&'\\') {
                            out.push(chars.next().unwrap());
                            break;
                        }
                    }
                }
                Some(nc) => {
                    out.push(chars.next().unwrap_or(nc));
                }
                None => {}
            }
        } else {
            let cw = c.width().unwrap_or(0);
            if width + cw > max_cols {
                break;
            }
            width += cw;
            out.push(c);
        }
    }
    if had_ansi {
        out.push_str("\x1b[0m");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parsing_and_visible_width() {
        assert_eq!(Rgb::parse("#7aa2f7"), Some(Rgb::new(122, 162, 247)));
        assert_eq!(Rgb::parse("#fff"), Some(Rgb::new(255, 255, 255)));
        assert_eq!(Rgb::parse("cyan"), Some(Rgb::new(125, 207, 255)));
        let styled = "\x1b[1m\x1b[38;2;122;162;247mFetchy\x1b[0m";
        assert_eq!(visible_width(styled), 6);
        assert_eq!(strip_ansi(styled), "Fetchy");
        assert_eq!(strip_ansi(&truncate_visible(styled, 4)), "Fetc");
    }
}
