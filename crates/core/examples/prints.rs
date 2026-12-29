use pitterpat_core::animals::Species;
use pitterpat_core::glam::Vec2;
use pitterpat_core::prints;
use pitterpat_core::yard::Layer;
use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "prints.ppm".into());
    let walkers: Vec<_> = Species::ALL.into_iter().filter(|s| s.tracks().is_some()).collect();
    let cell = 72usize;
    let cols = 6usize;
    let rows = walkers.len().div_ceil(cols);
    let width = cols * cell;
    let height = rows * cell;
    let mut rgb = vec![0xF4u8; width * height * 3];
    for (i, species) in walkers.iter().enumerate() {
        let mut layer = Layer::new(cell, cell);
        let kind = species.tracks().unwrap();
        prints::paint(&mut layer, Vec2::new(36.0, 40.0), 2.4, 1.0, kind, 0);
        let ox = (i % cols) * cell;
        let oy = (i / cols) * cell;
        for y in 0..cell {
            for x in 0..cell {
                let p = layer.pixels[y * cell + x];
                let a = p >> 24;
                let o = ((oy + y) * width + ox + x) * 3;
                for (k, bg) in [0xF4u32, 0xEB, 0xE3].into_iter().enumerate() {
                    rgb[o + k] = ((((p >> (8 * k)) & 255) * a + bg * (255 - a)) / 255) as u8;
                }
            }
        }
        stamp(&mut rgb, width, ox + 4, oy + 4, species.id());
    }
    let mut file = std::fs::File::create(&path).unwrap();
    writeln!(file, "P6 {width} {height} 255").unwrap();
    file.write_all(&rgb).unwrap();
}

fn stamp(rgb: &mut [u8], width: usize, x0: usize, y0: usize, text: &str) {
    let mut x = x0;
    for ch in text.chars().take(10) {
        glyph(rgb, width, x, y0, ch);
        x += 6;
    }
}

fn glyph(rgb: &mut [u8], width: usize, x0: usize, y0: usize, ch: char) {
    let bits = match ch {
        'a' => [0x0E, 0x01, 0x0F, 0x11, 0x0F],
        'b' => [0x10, 0x10, 0x1E, 0x11, 0x1E],
        'c' => [0x0E, 0x11, 0x10, 0x11, 0x0E],
        'd' => [0x01, 0x01, 0x0F, 0x11, 0x0F],
        'e' => [0x0E, 0x11, 0x1F, 0x10, 0x0E],
        'f' => [0x06, 0x08, 0x1C, 0x08, 0x08],
        'g' => [0x0F, 0x11, 0x0F, 0x01, 0x0E],
        'h' => [0x10, 0x10, 0x1E, 0x11, 0x11],
        'i' => [0x04, 0x00, 0x04, 0x04, 0x04],
        'k' => [0x10, 0x12, 0x1C, 0x12, 0x11],
        'l' => [0x0C, 0x04, 0x04, 0x04, 0x0E],
        'm' => [0x1A, 0x15, 0x15, 0x11, 0x11],
        'n' => [0x1E, 0x11, 0x11, 0x11, 0x11],
        'o' => [0x0E, 0x11, 0x11, 0x11, 0x0E],
        'p' => [0x1E, 0x11, 0x1E, 0x10, 0x10],
        'r' => [0x16, 0x19, 0x10, 0x10, 0x10],
        's' => [0x0F, 0x10, 0x0E, 0x01, 0x1E],
        't' => [0x08, 0x1C, 0x08, 0x08, 0x06],
        'u' => [0x11, 0x11, 0x11, 0x13, 0x0D],
        'w' => [0x11, 0x11, 0x15, 0x15, 0x0A],
        'x' => [0x11, 0x0A, 0x04, 0x0A, 0x11],
        'y' => [0x11, 0x11, 0x0F, 0x01, 0x0E],
        _ => [0x00, 0x00, 0x00, 0x00, 0x00],
    };
    for (row, bits) in bits.iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4 - col)) != 0 {
                let o = ((y0 + row) * width + x0 + col) * 3;
                rgb[o] = 0x5A;
                rgb[o + 1] = 0x46;
                rgb[o + 2] = 0x38;
            }
        }
    }
}
