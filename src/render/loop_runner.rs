use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute};

use crate::cli::Cli;
use crate::color::{ColorMode, truncate_visible};
use crate::config::presets::{PRESETS, apply_preset};
use crate::config::{Config, load_config};
use crate::logo::distros::distro_ids;
use crate::logo::{LOGO_MODES, LogoEngine};
use crate::render::border::BORDER_STYLES;
use crate::render::{RenderedFrame, compose_frame};
use crate::sys::{LiveCollectorState, SystemSnapshot};

#[cfg(target_os = "windows")]
#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(u_period: u32) -> u32;
    fn timeEndPeriod(u_period: u32) -> u32;
}

struct TerminalGuard {
    raw: bool,
    alt_screen: bool,
}

impl TerminalGuard {
    fn enter(alt_screen: bool) -> io::Result<Self> {
        #[cfg(target_os = "windows")]
        unsafe {
            // Enable 1ms timer resolution on Windows so 120 FPS pacing doesn't cap at 64 FPS
            timeBeginPeriod(1);
        }
        let mut stdout = io::stdout();
        if alt_screen {
            execute!(stdout, EnterAlternateScreen)?;
        }
        execute!(stdout, cursor::Hide)?;
        terminal::enable_raw_mode()?;
        Ok(Self {
            raw: true,
            alt_screen,
        })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        if self.raw {
            let _ = terminal::disable_raw_mode();
        }
        let _ = execute!(stdout, cursor::Show);
        if self.alt_screen {
            let _ = execute!(stdout, LeaveAlternateScreen);
        }
        let _ = stdout.flush();
        #[cfg(target_os = "windows")]
        unsafe {
            timeEndPeriod(1);
        }
    }
}

pub fn render_static_once(
    cfg: &Config,
    snap: &SystemSnapshot,
    logo_engine: &LogoEngine,
    color_mode: ColorMode,
) -> io::Result<()> {
    let term_w = if io::stdout().is_terminal() {
        terminal::size().map(|(w, _)| w as usize).unwrap_or(120)
    } else {
        usize::MAX
    };
    // Front-facing (0.0s) for 2D/ASCII/images; slight angle (0.38s) only for 3D modes
    let static_t = if matches!(
        cfg.logo.logo_type.trim().to_ascii_lowercase().as_str(),
        "spin3d" | "donut"
    ) {
        0.38
    } else {
        0.0
    };
    let frame = compose_frame(cfg, snap, logo_engine, color_mode, static_t, term_w);
    write_static_frame(&frame)
}

fn write_static_frame(frame: &RenderedFrame) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    let mut buf = String::with_capacity(frame.lines.len() * 128);
    for line in &frame.lines {
        buf.push_str(line);
        buf.push('\n');
    }
    stdout.write_all(buf.as_bytes())?;

    if let Some(ref ov) = frame.raw_overlay {
        let up = frame.lines.len().saturating_sub(ov.row);
        let mut seq = String::new();
        if up > 0 {
            seq.push_str(&format!("\x1b[{}A", up));
        }
        if ov.col > 0 {
            seq.push_str(&format!("\x1b[{}C", ov.col));
        }
        seq.push_str(&ov.payload);
        if up > 0 {
            seq.push_str(&format!("\r\x1b[{}B", up));
        } else {
            seq.push('\r');
        }
        stdout.write_all(seq.as_bytes())?;
    }

    stdout.flush()
}

