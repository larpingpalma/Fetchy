# Fetchy

Blazing-fast, hyper-customizable cross-platform terminal fetch tool written in Rust — built for **Linux speed** (`/proc`, `/sys`, `/etc/os-release`, direct zero-subprocess package DB counting, scoped-thread parallelism) with full **Windows** and **macOS** support, driven by **one single TOML config file** where you can customize practically everything.

## Highlights

- **Minimalistic by Default, Infinitely Customizable in One File** (`~/.config/fetchy/config.toml` or `%APPDATA%\fetchy\config.toml`):
  - Out of the box: clean borderless layout, flat 2D spinning distro logo, crisp text-only keys, and essential system info — zero visual bloat.
  - Want more? Toggle borders, progress bars, Nerd Font icons, 2-column grids, custom color tags, shaders, images, animated GIFs, 3D logos, or custom shell commands all from one TOML file.
  - **Live Config Hot-Reload**: edit and save `config.toml` while Fetchy is running and see your changes instantly!
- **Spinning Logos, Animations & Images**:
  - `spin2d` (default): clean flat 2D Y-axis spinning distro logo (or any custom ASCII art, with optional `backside_text`).
  - `ascii`: 20+ built-in distro logos or custom `.txt` / inline ASCII with optional shaders (`static`, `gradient_wave`, `rainbow`, `pulse`, `glitch`, `sparkle`, `typewriter`).
  - `image`: PNG / JPEG / WebP / BMP via **Kitty Graphics Protocol**, **Sixel**, **iTerm2 / WezTerm**, **TrueColor Half-Block (`▀`)**, **Braille**, or **ASCII**.
  - `gif`: Native animated GIF playback inside your terminal!
  - `frames`: Custom frame-by-frame ASCII animations from a folder, delimited file, or inline TOML array.
  - `spin3d`, `donut`, `matrix`: opt-in 3D extruded spinning logos, spinning torus, and digital rain.
- **Full Layout, Border & Theme Engine**:
  - Logo positions: `left`, `right`, `top`, `bottom`, `none`.
  - 1-column or 2-column dashboard layouts (`columns = 2`), custom padding/margins, auto key alignment.
  - 9 border styles (`rounded`, `single`, `double`, `heavy`, `dashed`, `ascii`, `block`, `none`, `custom`), animated 2D gradient borders, templated border `title` & `footer`, and optional inner panel dividers.
  - 10 curated built-in presets: `tokyo-night`, `catppuccin`, `nord`, `gruvbox`, `dracula`, `cyberpunk`, `minimal`, `retro-crt`, `compact`, `showcase`.
- **Smooth Live Mode + Instant Static Mode**:
  - Loops smoothly at 30–60 FPS with synchronized terminal output (`CSI ?2026h/l`), live-updating CPU%, RAM, Temp, Uptime, Battery, and Clock, plus interactive hotkeys.
  - Pass `--static` (or set `animation.mode = "static"`) for an instant single-frame fetch.

## Build & Install

```bash
cargo build --release
# Binary is at target/release/fetchy (or target/release/fetchy.exe on Windows)
```

Or install straight into `~/.cargo/bin`:

```bash
cargo install --path .
```

## Quick Start

```bash
# Run Fetchy (live spinning 3D logo by default)
fetchy

# Generate your fully documented single-file config.toml
fetchy --init-config

# Instant static single frame (fastest)
fetchy --static

# Preview any distro logo without switching OS (or press [ / ] live!)
fetchy --icon arch
fetchy --icon nixos
fetchy --icon fedora

# Try different presets, distros, and logo modes on the fly
fetchy --preset cyberpunk --icon arch --render-mode braille
fetchy --preset showcase --distro nixos
fetchy --logo donut --preset dracula
fetchy --logo matrix --distro debian
fetchy --logo spin2d --distro fedora
fetchy --image ./avatar.png
fetchy --gif ./cool.gif

# Inspect all built-in options
fetchy --list-presets
fetchy --list-distros
fetchy --list-modules

# Benchmark per-module collection & frame compose speed (µs)
fetchy --benchmark
```

## Interactive Live Controls

While running in live loop mode:

| Key | Action |
|---|---|
| `q` / `Esc` / `Enter` / `Ctrl+C` | Exit cleanly (leaving final frame) |
| `Space` | Pause / resume animation |
| `t` | Cycle through all 10 built-in themes/presets |
| `m` | Cycle logo modes (`spin3d`, `spin2d`, `ascii`, `donut`, `matrix`, `frames`) |
| `[` / `]` or `←` / `→` | Cycle through all 20 built-in distro logos |
| `d` | Cycle 3D detail rasterizer (`braille`, `halfblock`, `blocks`, `ascii`) |
| `b` | Cycle border styles |
| `r` | Force reload `config.toml` |
