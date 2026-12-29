use pitterpat_core::glam::Vec2;
use pitterpat_core::toybox::{self, NAMES, STYLES};
use pitterpat_core::yard::{Layer, Toy};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let file = args.get(1).map(String::as_str).unwrap_or("toyboxes.pam");
    let scale = 4.0;
    let cell_w = 280;
    let cell_h = 260;
    let cols = 5;
    let rows = 3;
    let width = cell_w * cols;
    let height = cell_h * rows;
    let mut sheet = Layer::new(width, height);
    fill(&mut sheet, 0xF4EEF6);
    for style in 0..STYLES {
        let ox = style as usize * cell_w;
        stamp(&mut sheet, ox, 0, style, 0, scale);
        label(&mut sheet, ox + 28, 18, NAMES[style as usize]);
    }
    let recolours = [
        (0, 0x7EC8E8, "Treasure sky"),
        (1, 0xF2A0B0, "Basket rose"),
        (2, 0xB7E4C7, "Bin mint"),
        (3, 0xCDB4F0, "Kitty lilac"),
        (4, 0xF6E27A, "Gift lemon"),
    ];
    for (i, (style, colour, name)) in recolours.into_iter().enumerate() {
        let ox = i * cell_w;
        stamp(&mut sheet, ox, cell_h, style, colour, scale);
        label(&mut sheet, ox + 28, cell_h + 18, name);
    }
    for style in 0..STYLES {
        let ox = style as usize * cell_w;
        stamp(&mut sheet, ox, cell_h * 2, style, 0, 1.0);
        label(&mut sheet, ox + 28, cell_h * 2 + 18, "Desktop");
    }
    save(&sheet, file);
}

fn stamp(sheet: &mut Layer, ox: usize, oy: usize, style: u8, colour: u32, scale: f32) {
    let cell_w = 280;
    let cell_h = 260;
    let mut tile = Layer::new(cell_w, cell_h);
    fill(&mut tile, 0xF4EEF6);
    let at = Vec2::new(cell_w as f32 * 0.5, cell_h as f32 * 0.58);
    toybox::paint(&mut tile, at, scale, style, colour);
    pitterpat_core::yard::toy(&mut tile, at + Vec2::new(0.0, -10.0) * scale, scale, Toy::Ball, 0.85);
    blit(sheet, ox, oy, &tile);
}

fn fill(layer: &mut Layer, hex: u32) {
    let [r, g, b] = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
    let pixel = u32::from_le_bytes([r, g, b, 255]);
    layer.pixels.fill(pixel);
}

fn blit(sheet: &mut Layer, ox: usize, oy: usize, tile: &Layer) {
    for y in 0..tile.height {
        for x in 0..tile.width {
            sheet.pixels[(oy + y) * sheet.width + ox + x] = tile.pixels[y * tile.width + x];
        }
    }
}

fn label(layer: &mut Layer, x: usize, y: usize, text: &str) {
    let mut at = x;
    for ch in text.chars() {
        glyph(layer, at, y, ch);
        at += 8;
    }
}

fn glyph(layer: &mut Layer, x: usize, y: usize, ch: char) {
    let bits = bits(ch);
    for (row, bits) in bits.iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4 - col)) != 0 {
                plot(layer, x + col, y + row, 0x3A2742);
            }
        }
    }
}

fn plot(layer: &mut Layer, x: usize, y: usize, hex: u32) {
    if x >= layer.width || y >= layer.height {
        return;
    }
    let [r, g, b] = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
    layer.pixels[y * layer.width + x] = u32::from_le_bytes([r, g, b, 255]);
}

fn bits(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        ' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        _ => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    }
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
        bytes.extend([r, g, b, a]);
    }
    out.write_all(&bytes).expect("written");
}
