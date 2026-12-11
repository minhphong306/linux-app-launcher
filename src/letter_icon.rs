//! Fallback icons for apps that ship none: a coloured rounded square with the
//! app's initials ("Orca" -> "O", "Bruno Pro" -> "BP").

use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use image::{Rgba, RgbaImage};

/// Up to two initials, one per word: "Bruno Pro" -> "BP", "orca" -> "O".
pub fn initials(name: &str) -> String {
    let s: String = name
        .split(|c: char| c.is_whitespace() || matches!(c, '-' | '_' | '.'))
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    if s.is_empty() {
        "?".into()
    } else {
        s
    }
}

const PALETTE: [[u8; 3]; 10] = [
    [53, 132, 228], // blue
    [38, 162, 105], // green
    [229, 165, 10], // yellow
    [198, 70, 0],   // orange
    [224, 27, 36],  // red
    [192, 97, 203], // purple
    [99, 69, 44],   // brown
    [33, 144, 164], // teal
    [230, 97, 0],   // tangerine
    [94, 92, 100],  // slate
];

/// Stable colour per name (FNV-1a hash), so the same app always gets the same colour.
pub fn color(name: &str) -> [u8; 3] {
    let mut h: u32 = 0x811c9dc5;
    for b in name.trim().to_lowercase().bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    PALETTE[(h as usize) % PALETTE.len()]
}

fn mix(c: [u8; 3], with: f32, t: f32) -> [f32; 3] {
    c.map(|v| v as f32 * (1.0 - t) + with * t)
}

/// Render a `size`×`size` RGBA icon. `font` must be a TTF/OTF (ideally bold).
pub fn render(name: &str, size: u32, font: &[u8]) -> Option<RgbaImage> {
    let font = FontRef::try_from_slice(font).ok()?;
    let base = color(name);
    let top = mix(base, 255.0, 0.18);
    let bottom = mix(base, 0.0, 0.12);
    let s = size as f32;
    let mut img = RgbaImage::new(size, size);

    // Rounded square with anti-aliased edges (signed distance field).
    let inset = s * 0.03;
    let half = s / 2.0 - inset;
    let radius = s * 0.22;
    for y in 0..size {
        let t = y as f32 / s;
        let rgb = [0, 1, 2].map(|i| top[i] * (1.0 - t) + bottom[i] * t);
        for x in 0..size {
            let px = (x as f32 + 0.5 - s / 2.0).abs() - (half - radius);
            let py = (y as f32 + 0.5 - s / 2.0).abs() - (half - radius);
            let outside = (px.max(0.0).powi(2) + py.max(0.0).powi(2)).sqrt();
            let d = outside + px.max(py).min(0.0) - radius;
            let a = (0.5 - d).clamp(0.0, 1.0);
            img.put_pixel(
                x,
                y,
                Rgba([rgb[0] as u8, rgb[1] as u8, rgb[2] as u8, (a * 255.0) as u8]),
            );
        }
    }

    // Lay the initials out on one line, then centre their ink bounds.
    let text = initials(name);
    let n = text.chars().count();
    let scale = PxScale::from(s * if n == 1 { 0.58 } else { 0.46 });
    let scaled = font.as_scaled(scale);
    let mut x = 0.0;
    let mut prev = None;
    let mut glyphs = Vec::new();
    for c in text.chars() {
        let id = font.glyph_id(c);
        if let Some(p) = prev {
            x += scaled.kern(p, id);
        }
        glyphs.push(id.with_scale_and_position(scale, point(x, 0.0)));
        x += scaled.h_advance(id);
        prev = Some(id);
    }
    let outlined: Vec<_> = glyphs
        .into_iter()
        .filter_map(|g| font.outline_glyph(g))
        .collect();
    if outlined.is_empty() {
        return Some(img);
    }
    let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for g in &outlined {
        let b = g.px_bounds();
        minx = minx.min(b.min.x);
        miny = miny.min(b.min.y);
        maxx = maxx.max(b.max.x);
        maxy = maxy.max(b.max.y);
    }
    let dx = (s - (maxx - minx)) / 2.0 - minx;
    let dy = (s - (maxy - miny)) / 2.0 - miny;
    for g in &outlined {
        let b = g.px_bounds();
        g.draw(|gx, gy, cov| {
            let x = (b.min.x + dx).round() as i64 + gx as i64;
            let y = (b.min.y + dy).round() as i64 + gy as i64;
            if x < 0 || y < 0 || x >= size as i64 || y >= size as i64 {
                return;
            }
            let p = img.get_pixel_mut(x as u32, y as u32);
            for channel in &mut p.0[..3] {
                *channel = (*channel as f32 * (1.0 - cov) + 255.0 * cov) as u8;
            }
        });
    }
    Some(img)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_work() {
        assert_eq!(initials("Orca"), "O");
        assert_eq!(initials("Bruno Pro"), "BP");
        assert_eq!(initials("my-cool app tool"), "MC");
        assert_eq!(initials("đèn pin"), "ĐP");
        assert_eq!(initials("  "), "?");
    }

    #[test]
    fn color_is_stable() {
        assert_eq!(color("Orca"), color(" orca "));
    }

    #[test]
    fn renders_when_font_available() {
        if let Some(font) = crate::fonts::bold() {
            let img = render("Bruno Pro", 128, &font).unwrap();
            assert_eq!(img.dimensions(), (128, 128));
            assert_eq!(img.get_pixel(0, 0).0[3], 0, "corner is transparent");
            assert_eq!(img.get_pixel(64, 4).0[3], 255, "inside is opaque");
        }
    }
}
