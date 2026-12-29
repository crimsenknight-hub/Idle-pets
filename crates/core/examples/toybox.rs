use pitterpat_core::glam::Vec2;
use pitterpat_core::toybox::{self, STYLES};
use pitterpat_core::yard::{self, Layer, Toy};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let folder = args.get(1).map(String::as_str).unwrap_or(".");
    save(&sheet(), &format!("{folder}/toyboxes.pam"));
    for style in 0..STYLES as u8 {
        save(&one(style, 0, 3.0), &format!("{folder}/toybox-{style}.pam"));
    }
}

fn sheet() -> Layer {
    let scale = 3.0;
    let cell_w = 220;
    let cell_h = 200;
    let cols = STYLES;
    let rows = 4;
    let mut layer = Layer::new(cell_w * cols, cell_h * rows);
    fill(&mut layer, 0xF7F1EA);
    for style in 0..STYLES as u8 {
        let col = style as usize;
        for (row, colour, look) in [(0, 0, scale), (1, 0x7EC8E8, scale), (2, 0xF4B6C2, scale), (3, 0, 1.0)] {
            let at = Vec2::new(
                (col * cell_w) as f32 + cell_w as f32 * 0.5,
                (row * cell_h) as f32 + cell_h as f32 * 0.58,
            );
            toybox::paint(&mut layer, at, look, style, colour);
            yard::toy(&mut layer, at + Vec2::new(0.0, -10.0) * look, look, Toy::Ball, 0.85);
        }
    }
    layer
}

fn one(style: u8, colour: u32, scale: f32) -> Layer {
    let mut layer = Layer::new(180, 160);
    fill(&mut layer, 0xF7F1EA);
    toybox::paint(&mut layer, Vec2::new(90.0, 88.0), scale, style, colour);
    yard::toy(&mut layer, Vec2::new(90.0, 88.0) + Vec2::new(0.0, -10.0) * scale, scale, Toy::Ball, 0.85);
    layer
}

fn fill(layer: &mut Layer, hex: u32) {
    let [r, g, b] = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
    let pixel = u32::from_le_bytes([r, g, b, 255]);
    layer.pixels.fill(pixel);
}

fn save(layer: &Layer, file: &str) {
    let mut out = std::fs::File::create(file).expect("a writable file");
    write!(
        out,
        "P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
        layer.width, layer.height
    )
    .expect("written");
    let mut bytes = Vec::with_capacity(layer.pixels.len() * 4);
    for p in &layer.pixels {
        let [r, g, b, a] = p.to_le_bytes();
        let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
        bytes.extend([whole(r), whole(g), whole(b), a]);
    }
    out.write_all(&bytes).expect("written");
}
