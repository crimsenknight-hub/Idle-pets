use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Quat, Vec2};
use pitterpat_core::model::Model;
use pitterpat_core::raster::{Canvas, Outline, Shot};
use pitterpat_core::rig::Pose;
use pitterpat_core::wardrobe::Outfit;
use pitterpat_core::wear::Accessory;
use pitterpat_core::yard::{self, Layer};
use std::f32::consts::PI;
use std::io::Write;

fn main() {
    tags();
    collars();
    accessories();
    spots();
    closeups();
}

fn tags() {
    let side = 120usize;
    let cols = 5usize;
    let width = cols * side;
    let height = 5 * side;
    let mut sheet = vec![0u32; width * height];
    for tag in 1u8..=25 {
        let mut layer = Layer::new(side, side);
        yard::tag(&mut layer, Vec2::new(side as f32 * 0.5, side as f32 * 0.48), 2.6, tag, "");
        let i = tag as usize - 1;
        stamp(&mut sheet, width, (i % cols) * side, (i / cols) * side, side, &layer);
    }
    write_pam("/tmp/acc-tags.pam", width, height, &sheet);

    let side = 150usize;
    let cols = 5usize;
    let width = cols * side;
    let height = 5 * side;
    let mut sheet = vec![255u8; width * height * 4];
    for charm in 12u8..=36 {
        let tile = portrait(
            Species::MaineCoon,
            Outfit { charm_right: charm, collar: 1, ..Outfit::NONE },
            side,
            -PI * 0.5,
        );
        let i = charm as usize - 12;
        blit(&mut sheet, width, &tile, side, i % cols, i / cols);
    }
    write_rgba("/tmp/acc-tags-worn.pam", width, height, &sheet);
}

fn collars() {
    let side = 170usize;
    let cols = 6usize;
    let width = cols * side;
    let height = 7 * side;
    let mut sheet = vec![255u8; width * height * 4];
    for collar in 1u8..=21 {
        for (view, yaw) in [(0usize, -PI * 0.5), (1usize, 0.0)] {
            let tile = portrait(Species::MaineCoon, Outfit { collar, ..Outfit::NONE }, side, yaw);
            let i = (collar as usize - 1) * 2 + view;
            blit(&mut sheet, width, &tile, side, i % cols, i / cols);
        }
    }
    write_rgba("/tmp/acc-collars.pam", width, height, &sheet);
}

fn accessories() {
    let side = 150usize;
    let cols = 8usize;
    hat_sheet(1, 21, "/tmp/acc-hats-a.pam");
    hat_sheet(22, 41, "/tmp/acc-hats-b.pam");
    let charms = 36usize;
    let extras = 11usize;
    let rows = (charms * 2).div_ceil(cols) + (extras * 2).div_ceil(cols);
    let width = cols * side;
    let height = rows * side;
    let mut sheet = vec![255u8; width * height * 4];
    let mut i = 0usize;
    for charm in 1u8..=36 {
        for yaw in [-PI * 0.5, 0.0] {
            let tile = portrait(Species::MaineCoon, Outfit { charm_left: charm, ..Outfit::NONE }, side, yaw);
            blit(&mut sheet, width, &tile, side, i % cols, i / cols);
            i += 1;
        }
    }
    i = i.div_ceil(cols) * cols;
    for extra in 1u8..=11 {
        for yaw in [-PI * 0.5, 0.0] {
            let tile = portrait(Species::MaineCoon, Outfit { extra, ..Outfit::NONE }, side, yaw);
            blit(&mut sheet, width, &tile, side, i % cols, i / cols);
            i += 1;
        }
    }
    write_rgba("/tmp/acc-charms-extras.pam", width, height, &sheet);
}

fn hat_sheet(from: u8, to: u8, path: &str) {
    let side = 150usize;
    let cols = 8usize;
    let count = (to - from + 1) as usize * 2;
    let rows = count.div_ceil(cols);
    let width = cols * side;
    let height = rows * side;
    let mut sheet = vec![255u8; width * height * 4];
    let mut i = 0usize;
    for hat in from..=to {
        for yaw in [-PI * 0.5, 0.0] {
            let tile = portrait(Species::MaineCoon, Outfit { hat, ..Outfit::NONE }, side, yaw);
            blit(&mut sheet, width, &tile, side, i % cols, i / cols);
            i += 1;
        }
    }
    write_rgba(path, width, height, &sheet);
}

