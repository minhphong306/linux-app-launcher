//! System font lookup (via fontconfig), shared by the UI and the letter-icon renderer.

use std::process::Command;

/// Load the font fontconfig picks for `pattern`, else the first readable fallback path.
fn system_font(pattern: &str, fallbacks: &[&str]) -> Option<Vec<u8>> {
    let from_fc = Command::new("fc-match")
        .args(["-f", "%{file}", pattern])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .filter(|s| !s.is_empty());
    from_fc
        .into_iter()
        .chain(fallbacks.iter().map(|s| s.to_string()))
        .find_map(|p| std::fs::read(p).ok())
}

/// Regular sans-serif with full Vietnamese coverage (Noto Sans / DejaVu Sans).
pub fn regular() -> Option<Vec<u8>> {
    system_font(
        "sans-serif:lang=vi:style=Regular",
        &[
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ],
    )
}

/// Bold sans-serif with full Vietnamese coverage.
pub fn bold() -> Option<Vec<u8>> {
    system_font(
        "sans-serif:lang=vi:style=Bold",
        &[
            "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        ],
    )
}
