use pitterpat_core::glam::Vec2;
use pitterpat_core::yard::{self, Layer};
use std::io::Write;

fn main() {
    let side = 96usize;
    let cols = 8usize;
    let tag_rows = 2usize;
    let border_rows = 2usize;
    let width = cols * side;
    let height = (tag_rows + border_rows) * side;
    let mut sheet = vec![0u32; width * height];
    for (i, tag) in (11u8..=25).enumerate() {
        let mut layer = Layer::new(side, side);
        yard::tag(&mut layer, Vec2::new(side as f32 * 0.5, side as f32 * 0.5), 2.2, tag, "");
        stamp(&mut sheet, width, (i % cols) * side, (i / cols) * side, side, &layer);
    }
    for border in 1u8..=15 {
        let mut layer = Layer::new(side, side);
        yard::plate(
            &mut layer,
            Vec2::new(side as f32 * 0.5, side as f32 * 0.5),
            1.4,
            yard::Plate {
                name: if border.is_multiple_of(2) { "Mochi" } else { "Butterscotch" },
                design: 0,
                border,
                ink: 0,
                back: 0,
                edge: 0,
            },
        );
        let i = 15 + (border as usize - 1);
        let x0 = (i % cols) * side;
        let y0 = (i / cols) * side;
        for y in 0..side {
            for x in 0..side {
                sheet[(y0 + y) * width + x0 + x] = layer.pixels[y * side + x];
            }
        }
    }
    let mut out = std::fs::File::create("/opt/cursor/artifacts/tags-and-borders.pam").expect("file");
    write!(out, "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
        .unwrap();
    let mut bytes = Vec::with_capacity(sheet.len() * 4);
    for p in sheet {
        let [r, g, b, a] = p.to_le_bytes();
        let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
        bytes.extend([whole(r), whole(g), whole(b), a]);
    }
    out.write_all(&bytes).unwrap();
}

fn stamp(sheet: &mut [u32], width: usize, x0: usize, y0: usize, side: usize, layer: &Layer) {
    for y in 0..side {
        for x in 0..side {
            sheet[(y0 + y) * width + x0 + x] = layer.pixels[y * side + x];
        }
    }
}