pub fn run_animated(
    cfg: &mut Config,
    cli: &Cli,
    config_path: &Path,
    mut last_mtime: Option<SystemTime>,
    snap: &mut SystemSnapshot,
    collector: &mut LiveCollectorState,
    mut logo_engine: LogoEngine,
    mut color_mode: ColorMode,
) -> io::Result<()> {
    // If output is piped / non-interactive terminal, fall back cleanly to static output!
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        return render_static_once(cfg, snap, &logo_engine, color_mode);
    }

    let is_intro = cfg.animation.mode.trim().eq_ignore_ascii_case("intro");
    let alt_screen = cfg.animation.alternate_screen;
    let guard = TerminalGuard::enter(alt_screen)?;

    let mut elapsed_anim = 0.0f32;
    let mut paused = false;
    let start_wall = Instant::now();
    let mut last_tick = Instant::now();
    let mut last_stats_refresh = Instant::now();
    let mut last_config_check = Instant::now();
    let mut prev_drawn_lines = 0usize;
    let mut prev_frame_lines: Vec<String> = Vec::new();
    let mut toast: Option<(String, Instant)> = None;

    let distros = distro_ids();
    let mut distro_idx = distros
        .iter()
        .position(|&d| d == logo_engine.resolved_distro())
        .unwrap_or(0);
    let mut preset_idx = 0usize;
    let mut mode_idx = LOGO_MODES
        .iter()
        .position(|&m| m.eq_ignore_ascii_case(&cfg.logo.logo_type))
        .unwrap_or(0);
    let mut border_idx = BORDER_STYLES
        .iter()
        .position(|&b| b.eq_ignore_ascii_case(&cfg.border.style))
        .unwrap_or(0);
    const RENDER_MODES: &[&str] = &["braille", "halfblock", "blocks", "ascii"];
    let mut rm_idx = RENDER_MODES
        .iter()
        .position(|&r| r.eq_ignore_ascii_case(&cfg.logo.render_mode))
        .unwrap_or(0);

    let mut stdout = io::stdout();

    loop {
        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f32().min(0.2);
        last_tick = now;
        if !paused {
            elapsed_anim += dt;
        }

        // Intro mode auto-finish
        if is_intro && now.duration_since(start_wall) >= Duration::from_millis(cfg.animation.duration_ms) {
            break;
        }

        // Periodic live stats refresh (CPU%, RAM, Temp, Uptime, Battery, live commands)
        if cfg.animation.live_stats
            && now.duration_since(last_stats_refresh)
                >= Duration::from_millis(cfg.animation.live_stats_interval_ms.max(250))
        {
            collector.refresh_dynamic(snap, cfg);
            last_stats_refresh = now;
        }

        // Live hot-reload of config.toml on file modification
        if cfg.general.live_reload
            && now.duration_since(last_config_check) >= Duration::from_millis(350)
        {
            last_config_check = now;
            if let Ok(meta) = fs::metadata(config_path) {
                if let Ok(mt) = meta.modified() {
                    if last_mtime != Some(mt) {
                        last_mtime = Some(mt);
                        match load_config(config_path, cli) {
                            Ok((new_cfg, _)) => {
                                *cfg = new_cfg;
                                color_mode = ColorMode::resolve(&cfg.general.color_mode, cli.no_color);
                                logo_engine = LogoEngine::build(cfg, snap, color_mode);
                                toast = Some(("✓ Reloaded config.toml".into(), Instant::now()));
                            }
                            Err(e) => {
                                toast = Some((format!("Config error: {}", e), Instant::now()));
                            }
                        }
                    }
                }
            }
        }

        // Clear expired toast
        if let Some((_, ts)) = &toast {
            if now.duration_since(*ts) >= Duration::from_secs(2) {
                toast = None;
            }
        }

        let (tw, th) = terminal::size().unwrap_or((100, 35));
        let term_w = tw as usize;
        let term_h = th as usize;

        let frame = compose_frame(cfg, snap, &logo_engine, color_mode, elapsed_anim, term_w);
        let mut lines = frame.lines;

        // Append interactive hotkey/status bar in loop mode
        if !is_intro && cfg.animation.exit_hint {
            let status_text = if let Some((ref msg, _)) = toast {
                format!(" {} ", msg)
            } else if paused {
                format!(" [PAUSED] {}", cfg.animation.exit_hint_text.trim())
            } else {
                cfg.animation.exit_hint_text.clone()
            };
            let hint_line = color_mode.paint(
                &truncate_visible(&status_text, term_w),
                if toast.is_some() {
                    cfg.theme.success_rgb()
                } else {
                    cfg.theme.muted_rgb()
                },
                "dim",
            );
            lines.push(hint_line);
        }

        // Clamp total height if taller than viewport so cursor math stays rock-solid
        let max_rows = term_h.saturating_sub(1).max(6);
        if lines.len() > max_rows {
            lines.truncate(max_rows);
        }

        if lines != prev_frame_lines {
            draw_inline_frame(&mut stdout, &lines, prev_drawn_lines, alt_screen)?;
            prev_drawn_lines = lines.len();
            prev_frame_lines = lines;
        }

        // Poll keyboard input cleanly up to the frame budget
        let fps = cfg.animation.fps.clamp(1, 120) as u64;
        let frame_budget = Duration::from_micros(1_000_000 / fps);
        let spent = Instant::now().duration_since(now);
        let wait = frame_budget.saturating_sub(spent);

        if event::poll(wait)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                    break;
                }
                if is_intro || !cfg.animation.interactive_controls {
                    break;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc | KeyCode::Enter => {
                        break;
                    }
                    KeyCode::Char(' ') => {
                        paused = !paused;
                    }
                    KeyCode::Char('r') | KeyCode::Char('R') => {
                        match load_config(config_path, cli) {
                            Ok((new_cfg, mt)) => {
                                *cfg = new_cfg;
                                last_mtime = mt;
                                color_mode = ColorMode::resolve(&cfg.general.color_mode, cli.no_color);
                                logo_engine = LogoEngine::build(cfg, snap, color_mode);
                                toast = Some(("✓ Reloaded config".into(), Instant::now()));
                            }
                            Err(e) => {
                                toast = Some((format!("Reload failed: {}", e), Instant::now()));
                            }
                        }
                    }
                    KeyCode::Char('t') | KeyCode::Char('T') => {
                        preset_idx = (preset_idx + 1) % PRESETS.len();
                        let pname = PRESETS[preset_idx].name;
                        apply_preset(cfg, pname);
                        logo_engine = LogoEngine::build(cfg, snap, color_mode);
                        toast = Some((format!("Theme: {}", pname), Instant::now()));
                    }
                    KeyCode::Char('m') | KeyCode::Char('M') => {
                        mode_idx = (mode_idx + 1) % LOGO_MODES.len();
                        cfg.logo.logo_type = LOGO_MODES[mode_idx].into();
                        logo_engine = LogoEngine::build(cfg, snap, color_mode);
                        toast = Some((format!("Logo mode: {}", cfg.logo.logo_type), Instant::now()));
                    }
                    KeyCode::Char(']') | KeyCode::Right => {
                        distro_idx = (distro_idx + 1) % distros.len();
                        cfg.logo.distro = distros[distro_idx].into();
                        logo_engine = LogoEngine::build(cfg, snap, color_mode);
                        toast = Some((format!("Distro: {}", cfg.logo.distro), Instant::now()));
                    }
                    KeyCode::Char('[') | KeyCode::Left => {
                        distro_idx = (distro_idx + distros.len() - 1) % distros.len();
                        cfg.logo.distro = distros[distro_idx].into();
                        logo_engine = LogoEngine::build(cfg, snap, color_mode);
                        toast = Some((format!("Distro: {}", cfg.logo.distro), Instant::now()));
                    }
                    KeyCode::Char('b') | KeyCode::Char('B') => {
                        border_idx = (border_idx + 1) % BORDER_STYLES.len();
                        let bs = BORDER_STYLES[border_idx];
                        cfg.border.style = bs.into();
                        if bs == "none" {
                            cfg.border.target = "none".into();
                        } else if cfg.border.target == "none" {
                            cfg.border.target = "outer".into();
                        }
                        toast = Some((format!("Border: {}", bs), Instant::now()));
                    }
                    KeyCode::Char('d') | KeyCode::Char('D') => {
                        rm_idx = (rm_idx + 1) % RENDER_MODES.len();
                        cfg.logo.render_mode = RENDER_MODES[rm_idx].into();
                        toast = Some((format!("3D detail: {}", cfg.logo.render_mode), Instant::now()));
                    }
                    _ => {}
                }
            }
        }
    }

    // Final clean render without the interactive hint bar
    let (tw, _) = terminal::size().unwrap_or((100, 35));
    let final_frame = compose_frame(cfg, snap, &logo_engine, color_mode, elapsed_anim, tw as usize);

    if !alt_screen {
        if cfg.animation.leave_final_frame {
            draw_inline_frame(&mut stdout, &final_frame.lines, prev_drawn_lines, false)?;
        } else if prev_drawn_lines > 0 {
            // Erase the inline animation cleanly
            let mut clear = String::new();
            clear.push_str(&format!("\r\x1b[{}A", prev_drawn_lines));
            for _ in 0..prev_drawn_lines {
                clear.push_str("\x1b[2K\r\n");
            }
            clear.push_str(&format!("\x1b[{}A", prev_drawn_lines));
            stdout.write_all(clear.as_bytes())?;
            stdout.flush()?;
        }
    }

    drop(guard);

    if alt_screen && cfg.animation.leave_final_frame {
        write_static_frame(&final_frame)?;
    }

    Ok(())
}

fn draw_inline_frame(
    stdout: &mut io::Stdout,
    lines: &[String],
    prev_lines: usize,
    alt_screen: bool,
) -> io::Result<()> {
    let mut buf = String::with_capacity(lines.len() * 140 + 64);
    // Synchronized output prevents terminal tearing/flicker at 30-60 FPS
    buf.push_str("\x1b[?2026h");
    if alt_screen {
        buf.push_str("\x1b[H");
    } else if prev_lines > 0 {
        buf.push_str(&format!("\r\x1b[{}A", prev_lines));
    }

    for line in lines {
        buf.push('\r');
        buf.push_str(line);
        buf.push_str("\x1b[K\r\n");
    }

    // Wipe any leftover lines if the card shrank (e.g. toggling borders or switching presets)
    if prev_lines > lines.len() {
        let extra = prev_lines - lines.len();
        for _ in 0..extra {
            buf.push_str("\r\x1b[2K\r\n");
        }
        buf.push_str(&format!("\x1b[{}A", extra));
    }

    buf.push_str("\x1b[?2026l");
    stdout.write_all(buf.as_bytes())?;
    stdout.flush()
}
