use pitterpat_core::animals::Species;
use pitterpat_core::pet::Pet;
use pitterpat_core::raster::{Canvas, Outline};
use pitterpat_core::wardrobe::{Outfit, Slot};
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

fn sheet(path: &str, species: Species, outfits: &[Outfit], accessory: Accessory) {
    let side = 180usize;
    let cols = outfits.len().min(10);
    let rows = outfits.len().div_ceil(cols);
    let width = cols * side;
    let height = rows * side;
    let mut sheet = vec![255u8; width * height * 4];
    for (i, outfit) in outfits.iter().copied().enumerate() {
        let tile = portrait(species, outfit, accessory, side);
        let (col, row) = (i % cols, i / cols);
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
    let mut out = std::fs::File::create(path).unwrap();
    write!(out, "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
        .unwrap();
    out.write_all(&sheet).unwrap();
}

fn designs(slot: Slot) -> Vec<Outfit> {
    (1..=slot.most())
        .map(|design| {
            let mut outfit = Outfit::NONE;
            outfit.set(slot, design);
            outfit
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map(String::as_str).unwrap_or("/tmp");
    for species in [Species::MaineCoon, Species::Wolf] {
        let id = species.id();
        sheet(&format!("{dir}/{id}-collars.pam"), species, &designs(Slot::Collar), Accessory::None);
        sheet(&format!("{dir}/{id}-charms.pam"), species, &designs(Slot::CharmLeft), Accessory::None);
        sheet(&format!("{dir}/{id}-hats.pam"), species, &designs(Slot::Hat), Accessory::None);
        sheet(&format!("{dir}/{id}-clothes.pam"), species, &designs(Slot::Clothes), Accessory::None);
        sheet(&format!("{dir}/{id}-extras.pam"), species, &designs(Slot::Extra), Accessory::None);
        sheet(
            &format!("{dir}/{id}-new-hats.pam"),
            species,
            &(21..=40).map(|hat| Outfit { hat, ..Outfit::NONE }).collect::<Vec<_>>(),
            Accessory::None,
        );
        sheet(
            &format!("{dir}/{id}-new-clothes.pam"),
            species,
            &(11..=20).map(|clothes| Outfit { clothes, ..Outfit::NONE }).collect::<Vec<_>>(),
            Accessory::None,
        );
        sheet(
            &format!("{dir}/{id}-stacked.pam"),
            species,
            &[Outfit {
                collar: 1,
                charm_left: 1,
                charm_right: 12,
                hat: 2,
                clothes: 4,
                extra: 6,
                ..Outfit::NONE
            }],
            Accessory::Scarf,
        );
    }
    let mixed = [
        (
            Species::MaineCoon,
            Outfit {
                collar: 1,
                clothes: 1,
                hat: 11,
                charm_left: 2,
                charm_right: 12,
                extra: 1,
                ..Outfit::NONE
            },
        ),
        (
            Species::Wolf,
            Outfit {
                collar: 4,
                clothes: 4,
                hat: 14,
                charm_left: 5,
                charm_right: 15,
                extra: 2,
                ..Outfit::NONE
            },
        ),
        (
            Species::Bunny,
            Outfit {
                collar: 5,
                clothes: 6,
                hat: 12,
                charm_left: 9,
                charm_right: 20,
                extra: 6,
                ..Outfit::NONE
            },
        ),
        (
            Species::Penguin,
            Outfit {
                collar: 2,
                clothes: 5,
                hat: 8,
                charm_left: 1,
                charm_right: 14,
                extra: 8,
                ..Outfit::NONE
            },
        ),
        (
            Species::Horse,
            Outfit {
                collar: 10,
                clothes: 9,
                hat: 17,
                charm_left: 7,
                charm_right: 18,
                extra: 5,
                ..Outfit::NONE
            },
        ),
        (
            Species::Kitten,
            Outfit {
                collar: 3,
                clothes: 3,
                hat: 20,
                charm_left: 8,
                charm_right: 16,
                extra: 10,
                ..Outfit::NONE
            },
        ),
    ];
    let side = 200usize;
    let width = mixed.len() * side;
    let mut sheet_px = vec![255u8; width * side * 4];
    for (i, (species, outfit)) in mixed.into_iter().enumerate() {
        let tile = portrait(species, outfit, Accessory::None, side);
        for y in 0..side {
            for x in 0..side {
                let src = (y * side + x) * 4;
                let dst = (y * width + i * side + x) * 4;
                let a = tile[src + 3] as u32;
                for c in 0..3 {
                    sheet_px[dst + c] = ((tile[src + c] as u32 * a + 255 * (255 - a)) / 255) as u8;
                }
                sheet_px[dst + 3] = 255;
            }
        }
    }
    let homes = 11usize;
    let home_side = 160usize;
    let mut home_px = vec![255u8; homes * home_side * home_side * 4];
    for style in 0..homes {
        let mut layer = pitterpat_core::yard::Layer::new(home_side, home_side);
        pitterpat_core::yard::home(&mut layer, pitterpat_core::glam::Vec2::new(80.0, 80.0), 1.0, style as u8);
        for y in 0..home_side {
            for x in 0..home_side {
                let p = layer.pixels[y * home_side + x];
                let [r, g, b, a] = p.to_le_bytes();
                let dst = (y * homes * home_side + style * home_side + x) * 4;
                let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
                home_px[dst] = whole(r);
                home_px[dst + 1] = whole(g);
                home_px[dst + 2] = whole(b);
                home_px[dst + 3] = 255;
            }
        }
    }
    let mut homes_out = std::fs::File::create(format!("{dir}/homes.pam")).unwrap();
    write!(
        homes_out,
        "P7\nWIDTH {}\nHEIGHT {home_side}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
        homes * home_side
    )
    .unwrap();
    homes_out.write_all(&home_px).unwrap();
    let mut out = std::fs::File::create(format!("{dir}/wardrobe-contact.pam")).unwrap();
    write!(out, "P7\nWIDTH {width}\nHEIGHT {side}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
        .unwrap();
    out.write_all(&sheet_px).unwrap();
}
