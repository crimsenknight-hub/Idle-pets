use pitterpat_core::animals::Species;
use pitterpat_core::pet::Pet;
use pitterpat_core::raster::{Canvas, Outline};
use pitterpat_core::wardrobe::{HATS, Outfit};
use pitterpat_core::wear::Accessory;
use std::io::Write;

fn portrait(species: Species, outfit: Outfit, accessory: Accessory, side: usize) -> Vec<u8> {
    let mut pet = Pet::with_grain(species, 0, accessory, 1, 0.014);
    pet.outfit = outfit;
    pet.dress(0, accessory);
    let mut canvas = Canvas::default();
    pet.draw_portrait(&mut canvas, side as f32 * 0.78, Outline::Sticker);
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

fn write_pam(path: &str, width: usize, height: usize, sheet: &[u8]) {
    let mut out = std::fs::File::create(path).unwrap();
    write!(out, "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
        .unwrap();
    out.write_all(sheet).unwrap();
}

fn blit(sheet: &mut [u8], width: usize, tile: &[u8], side: usize, col: usize, row: usize) {
    for y in 0..side {
        for x in 0..side {
            let src = (y * side + x) * 4;
            let dst = ((row * side + y) * width + col * side + x) * 4;
            let a = tile[src + 3] as u32;
            for c in 0..3 {
                sheet[dst + c] = ((tile[src + c] as u32 * a + 255 * (255 - a)) / 255) as u8;
            }
            sheet[dst + 3] = 255;
        }
    }
}

fn hat_sheet(path: &str, species: Species, side: usize) {
    let cols = 10usize;
    let rows = HATS.len().div_ceil(cols);
    let width = cols * side;
    let height = rows * side;
    let mut sheet = vec![255u8; width * height * 4];
    for hat in 1..=HATS.len() as u8 {
        let tile = portrait(species, Outfit { hat, ..Outfit::NONE }, Accessory::None, side);
        let i = hat as usize - 1;
        blit(&mut sheet, width, &tile, side, i % cols, i / cols);
    }
    write_pam(path, width, height, &sheet);
}

fn wear_sheet(path: &str, species: Species, side: usize) {
    let accessories =
        [Accessory::Bow, Accessory::PartyHat, Accessory::Crown, Accessory::Flower, Accessory::Beanie];
    let width = accessories.len() * side;
    let mut sheet = vec![255u8; width * side * 4];
    for (i, accessory) in accessories.into_iter().enumerate() {
        let tile = portrait(species, Outfit::NONE, accessory, side);
        blit(&mut sheet, width, &tile, side, i, 0);
    }
    write_pam(path, width, side, &sheet);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map(String::as_str).unwrap_or("/tmp/hats");
    std::fs::create_dir_all(dir).unwrap();
    let side = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(180usize);
    let species =
        [Species::MaineCoon, Species::Wolf, Species::Bunny, Species::Fox, Species::Birb, Species::Goldfish];
    for s in species {
        hat_sheet(&format!("{dir}/{}-hats.pam", s.id()), s, side);
        wear_sheet(&format!("{dir}/{}-wear.pam", s.id()), s, side);
    }
    hat_sheet(&format!("{dir}/mainecoon-hats-desktop.pam"), Species::MaineCoon, 120);
    hat_sheet(&format!("{dir}/wolf-hats-desktop.pam"), Species::Wolf, 120);
}
