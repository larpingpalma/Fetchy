use std::fs;
use std::path::Path;

use crate::config::LogoConfig;

/// Load custom frame-by-frame ASCII animations from:
/// 1. `inline_frames` in config.toml
/// 2. A directory of text files (sorted lexicographically)
/// 3. A single text file separated by `frame_delimiter` (default `---FRAME---`)
pub fn load_custom_frames(cfg: &LogoConfig) -> Vec<String> {
    if !cfg.inline_frames.is_empty() {
        return cfg.inline_frames.clone();
    }

    let src = cfg.source.trim();
    if src.is_empty() {
        return default_demo_frames();
    }

    let path = Path::new(src);
    if path.is_dir() {
        let mut files: Vec<_> = fs::read_dir(path)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_file())
            .map(|e| e.path())
            .collect();
        files.sort();
        let loaded: Vec<String> = files
            .into_iter()
            .filter_map(|p| fs::read_to_string(p).ok())
            .filter(|s| !s.trim().is_empty())
            .collect();
        if !loaded.is_empty() {
            return loaded;
        }
    } else if path.is_file() {
        if let Ok(content) = fs::read_to_string(path) {
            let delim = if cfg.frame_delimiter.is_empty() {
                "---FRAME---"
            } else {
                cfg.frame_delimiter.as_str()
            };
            let frames: Vec<String> = content
                .split(delim)
                .map(|s| s.trim_matches('\r').to_string())
                .filter(|s| !s.trim().is_empty())
                .collect();
            if !frames.is_empty() {
                return frames;
            }
        }
    }

    default_demo_frames()
}

fn default_demo_frames() -> Vec<String> {
    vec![
        r#"
     ╭───────────╮
     │  ◢█████◣  │
     │  █ ◉ ◉ █  │
     │  ◥█████◤  │
     ╰───────────╯
"#.into(),
        r#"
     ╭───────────╮
     │  ◢█████◣  │
     │  █ ◈ ◈ █  │
     │  ◥█████◤  │
     ╰───────────╯
"#.into(),
        r#"
     ╭───────────╮
     │  ◢█████◣  │
     │  █ ─ ─ █  │
     │  ◥█████◤  │
     ╰───────────╯
"#.into(),
        r#"
     ╭───────────╮
     │  ◢█████◣  │
     │  █ ◈ ◈ █  │
     │  ◥█████◤  │
     ╰───────────╯
"#.into(),
    ]
}
