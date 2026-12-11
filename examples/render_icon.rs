//! Regenerate assets/icon-*.png from assets/icon.svg:
//! `cargo run --example render_icon`
use resvg::{tiny_skia, usvg};
use usvg::TreeParsing;

fn main() {
    let svg = std::fs::read("assets/icon.svg").expect("assets/icon.svg");
    let tree = usvg::Tree::from_data(&svg, &usvg::Options::default()).expect("parse svg");
    for size in [48u32, 64, 128, 256, 512] {
        let mut pixmap = tiny_skia::Pixmap::new(size, size).unwrap();
        let scale = size as f32 / tree.size.width();
        resvg::Tree::from_usvg(&tree).render(
            tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let out = format!("assets/icon-{size}.png");
        pixmap.save_png(&out).unwrap();
        println!("wrote {out}");
    }
}
