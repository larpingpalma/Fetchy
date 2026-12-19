mod cli;
mod color;
mod config;
mod logo;
mod modules;
mod render;
mod sys;

use std::fs;
use std::process::ExitCode;
use std::time::Instant;

use clap::Parser;

use crate::cli::Cli;
use crate::color::ColorMode;
use crate::config::presets::PRESETS;
use crate::config::{default_config_path, generate_starter_config_toml, load_config};
use crate::logo::LogoEngine;
use crate::logo::distros::DISTROS;
use crate::modules::MODULE_CATALOG;
use crate::render::compose_frame;
use crate::render::loop_runner::{render_static_once, run_animated};
use crate::sys::LiveCollectorState;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let config_path = cli.config.clone().unwrap_or_else(default_config_path);

    if cli.list_presets {
        println!("Available Fetchy presets (--preset <NAME> or [general].preset):\n");
        for p in PRESETS {
            println!("  {:<14} {}", p.name, p.description);
        }
        return ExitCode::SUCCESS;
    }

    if cli.list_distros {
        println!("Built-in distro logos (--distro <ID> or [logo].distro):\n");
        for d in DISTROS {
            println!("  {:<14} {}", d.id, d.display_name);
        }
        return ExitCode::SUCCESS;
    }

    if cli.list_modules {
        println!("Supported [[modules]] types:\n");
        for (name, desc) in MODULE_CATALOG {
            println!("  {:<14} {}", name, desc);
        }
        return ExitCode::SUCCESS;
    }

    if cli.init_config {
        if config_path.exists() && !cli.force {
            eprintln!(
                "Config already exists at '{}'. Pass --force to overwrite.",
                config_path.display()
            );
            return ExitCode::FAILURE;
        }
        if let Some(parent) = config_path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("Failed to create config directory '{}': {}", parent.display(), e);
                return ExitCode::FAILURE;
            }
        }
        let starter = generate_starter_config_toml();
        if let Err(e) = fs::write(&config_path, starter) {
            eprintln!("Failed to write '{}': {}", config_path.display(), e);
            return ExitCode::FAILURE;
        }
        println!("Created Fetchy config at: {}", config_path.display());
        println!("Edit it anytime — Fetchy hot-reloads changes live while running!");
        return ExitCode::SUCCESS;
    }

    let (mut cfg, last_mtime) = match load_config(&config_path, &cli) {
        Ok(res) => res,
        Err(e) => {
            eprintln!("Error: {}", e);
            return ExitCode::FAILURE;
        }
    };

    if cli.dump_config {
        match toml::to_string_pretty(&cfg) {
            Ok(s) => {
                println!("{}", s);
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("Failed to serialize config: {}", e);
                return ExitCode::FAILURE;
            }
        }
    }

    let color_mode = ColorMode::resolve(&cfg.general.color_mode, cli.no_color);
    let mut collector = LiveCollectorState::new();
    let mut snap = collector.collect_initial(&cfg);
    let t_logo = Instant::now();
    let logo_engine = LogoEngine::build(&cfg, &snap, color_mode);
    let logo_build_us = t_logo.elapsed().as_micros();

    if cli.benchmark {
        let t_frame = Instant::now();
        let _ = compose_frame(&cfg, &snap, &logo_engine, color_mode, 0.4, 120);
        let frame_us = t_frame.elapsed().as_micros();

        println!("Fetchy Performance Benchmark");
        println!("============================");
        println!("Total parallel collect : {:>7} µs ({:.2} ms)", snap.total_collect_us, snap.total_collect_us as f64 / 1000.0);
        println!("Logo 3D/media setup    : {:>7} µs ({:.2} ms)", logo_build_us, logo_build_us as f64 / 1000.0);
        println!("Single frame compose   : {:>7} µs ({:.2} ms)", frame_us, frame_us as f64 / 1000.0);
        let total = snap.total_collect_us + logo_build_us + frame_us;
        println!("Total cold static time : {:>7} µs ({:.2} ms)", total, total as f64 / 1000.0);
        println!("\nPer-collector breakdown:");
        let mut timings = snap.timings_us.clone();
        timings.sort_by(|a, b| b.1.cmp(&a.1));
        for (name, us) in timings {
            println!("  {:<16} {:>7} µs ({:.2} ms)", name, us, us as f64 / 1000.0);
        }
        return ExitCode::SUCCESS;
    }

    let res = if cfg.animation.mode.trim().eq_ignore_ascii_case("static") {
        render_static_once(&cfg, &snap, &logo_engine, color_mode)
    } else {
        run_animated(
            &mut cfg,
            &cli,
            &config_path,
            last_mtime,
            &mut snap,
            &mut collector,
            logo_engine,
            color_mode,
        )
    };

    if let Err(e) = res {
        eprintln!("Fetchy render error: {}", e);
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::visible_width;
    use crate::config::Config;
    use crate::logo::image_render::{ImageProtocol, MediaAnimation};
    use crate::render::border::BORDER_STYLES;
    use crate::sys::{CpuInfo, DiskInfo, MemoryInfo, OsInfo, SystemSnapshot};

    fn sample_snapshot() -> SystemSnapshot {
        let mut snap = SystemSnapshot {
            user: "alice".into(),
            host: "archbox".into(),
            os: OsInfo {
                pretty_name: "Arch Linux".into(),
                distro_id: "arch".into(),
                arch: "x86_64".into(),
            },
            host_model: Some("ThinkPad X1 Carbon".into()),
            kernel: "Linux 6.12.1-arch1-1".into(),
            uptime_secs: 93784,
            packages: Some("1042 (pacman), 12 (flatpak)".into()),
            shell: Some("zsh".into()),
            de: Some("Hyprland".into()),
            wm: Some("Hyprland (wayland)".into()),
            terminal: Some("kitty".into()),
            display: Some("2560x1440".into()),
            cpu: CpuInfo {
                name: "AMD Ryzen 9 7950X".into(),
                cores: 32,
                freq_ghz: Some(5.7),
                usage_percent: 23.4,
            },
            gpus: vec!["AMD Radeon RX 7900 XTX".into()],
            memory: MemoryInfo {
                used: 9_600_000_000,
                total: 34_359_738_368,
            },
            ..Default::default()
        };
        snap.disks.insert(
            "/".into(),
            DiskInfo {
                mount: "/".into(),
                used: 240_000_000_000,
                total: 1_000_000_000_000,
            },
        );
        snap.temperature_c = Some(48.5);
        snap.local_ip = Some("192.168.1.42".into());
        snap
    }

    #[test]
    fn cli_icon_flag_overrides_distro() {
        let cli = Cli::try_parse_from(["fetchy", "--icon", "arch", "--static"])
            .expect("--icon should parse cleanly");
        assert_eq!(cli.distro.as_deref(), Some("arch"));
        assert!(cli.static_mode);
    }

    #[test]
    fn starter_config_parses_cleanly() {
        let toml_str = generate_starter_config_toml();
        let cfg: Config = toml::from_str(&toml_str).expect("starter config must parse cleanly");
        assert_eq!(cfg.animation.mode, "loop");
        assert_eq!(cfg.animation.fps, 120);
        assert_eq!(cfg.logo.logo_type, "spin2d");
        assert_eq!(cfg.border.style, "none");
        assert!(!cfg.general.show_icons);
        assert!(!cfg.modules.is_empty());
    }

    #[test]
    fn all_presets_render_balanced_frames() {
        let snap = sample_snapshot();
        for p in PRESETS {
            let mut cfg = Config::default();
            assert!(crate::config::presets::apply_preset(&mut cfg, p.name));
            let engine = LogoEngine::build(&cfg, &snap, ColorMode::TrueColor);
            let frame = compose_frame(&cfg, &snap, &engine, ColorMode::TrueColor, 0.5, 140);
            assert!(
                frame.lines.len() >= 10,
                "preset {} rendered too few lines: {}",
                p.name,
                frame.lines.len()
            );
            // Every bordered frame row (ignoring margin blank lines) should have identical visible width
            if cfg.border.target == "outer" && cfg.border.style != "none" {
                let non_empty: Vec<usize> = frame
                    .lines
                    .iter()
                    .filter(|l| !l.trim().is_empty())
                    .map(|l| visible_width(l))
                    .collect();
                let first_w = non_empty[0];
                for (i, w) in non_empty.iter().enumerate() {
                    assert_eq!(
                        *w, first_w,
                        "preset {} border width mismatch at line {}: {} != {}",
                        p.name, i, w, first_w
                    );
                }
            }
        }
    }

    #[test]
    fn all_distros_and_logo_modes_render() {
        let snap = sample_snapshot();
        for d in DISTROS {
            for mode in ["spin3d", "spin2d", "ascii", "donut", "matrix", "frames"] {
                let mut cfg = Config::default();
                cfg.logo.distro = d.id.into();
                cfg.logo.logo_type = mode.into();
                let engine = LogoEngine::build(&cfg, &snap, ColorMode::TrueColor);
                let out = engine.render(&cfg, ColorMode::TrueColor, 0.75, "");
                assert!(
                    !out.lines.is_empty(),
                    "distro {} mode {} produced empty logo",
                    d.id,
                    mode
                );
            }
        }
    }

    #[test]
    fn all_layouts_and_borders_compose_cleanly() {
        let snap = sample_snapshot();
        for pos in ["left", "right", "top", "bottom", "none"] {
            for bstyle in BORDER_STYLES {
                for cols in [1usize, 2] {
                    let mut cfg = Config::default();
                    cfg.layout.position = pos.into();
                    cfg.border.style = (*bstyle).into();
                    cfg.layout.columns = cols;
                    let engine = LogoEngine::build(&cfg, &snap, ColorMode::TrueColor);
                    let frame = compose_frame(&cfg, &snap, &engine, ColorMode::TrueColor, 0.3, 140);
                    assert!(!frame.lines.is_empty());
                }
            }
        }
    }

    #[test]
    fn image_protocols_render_programmatic_png() {
        let tmp = std::env::temp_dir().join("fetchy_test_img.png");
        let img = image::RgbaImage::from_fn(24, 24, |x, y| {
            image::Rgba([(x * 10) as u8, (y * 10) as u8, 200, 255])
        });
        img.save(&tmp).expect("save test png");

        for proto in ["halfblock", "braille", "ascii", "kitty", "iterm2", "sixel"] {
            let mut cfg = Config::default();
            cfg.logo.logo_type = "image".into();
            cfg.logo.source = tmp.to_string_lossy().to_string();
            cfg.logo.image_protocol = proto.into();
            cfg.logo.width = 16;
            cfg.logo.height = 8;

            let anim = MediaAnimation::load_static_image(&tmp, &cfg.logo, ColorMode::TrueColor, false)
                .expect("load test png");
            assert_eq!(anim.frames.len(), 1);
            assert!(!anim.frames[0].lines.is_empty());
            if matches!(
                ImageProtocol::resolve(proto, false),
                ImageProtocol::Kitty | ImageProtocol::ITerm2 | ImageProtocol::Sixel
            ) {
                assert!(anim.frames[0].raw_overlay.as_deref().is_some_and(|s| !s.is_empty()));
            }
        }
        let _ = fs::remove_file(tmp);
    }
}
