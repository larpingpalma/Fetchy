pub mod distros;
pub mod effects;
pub mod frames;
pub mod image_render;
pub mod spin2d;
pub mod spin3d;

use std::fs;
use std::path::Path;

use crate::color::{ColorMode, Gradient, pad_visible_center, visible_width};
use crate::config::Config;
use crate::logo::distros::get_distro;
use crate::logo::effects::{render_ascii_with_effect, render_donut_frame, render_matrix_frame};
use crate::logo::frames::load_custom_frames;
use crate::logo::image_render::MediaAnimation;
use crate::logo::spin2d::render_spin2d_frame;
use crate::logo::spin3d::ExtrudedModel;
use crate::sys::common::normalize_distro_id;
use crate::sys::SystemSnapshot;

pub struct RenderedLogo {
    pub lines: Vec<String>,
    pub width: usize,
    pub raw_overlay: Option<String>,
}

pub struct LogoEngine {
    distro_id: String,
    logo_type: String,
    ascii_source: String,
    silhouette_source: String,
    extruded: Option<ExtrudedModel>,
    media: Option<MediaAnimation>,
    media_error: Option<String>,
    custom_frames: Vec<String>,
    gradient: Gradient,
}

impl LogoEngine {
    pub fn build(cfg: &Config, snap: &SystemSnapshot, color_mode: ColorMode) -> Self {
        let distro_id = if cfg.logo.distro.trim().eq_ignore_ascii_case("auto")
            || cfg.logo.distro.trim().is_empty()
        {
            snap.os.distro_id.clone()
        } else {
            normalize_distro_id(&cfg.logo.distro)
        };

        let spec = get_distro(&distro_id);
        let logo_type = cfg.logo.logo_type.trim().to_ascii_lowercase();

        // Build logo gradient: explicit [logo].colors > distro brand colors > theme gradient
        let gradient = if !cfg.logo.colors.is_empty() {
            Gradient::from_specs(&cfg.logo.colors, spec.colors)
        } else {
            Gradient::new(spec.colors.to_vec())
        };

        // Resolve custom ASCII text if provided via inline or source file
        let custom_text: Option<String> = if !cfg.logo.inline.trim().is_empty() {
            Some(cfg.logo.inline.clone())
        } else if matches!(logo_type.as_str(), "ascii" | "spin2d" | "spin3d")
            && !cfg.logo.source.trim().is_empty()
        {
            fs::read_to_string(Path::new(cfg.logo.source.trim())).ok()
        } else {
            None
        };

        let ascii_source = custom_text
            .clone()
            .unwrap_or_else(|| spec.ascii.to_string());
        let silhouette_source = custom_text
            .clone()
            .unwrap_or_else(|| spec.silhouette.to_string());
        let treat_dots_empty = custom_text.is_none();

        let extruded = if logo_type == "spin3d" {
            Some(ExtrudedModel::from_mask(
                &silhouette_source,
                cfg.logo.depth,
                treat_dots_empty,
            ))
        } else {
            None
        };

        let has_border = !cfg.border.style.eq_ignore_ascii_case("none")
            && !cfg.border.target.eq_ignore_ascii_case("none");

        let mut media = None;
        let mut media_error = None;
        if logo_type == "image" {
            let p = cfg.logo.source.trim();
            if p.is_empty() {
                media_error = Some("No image path set ([logo].source or --image)".into());
            } else {
                match MediaAnimation::load_static_image(Path::new(p), &cfg.logo, color_mode, has_border) {
                    Ok(m) => media = Some(m),
                    Err(e) => media_error = Some(e),
                }
            }
        } else if logo_type == "gif" {
            let p = cfg.logo.source.trim();
            if p.is_empty() {
                media_error = Some("No GIF path set ([logo].source or --gif)".into());
            } else {
                match MediaAnimation::load_gif(Path::new(p), &cfg.logo, color_mode, has_border) {
                    Ok(m) => media = Some(m),
                    Err(e) => media_error = Some(e),
                }
            }
        }

        let custom_frames = if logo_type == "frames" {
            load_custom_frames(&cfg.logo)
        } else {
            Vec::new()
        };

        Self {
            distro_id: spec.id.to_string(),
            logo_type,
            ascii_source,
            silhouette_source,
            extruded,
            media,
            media_error,
            custom_frames,
            gradient,
        }
    }

