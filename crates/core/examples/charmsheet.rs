use pitterpat_core::animals::Species;
use pitterpat_core::model::{CELL, Model};
use pitterpat_core::pet::Pet;
use pitterpat_core::raster::{Canvas, Outline, Shot};
use pitterpat_core::rig::Pose;
use pitterpat_core::wardrobe::{Outfit, Slot};
use pitterpat_core::wear::Accessory;
use std::io::Write;

fn portrait_view(species: Species, outfit: Outfit, side: usize, side_view: bool) -> Vec<u8> {
    let mut canvas = Canvas::default();
    if side_view {
        let model = Model::dressed(species, 0, Accessory::None, outfit, CELL);
        let pose = Pose::rest(&model.blueprint);
        canvas.draw(
            &model,
            &pose,
            &Shot { scale: side as f32 * 0.92, outline: Outline::Sticker, shadow: false, fine: true },
        );
    } else {
        let mut pet = Pet::with_grain(species, 0, Accessory::None, 1, 0.014);
        pet.outfit = outfit;
        pet.dress(0, Accessory::None);
        pet.draw_portrait(&mut canvas, side as f32 * 0.92, Outline::Sticker);
    }
    let [x0, y0, x1, y1] = canvas.solid_bounds().map(|v| v as i64);
    let (left, top) = ((x0 + x1 - side as i64) / 2, (y0 + y1 - side as i64) / 2);
    let mut bytes = Vec::with_capacity(side * side * 4);
    for y in top..top + side as i64 {
        for x in left..left + side as i64 {
            let inside = (0..canvas.width as i64).contains(&x) && (0..canvas.height as i64).contains(&y);
            let p = if inside { canvas.pixels[y as usize * canvas.width + x as usize] } else { 0 };
            let [r, g, b, a] = p.to_le_bytes();
            let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
            bytes.extend([whole(r), whole(g), whole(b), a]);
        }
    }
    bytes
}

fn stamp(sheet: &mut [u8], width: usize, x0: usize, y0: usize, text: &str) {
    let mut x = x0;
    for ch in text.chars() {
        let glyph = glyph(ch);
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    let i = ((y0 + row) * width + x + col) * 4;
                    if i + 3 < sheet.len() {
                        sheet[i] = 70;
                        sheet[i + 1] = 52;
                        sheet[i + 2] = 46;
                        sheet[i + 3] = 255;
                    }
                }
            }
        }
        x += 6;
    }
}

fn glyph(ch: char) -> [u8; 7] {
    match ch {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],
        '3' => [0x0E, 0x11, 0x01, 0x06, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        'A'..='Z' | 'a'..='z' => letter(ch.to_ascii_uppercase()),
        ' ' => [0; 7],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        _ => [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F],
    }
}

fn letter(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x01, 0x01, 0x01, 0x01, 0x11, 0x11, 0x0E],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0E, 0x11, 0x10, 0x0E, 0x01, 0x11, 0x0E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        _ => [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F],
    }
}

fn sheet(path: &str, species: Species, outfits: &[(String, Outfit)], side: usize, side_view: bool) {
    let cols = 8usize;
    let rows = outfits.len().div_ceil(cols);
    let label = 16usize;
    let width = cols * side;
    let height = rows * (side + label);
    let mut sheet = vec![255u8; width * height * 4];
    for (i, (name, outfit)) in outfits.iter().enumerate() {
        let tile = portrait_view(species, *outfit, side, side_view);
        let (col, row) = (i % cols, i / cols);
        let top = row * (side + label);
        stamp(&mut sheet, width, col * side + 3, top + 3, name);
        for y in 0..side {
            for x in 0..side {
                let src = (y * side + x) * 4;
                let dst = ((top + label + y) * width + col * side + x) * 4;
                let a = tile[src + 3] as u32;
                for c in 0..3 {
                    sheet[dst + c] = ((tile[src + c] as u32 * a + 255 * (255 - a)) / 255) as u8;
                }
                sheet[dst + 3] = 255;
            }
        }
    }
    let mut out = std::fs::File::create(path).unwrap();
    write!(out, "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
        .unwrap();
    out.write_all(&sheet).unwrap();
}

fn charm_outfits() -> Vec<(String, Outfit)> {
    let mut out = Vec::new();
    for design in 1..=Slot::CharmLeft.most() {
        let outfit = Outfit { collar: 1, charm_left: design, ..Outfit::NONE };
        out.push((format!("{design} {}", Outfit::names(Slot::CharmLeft)[(design - 1) as usize]), outfit));
    }
    out.push(("L15 R14".into(), Outfit { collar: 1, charm_left: 15, charm_right: 14, ..Outfit::NONE }));
    out.push(("L13 R13".into(), Outfit { collar: 1, charm_left: 13, charm_right: 13, ..Outfit::NONE }));
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map(String::as_str).unwrap_or("/tmp");
    let side = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(140usize);
    std::fs::create_dir_all(dir).unwrap();
    let outfits = charm_outfits();
    sheet(&format!("{dir}/mainecoon-charms.pam"), Species::MaineCoon, &outfits, side, false);
    sheet(&format!("{dir}/mainecoon-charms-side.pam"), Species::MaineCoon, &outfits, side, true);
    sheet(&format!("{dir}/bunny-charms.pam"), Species::Bunny, &outfits, side, false);
    sheet(&format!("{dir}/shiba-charms.pam"), Species::Shiba, &outfits, side, false);
}