fn closeups() {
    let side = 220usize;
    let items = [
        Outfit { extra: 6, ..Outfit::NONE },
        Outfit { extra: 7, ..Outfit::NONE },
        Outfit { extra: 10, ..Outfit::NONE },
        Outfit { collar: 18, ..Outfit::NONE },
        Outfit { collar: 1, ..Outfit::NONE },
        Outfit { collar: 13, ..Outfit::NONE },
        Outfit { collar: 20, ..Outfit::NONE },
        Outfit { extra: 1, ..Outfit::NONE },
        Outfit { extra: 8, ..Outfit::NONE },
        Outfit { extra: 5, ..Outfit::NONE },
        Outfit { extra: 11, ..Outfit::NONE },
        Outfit { extra: 9, ..Outfit::NONE },
        Outfit { charm_right: 25, ..Outfit::NONE },
        Outfit { charm_right: 32, ..Outfit::NONE },
    ];
    let cols = 4usize;
    let width = cols * side;
    let height = items.len().div_ceil(2) * side;
    let shots: Vec<_> = items
        .into_iter()
        .flat_map(|outfit| [(Species::MaineCoon, outfit, -PI * 0.5), (Species::MaineCoon, outfit, 0.0)])
        .collect();
    let mut sheet = vec![255u8; width * height * 4];
    for (i, (who, outfit, yaw)) in shots.into_iter().enumerate() {
        let tile = portrait(who, outfit, side, yaw);
        blit(&mut sheet, width, &tile, side, i % cols, i / cols);
    }
    write_rgba("/tmp/acc-close.pam", width, height, &sheet);
}

fn spots() {
    let side = 160usize;
    let species = [Species::Horse, Species::Dolphin, Species::Bunny, Species::Penguin, Species::Frog];
    let outfits = [
        Outfit { hat: 12, ..Outfit::NONE },
        Outfit { hat: 6, ..Outfit::NONE },
        Outfit { charm_left: 1, collar: 13, ..Outfit::NONE },
        Outfit { extra: 6, ..Outfit::NONE },
        Outfit { extra: 1, ..Outfit::NONE },
    ];
    let width = outfits.len() * 2 * side;
    let height = species.len() * side;
    let mut sheet = vec![255u8; width * height * 4];
    for (row, who) in species.into_iter().enumerate() {
        for (col, outfit) in outfits.into_iter().enumerate() {
            for (view, yaw) in [(0usize, -PI * 0.5), (1usize, 0.0)] {
                let tile = portrait(who, outfit, side, yaw);
                blit(&mut sheet, width, &tile, side, col * 2 + view, row);
            }
        }
    }
    write_rgba("/tmp/acc-spots.pam", width, height, &sheet);
}

fn portrait(species: Species, outfit: Outfit, side: usize, yaw: f32) -> Vec<u8> {
    let model = Model::dressed(species, 0, Accessory::None, outfit, 0.016);
    let pose = Pose::rest(&model.blueprint).turned(&model.blueprint, Quat::from_rotation_z(yaw));
    let mut canvas = Canvas::default();
    canvas.draw(
        &model,
        &pose,
        &Shot { scale: side as f32 * 0.70, outline: Outline::Sticker, shadow: false, fine: true },
    );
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

fn stamp(sheet: &mut [u32], width: usize, x0: usize, y0: usize, side: usize, layer: &Layer) {
    for y in 0..side {
        for x in 0..side {
            sheet[(y0 + y) * width + x0 + x] = layer.pixels[y * side + x];
        }
    }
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

fn write_pam(path: &str, width: usize, height: usize, pixels: &[u32]) {
    let mut bytes = Vec::with_capacity(pixels.len() * 4);
    for p in pixels {
        let [r, g, b, a] = p.to_le_bytes();
        let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
        bytes.extend([whole(r), whole(g), whole(b), a]);
    }
    write_rgba(path, width, height, &bytes);
}

fn write_rgba(path: &str, width: usize, height: usize, bytes: &[u8]) {
    let mut out = std::fs::File::create(path).unwrap();
    write!(out, "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
        .unwrap();
    out.write_all(bytes).unwrap();
}