    pub fn resolved_distro(&self) -> &str {
        &self.distro_id
    }

    pub fn render(
        &self,
        cfg: &Config,
        color_mode: ColorMode,
        elapsed_secs: f32,
        caption_resolved: &str,
    ) -> RenderedLogo {
        if self.logo_type == "none" || cfg.layout.position.eq_ignore_ascii_case("none") {
            return RenderedLogo {
                lines: Vec::new(),
                width: 0,
                raw_overlay: None,
            };
        }

        let speed = cfg.animation.speed.max(0.05);
        let mut raw_overlay = None;

        let mut lines = match self.logo_type.as_str() {
            "spin3d" => {
                if let Some(ref model) = self.extruded {
                    model.render_frame(&cfg.logo, &self.gradient, color_mode, elapsed_secs, speed)
                } else {
                    Vec::new()
                }
            }
            "spin2d" => render_spin2d_frame(
                &self.ascii_source,
                &cfg.logo,
                &self.gradient,
                color_mode,
                elapsed_secs,
                speed,
            ),
            "ascii" => render_ascii_with_effect(
                &self.ascii_source,
                &cfg.logo,
                &self.gradient,
                color_mode,
                elapsed_secs,
                speed,
            ),
            "donut" => render_donut_frame(
                &cfg.logo,
                &self.gradient,
                color_mode,
                elapsed_secs,
                speed,
            ),
            "matrix" => render_matrix_frame(
                &self.silhouette_source,
                &cfg.logo,
                &self.gradient,
                color_mode,
                elapsed_secs,
                speed,
            ),
            "frames" => {
                if self.custom_frames.is_empty() {
                    Vec::new()
                } else {
                    let frame_rate = (6.0 * cfg.logo.spin_speed * speed).max(0.5);
                    let idx = ((elapsed_secs * frame_rate) as usize) % self.custom_frames.len();
                    render_ascii_with_effect(
                        &self.custom_frames[idx],
                        &cfg.logo,
                        &self.gradient,
                        color_mode,
                        elapsed_secs,
                        speed,
                    )
                }
            }
            "image" | "gif" => {
                if let Some(ref m) = self.media {
                    let elapsed_ms = (elapsed_secs * 1000.0 * speed) as u64;
                    let frame = m.frame_at(elapsed_ms);
                    raw_overlay = frame.raw_overlay.clone();
                    frame.lines.clone()
                } else {
                    let msg = self
                        .media_error
                        .as_deref()
                        .unwrap_or("Unable to render media");
                    vec![color_mode.paint(msg, cfg.theme.danger_rgb(), "bold")]
                }
            }
            _ => render_ascii_with_effect(
                &self.ascii_source,
                &cfg.logo,
                &self.gradient,
                color_mode,
                elapsed_secs,
                speed,
            ),
        };

        // Optional caption under logo
        let mut width = lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
        if !caption_resolved.trim().is_empty() {
            let cap_w = visible_width(caption_resolved);
            width = width.max(cap_w);
            let styled = color_mode.paint(caption_resolved, cfg.theme.muted_rgb(), "italic");
            lines.push(pad_visible_center(&styled, width));
        }

        // Apply optional logo inner padding [v, h]
        let pv = cfg.logo.padding.first().copied().unwrap_or(0);
        let ph = cfg.logo.padding.get(1).copied().unwrap_or(pv);
        if pv > 0 || ph > 0 {
            let padded_w = width + ph * 2;
            let hpad = " ".repeat(ph);
            let mut padded = Vec::with_capacity(lines.len() + pv * 2);
            for _ in 0..pv {
                padded.push(" ".repeat(padded_w));
            }
            for l in lines {
                let lw = visible_width(&l);
                let right_pad = width.saturating_sub(lw) + ph;
                padded.push(format!("{}{}{}", hpad, l, " ".repeat(right_pad)));
            }
            for _ in 0..pv {
                padded.push(" ".repeat(padded_w));
            }
            lines = padded;
            width = padded_w;
        }

        RenderedLogo {
            lines,
            width,
            raw_overlay,
        }
    }
}

pub const LOGO_MODES: &[&str] = &["spin2d", "ascii", "spin3d", "donut", "matrix", "frames"];
