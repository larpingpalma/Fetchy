use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "fetchy",
    version,
    about = "Blazing-fast, hyper-customizable Rust fetch tool with spinning 3D logos, images, animations, and single-file TOML config",
    long_about = None
)]
pub struct Cli {
    /// Path to a custom config.toml file (defaults to ~/.config/fetchy/config.toml)
    #[arg(short, long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Apply a built-in theme/layout preset (e.g. tokyo-night, catppuccin, nord, cyberpunk, minimal)
    #[arg(short, long, value_name = "NAME")]
    pub preset: Option<String>,

    /// Force single static frame and exit immediately (fastest mode)
    #[arg(short = 's', long = "static", conflicts_with_all = ["loop_mode", "intro"])]
    pub static_mode: bool,

    /// Force live animated loop mode (press key / q / Ctrl+C to exit)
    #[arg(short = 'l', long = "loop", conflicts_with_all = ["static_mode", "intro"])]
    pub loop_mode: bool,

    /// Force short intro animation then exit cleanly
    #[arg(long, conflicts_with_all = ["static_mode", "loop_mode"])]
    pub intro: bool,

    /// Override logo type (spin3d, spin2d, ascii, image, gif, frames, donut, matrix, none)
    #[arg(long, value_name = "TYPE")]
    pub logo: Option<String>,

    /// Override distro logo/colors (e.g. arch, ubuntu, debian, fedora, nixos, gentoo, linux, rust)
    #[arg(short, long, visible_alias = "icon", value_name = "DISTRO")]
    pub distro: Option<String>,

    /// Render a specific image file as the logo (shorthand for --logo image)
    #[arg(short = 'i', long, value_name = "PATH")]
    pub image: Option<PathBuf>,

    /// Render an animated GIF as the logo (shorthand for --logo gif)
    #[arg(short = 'g', long, value_name = "PATH")]
    pub gif: Option<PathBuf>,

    /// Override image rendering protocol (auto, kitty, sixel, iterm2, halfblock, braille, ascii)
    #[arg(long, value_name = "PROTOCOL")]
    pub image_protocol: Option<String>,

    /// Override 3D/effect render mode (ascii, halfblock, braille, blocks)
    #[arg(long, value_name = "MODE")]
    pub render_mode: Option<String>,

    /// Override logo color effect (static, gradient_wave, rainbow, pulse, glitch, sparkle)
    #[arg(long, value_name = "EFFECT")]
    pub effect: Option<String>,

    /// Override border style (rounded, single, double, heavy, dashed, ascii, block, none)
    #[arg(long, value_name = "STYLE")]
    pub border: Option<String>,

    /// Override layout position (left, right, top, bottom, none)
    #[arg(long, value_name = "POS")]
    pub position: Option<String>,

    /// Override animation FPS (1..120)
    #[arg(long, value_name = "FPS")]
    pub fps: Option<u16>,

    /// Disable all ANSI colors
    #[arg(long)]
    pub no_color: bool,

    /// Show module icons next to keys
    #[arg(long, conflicts_with = "no_icons")]
    pub icons: bool,

    /// Hide module icons
    #[arg(long)]
    pub no_icons: bool,

    /// Generate a fully documented starter config.toml at the default (or --config) path
    #[arg(long)]
    pub init_config: bool,

    /// Overwrite existing config when used with --init-config
    #[arg(long)]
    pub force: bool,

    /// Print the effective merged TOML config to stdout and exit
    #[arg(long)]
    pub dump_config: bool,

    /// List all available built-in presets
    #[arg(long)]
    pub list_presets: bool,

    /// List all built-in distro logos
    #[arg(long)]
    pub list_distros: bool,

    /// List all supported info module types
    #[arg(long)]
    pub list_modules: bool,

    /// Benchmark collection & rendering speed (microsecond breakdown) and exit
    #[arg(long)]
    pub benchmark: bool,
}
