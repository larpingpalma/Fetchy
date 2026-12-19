# Fetchy

[![Rust](https://img.shields.io/badge/Rust-2021-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20%7C%20macOS-FCC624?logo=linux&logoColor=black)
![Config](https://img.shields.io/badge/Config-single%20TOML-5E5E5E)
![Interface](https://img.shields.io/badge/Interface-terminal-2E7D32)
![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue)

**A fast, minimalist system-info fetch tool in Rust — clean out of the box, customizable down to every detail from a single config file.**

Fetchy prints your system specs beside a smooth 120 FPS spinning distro logo straight in the
terminal. By default it stays borderless and uncluttered, reading directly from `/proc`,
`/sys` and `/etc/os-release` on Linux (and native Win32 APIs / `sysctl` on Windows and macOS)
in parallel threads so it starts in milliseconds. When you want to tweak the look, one
`config.toml` controls everything: borders, layouts, colors, progress bars, custom commands,
images, animated GIFs and logo modes.

> **Built with AI assistance.** This project was "vibecoded": designed, implemented and
> iterated through a conversation with Antigravity. It is a real, tested Rust CLI tool,
> but it is also an experiment in what can be built that way — so read the code with that
> in mind, and please open an issue if you find something odd.

## Features

- **Minimalist by default.** Borderless layout, aligned text-only keys, short title-width
  divider, and a calm flat 2D spinning distro logo — no box clutter or noisy status bars
  unless you turn them on.
- **Fast native collection.** Runs enabled collectors in parallel via scoped threads and
  skips anything you disable. Reads `/proc`, `/sys`, package databases and Win32
  Registry/Toolhelp32 APIs directly instead of shelling out.
- **One config file for everything.** Layout position, 1- or 2-column grids, 9 border styles,
  gradients, progress bars, Nerd Font icons, inline `{#RRGGBB}` format tags, module order
  and custom shell-command modules all live in a single `config.toml`.
- **Live hot-reload at 120 FPS.** Runs smoothly in place with synchronized terminal output
  (`CSI ?2026h/l`), refreshes dynamic stats (CPU, RAM, uptime, temp, battery) in the
  background, and reloads `config.toml` automatically whenever you save it.
- **Instant static mode.** Pass `--static` (or set `animation.mode = "static"`) to print a
  single frame and return to your prompt immediately.
- **20 built-in distros + media support.** Includes Arch, Ubuntu, Debian, Fedora, NixOS,
  Gentoo, Manjaro, openSUSE, Alpine, Void, Mint, Pop!_OS, EndeavourOS, Kali, CachyOS,
  Bazzite, Linux (Tux), Windows, macOS and Rust — plus PNG/JPEG/WebP images, animated GIFs
  and custom ASCII frame animations.
- **Curated presets.** Switch between 10 built-in looks (`minimal`, `tokyo-night`,
  `catppuccin`, `nord`, `gruvbox`, `dracula`, `cyberpunk`, `retro-crt`, `compact`,
  `showcase`) and override individual settings on top.

## What it shows

| Field | Source (Linux / Windows / macOS) |
|---|---|
| User & Host | `$USER` + `/proc/sys/kernel/hostname` / `USERNAME` + `host_name` |
| OS | `PRETTY_NAME` & `ID` from `/etc/os-release` / OS version APIs |
| Kernel | `/proc/sys/kernel/osrelease` / `WIN32_NT` / `Darwin` kernel version |
| Uptime | `/proc/uptime` / native system uptime (updates live) |
| Packages | Direct DB counting (`pacman`, `dpkg`, `apk`, `emerge`, `xbps`, `flatpak`, `snap`, `nix`, `scoop`, `choco`, `cargo`, `brew`) |
| Shell | Parent process tree via `/proc/<pid>/stat` or Win32 Toolhelp32 (falls back to `$SHELL`) |
| WM / DE | `XDG_CURRENT_DESKTOP`, `HYPRLAND_INSTANCE_SIGNATURE`, `SWAYSOCK`, `XDG_SESSION_TYPE` / `DWM` / `Quartz` |
| Terminal | Terminal environment hints and parent process tree |
| CPU | `/proc/cpuinfo` + `/proc/stat` live usage / `sysinfo` |
| GPU | `/sys/class/drm` + `pci.ids` (`lspci` fallback) / Win32 Display Class registry / `system_profiler` |
| Memory & Swap | `/proc/meminfo` / `sysinfo` (updates live) |
| Disk | `statvfs` / `sysinfo` disks for `/` (or any configured mount) |
| Battery & Temp | `/sys/class/power_supply` & `/sys/class/hwmon` (auto-hidden when absent) |

Extra optional modules (`host`, `swap`, `display`, `de`, `temperature`, `loadavg`,
`local_ip`, `locale`, `datetime`, `text`, `section`, `command`) can be added in `config.toml`.

## Logo modes

| Mode | What it renders |
|---|---|
| `spin2d` | Default — flat 2D Y-axis spinning distro logo or custom ASCII (optional `backside_text`) |
| `ascii` | Classic distro or custom ASCII art with optional color shaders |
| `image` | PNG / JPEG / WebP / BMP via Kitty, Sixel, iTerm2, Half-Block, Braille or ASCII |
| `gif` | Animated GIF playback directly inside the terminal |
| `frames` | Custom frame-by-frame ASCII animation from a folder, delimited file or inline array |
| `spin3d` | Extruded Z-buffered 3D spinning logo (`braille`, `halfblock`, `blocks` or `ascii`) |
| `donut` | Classic 3D spinning torus |
| `matrix` | Falling digital rain masked to the distro silhouette |
| `none` | Info panel only, no logo |

## Requirements

- **Rust 1.75 or newer** (`cargo` + `rustc`) to build from source
- A TrueColor-capable terminal (Windows Terminal, Kitty, Alacritty, WezTerm, Ghostty, Foot,
  Konsole, iTerm2, etc.) — falls back cleanly to 256-color, 16-color or `--no-color`
- Optional: a **Nerd Font** if you enable `show_icons = true` in `config.toml`

## Install

```bash
git clone https://github.com/larpingpalma/Fetchy.git
cd Fetchy
cargo build --release
```

The stripped release binary is written to `target/release/fetchy` (`target\release\fetchy.exe`
on Windows). Put it on your `PATH`:

```bash
# Linux / macOS
sudo cp target/release/fetchy /usr/local/bin/

# Or install directly via Cargo on any OS
cargo install --path .
```

## Usage

```bash
# Default: minimalist layout with 120 FPS spinning logo
fetchy

# Single static frame and exit immediately
fetchy --static

# Preview any built-in distro logo without switching OS
fetchy --icon arch
fetchy --icon nixos
fetchy --icon fedora

# Try presets, logo modes, or custom media
fetchy --preset cyberpunk --icon arch
fetchy --preset showcase --icon nixos
fetchy --logo spin3d --icon gentoo
fetchy --image ./avatar.png
fetchy --gif ./anim.gif

# Generate your documented starter config.toml
fetchy --init-config

# Inspect built-in options or benchmark speed (µs breakdown)
fetchy --list-distros
fetchy --list-presets
fetchy --list-modules
fetchy --benchmark
```

## Configuration

Run `fetchy --init-config` to generate a fully commented configuration file at:

- **Linux / macOS:** `~/.config/fetchy/config.toml`
- **Windows:** `%APPDATA%\fetchy\config.toml` (also checks `~/.config/fetchy/config.toml` if present)

Every field has a sensible default, so a custom config only needs the lines you want to
change. For example:

```toml
[general]
preset = "catppuccin"
show_icons = true

[animation]
mode = "loop"
fps = 120

[logo]
type = "spin2d"
distro = "arch"
effect = "gradient_wave"

[[modules]]
type = "memory"
format = "{used} / {total} ({percent}%) {bar}"
```

See [examples/config.toml](examples/config.toml) or run `fetchy --dump-config` to inspect the
full schema. Edit and save `config.toml` while Fetchy is running in live mode and changes
reload automatically.

## Controls

While running in live loop mode:

| Key | Action |
|---|---|
| `q` / `Esc` / `Enter` / `Ctrl+C` | Quit (leaves a clean final frame) |
| `Space` | Pause / resume animation |
| `[` / `]` or `←` / `→` | Cycle through all 20 built-in distro logos |
| `m` | Cycle logo modes (`spin2d`, `ascii`, `spin3d`, `donut`, `matrix`, `frames`) |
| `t` | Cycle through all 10 built-in themes/presets |
| `b` | Cycle border styles |
| `d` | Cycle 3D rasterizers (`braille`, `halfblock`, `blocks`, `ascii`) |
| `r` | Force reload `config.toml` |

## Run the tests

```bash
cargo test
```

The test suite verifies CLI parsing (including `--icon`), starter `config.toml` round-trip
parsing, exact border-width alignment across all 10 presets, rendering across all 20 distros
and 6 logo modes, all layout/border/column combinations, and all 6 image protocols against a
programmatically generated PNG.

## Project layout

```text
.
├── Cargo.toml                  Dependencies and LTO release profile
├── examples/
│   └── config.toml             Minimal starter config example
└── src/
    ├── main.rs                 CLI entrypoint, subcommands, benchmark and tests
    ├── cli.rs                  Clap flags and overrides
    ├── color.rs                TrueColor / 256 / 16 ANSI engine, 2D gradients, visible width
    ├── config/
    │   ├── mod.rs              TOML schema, recursive preset merge, starter generator
    │   └── presets.rs          10 built-in theme and layout presets
    ├── logo/
    │   ├── mod.rs              Cached logo engine dispatcher
    │   ├── distros.rs          20 built-in distro ASCII logos, palettes and 3D masks
    │   ├── spin2d.rs           Centered flat 2D Y-axis spinning ASCII renderer
    │   ├── spin3d.rs           Z-buffered 3D extruded logo rasterizer
    │   ├── effects.rs          Color shaders, 3D donut and matrix digital rain
    │   ├── image_render.rs     Kitty, Sixel, iTerm2, Half-Block, Braille and GIF renderer
    │   └── frames.rs           Custom frame-by-frame ASCII animation loader
    ├── modules/
    │   ├── mod.rs              28 module evaluators, inline template and color-tag engine
    │   └── bars.rs             Progress bars and threshold/gradient gauges
    ├── render/
    │   ├── mod.rs              Layout compositor (left/right/top/bottom, 1-2 columns)
    │   ├── border.rs           9 box-drawing styles with animated 2D gradient borders
    │   └── loop_runner.rs      120 FPS flicker-free loop, hot-reload and live hotkeys
    └── sys/
        ├── mod.rs              Parallel scoped-thread collector and live delta refresher
        ├── linux.rs            Direct /proc, /sys, /etc/os-release and package DB readers
        ├── windows.rs          Direct Win32 Registry & Toolhelp32 process-tree collectors
        ├── macos.rs            macOS sysctl, Homebrew and system collectors
        └── common.rs           Shared local-IP socket lookup and formatters
```

## License

This project is licensed under the **GNU General Public License v3.0**. You may use, modify
and distribute it under the terms of that license; derivative works must also be released
under GPL-3.0. See [LICENSE](LICENSE) for the full text.
