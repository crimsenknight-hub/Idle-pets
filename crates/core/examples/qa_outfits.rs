use pitterpat_core::anatomy::{Blueprint, Part};
use pitterpat_core::animals::Species;
use pitterpat_core::model::field;
use pitterpat_core::pet::Pet;
use pitterpat_core::raster::{Canvas, Outline};
use pitterpat_core::sdf::Shape;
use pitterpat_core::wardrobe::{Outfit, Slot};
use pitterpat_core::wear::Accessory;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;

const SIDE: usize = 72;

#[derive(Clone)]
struct Shot {
    pixels: Vec<u32>,
    width: usize,
    height: usize,
    bounds: [usize; 4],
}

#[derive(Clone)]
struct Flag {
    species: &'static str,
    slot: &'static str,
    design: u8,
    name: &'static str,
    kind: &'static str,
    score: f32,
    detail: String,
}

fn portrait(species: Species, outfit: Outfit) -> Shot {
    let mut pet = Pet::with_grain(species, 0, Accessory::None, 1, 0.014);
    pet.outfit = outfit;
    pet.dress(0, Accessory::None);
    let mut canvas = Canvas::default();
    pet.draw_portrait(&mut canvas, SIDE as f32 * 0.78, Outline::Sticker);
    let bounds = canvas.solid_bounds();
    Shot { pixels: canvas.pixels, width: canvas.width, height: canvas.height, bounds }
}

fn samples(part: &Part) -> Vec<(glam::Vec3, f32)> {
    match part.shape {
        Shape::Ball { c, r, q } => {
            let mut out = vec![(c, r.min_element())];
            for axis in [glam::Vec3::X, glam::Vec3::Y, glam::Vec3::Z] {
                out.push((c + q * (axis * r), r.min_element() * 0.5));
                out.push((c - q * (axis * r), r.min_element() * 0.5));
            }
            out
        }
        Shape::Cone { a, b, ra, rb, .. } => {
            vec![((a + b) * 0.5, ra.min(rb)), (a, ra), (b, rb)]
        }
        Shape::Ring { c, major, minor, .. } => {
            vec![(c + glam::Vec3::X * major, minor), (c, minor)]
        }
    }
}

fn body_span(b: &Blueprint) -> f32 {
    let mut lo = glam::Vec3::splat(f32::MAX);
    let mut hi = glam::Vec3::splat(f32::MIN);
    for part in &b.parts {
        for (p, r) in samples(part) {
            lo = lo.min(p - glam::Vec3::splat(r));
            hi = hi.max(p + glam::Vec3::splat(r));
        }
    }
    (hi - lo).max_element().max(0.2)
}

fn sdf_flags(b: &Blueprint, parts: &[Part], span: f32) -> (f32, f32, f32, usize, usize) {
    let mut outside = 0usize;
    let mut buried = 0usize;
    let mut far = 0usize;
    let mut max_out = f32::MIN;
    let mut min_gap = f32::MAX;
    let mut n = 0usize;
    for part in parts {
        for (p, _) in samples(part) {
            let d = field(&b.parts, p);
            n += 1;
            max_out = max_out.max(d);
            min_gap = min_gap.min(d);
            if d > 0.0 {
                outside += 1;
            }
            if d < -0.02 {
                buried += 1;
            }
            if d > span * 0.28 {
                far += 1;
            }
        }
    }
    let n = n.max(1) as f32;
    (outside as f32 / n, buried as f32 / n, far as f32 / n, max_out as i32 as usize, min_gap as i32 as usize)
}

fn pixel_delta(bare: &Shot, worn: &Shot) -> (usize, usize, usize, f32) {
    let w = bare.width.min(worn.width);
    let h = bare.height.min(worn.height);
    let mut changed = 0usize;
    let mut stray = 0usize;
    let mut solid_bare = 0usize;
    let mut solid_worn = 0usize;
    let [x0, y0, x1, y1] = bare.bounds;
    let pad = 6usize;
    for y in 0..h {
        for x in 0..w {
            let a = bare.pixels[y * bare.width + x];
            let b = worn.pixels[y * worn.width + x];
            if a >> 24 > 96 {
                solid_bare += 1;
            }
            if b >> 24 > 96 {
                solid_worn += 1;
            }
            let da = (a >> 24) as i32;
            let db = (b >> 24) as i32;
            let rgb = |p: u32| [(p & 255) as i32, ((p >> 8) & 255) as i32, ((p >> 16) & 255) as i32];
            let [ar, ag, ab] = rgb(a);
            let [br, bg, bb] = rgb(b);
            let diff = (da - db).abs() + (ar - br).abs() + (ag - bg).abs() + (ab - bb).abs();
            if diff > 48 {
                changed += 1;
                let near = x + pad >= x0 && x < x1 + pad && y + pad >= y0 && y < y1 + pad;
                if !near {
                    stray += 1;
                }
            }
        }
    }
    let grow = if solid_bare == 0 { 0.0 } else { solid_worn as f32 / solid_bare as f32 };
    (changed, stray, solid_bare, grow)
}

fn check_species(species: Species) -> Vec<Flag> {
    let b = species.blueprint();
    let span = body_span(&b);
    let bare = portrait(species, Outfit::NONE);
    let mut flags = Vec::new();
    for slot in [Slot::Clothes, Slot::Extra] {
        for design in 1..=slot.most() {
            let mut outfit = Outfit::NONE;
            outfit.set(slot, design);
            let parts = outfit.parts(&b);
            let name = Outfit::names(slot)[design as usize - 1];
            let (out_frac, buried_frac, far_frac, _, _) = sdf_flags(&b, &parts, span);
            let worn = portrait(species, outfit);
            let (changed, stray, solid, grow) = pixel_delta(&bare, &worn);
            let min_px = (solid / 80).max(8);
            if parts.is_empty() || (changed < min_px && out_frac < 0.08) {
                flags.push(Flag {
                    species: species.id(),
                    slot: slot.id(),
                    design,
                    name,
                    kind: "invisible",
                    score: 1.0 - changed as f32 / min_px.max(1) as f32,
                    detail: format!(
                        "changed={changed} min={min_px} outside={out_frac:.2} buried={buried_frac:.2}"
                    ),
                });
            }
            if far_frac > 0.18 || stray > changed / 3 && stray > 12 {
                flags.push(Flag {
                    species: species.id(),
                    slot: slot.id(),
                    design,
                    name,
                    kind: "detached",
                    score: far_frac.max(stray as f32 / changed.max(1) as f32),
                    detail: format!("far={far_frac:.2} stray={stray} changed={changed}"),
                });
            }
            let wing = slot == Slot::Extra && matches!(design, 6 | 7 | 10);
            let grow_limit = if wing { 1.85 } else { 1.55 };
            if grow > grow_limit || far_frac > 0.35 {
                flags.push(Flag {
                    species: species.id(),
                    slot: slot.id(),
                    design,
                    name,
                    kind: "oversized",
                    score: grow.max(1.0 + far_frac),
                    detail: format!("grow={grow:.2} far={far_frac:.2} outside={out_frac:.2}"),
                });
            }
        }
    }
    flags
}

fn tile(species: Species, outfit: Outfit, side: usize) -> Vec<u8> {
    let mut pet = Pet::with_grain(species, 0, Accessory::None, 1, 0.014);
    pet.outfit = outfit;
    pet.dress(0, Accessory::None);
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

fn write_pam(path: &str, width: usize, height: usize, rgba: &[u8]) {
    let mut out = std::fs::File::create(path).unwrap();
    write!(out, "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
        .unwrap();
    out.write_all(rgba).unwrap();
}

fn glyph(ch: char) -> [u8; 7] {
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
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        _ => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    }
}

fn stamp(sheet: &mut [u8], width: usize, x0: usize, y0: usize, text: &str) {
    for (i, ch) in text.chars().enumerate() {
        let bits = glyph(ch.to_ascii_uppercase());
        for (row, line) in bits.iter().enumerate() {
            for col in 0..5 {
                if line & (1 << (4 - col)) != 0 {
                    let x = x0 + i * 6 + col;
                    let y = y0 + row;
                    if x < width {
                        let dst = (y * width + x) * 4;
                        if dst + 3 < sheet.len() {
                            sheet[dst] = 40;
                            sheet[dst + 1] = 36;
                            sheet[dst + 2] = 48;
                            sheet[dst + 3] = 255;
                        }
                    }
                }
            }
        }
    }
}

fn species_sheet(path: &str, slot: Slot, design: u8, side: usize) {
    let cols = 8usize;
    let rows = Species::ALL.len().div_ceil(cols);
    let label = 16usize;
    let width = cols * side;
    let height = rows * (side + label);
    let mut sheet = vec![255u8; width * height * 4];
    for (i, species) in Species::ALL.iter().copied().enumerate() {
        let mut outfit = Outfit::NONE;
        outfit.set(slot, design);
        let tile = tile(species, outfit, side);
        let (col, row) = (i % cols, i / cols);
        let top = row * (side + label);
        stamp(&mut sheet, width, col * side + 3, top + 3, species.id());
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
    write_pam(path, width, height, &sheet);
}

fn worst_sheet(path: &str, flags: &[Flag], side: usize) {
    let mut seen = Vec::new();
    for flag in flags {
        let key = (flag.species, flag.slot, flag.design);
        if !seen.contains(&key) {
            seen.push(key);
        }
        if seen.len() >= 24 {
            break;
        }
    }
    if seen.is_empty() {
        return;
    }
    let cols = 8usize;
    let rows = seen.len().div_ceil(cols);
    let label = 16usize;
    let width = cols * side;
    let height = rows * (side + label);
    let mut sheet = vec![255u8; width * height * 4];
    for (i, (id, slot, design)) in seen.iter().copied().enumerate() {
        let species = Species::ALL.into_iter().find(|s| s.id() == id).unwrap();
        let slot = if slot == "outfit" { Slot::Clothes } else { Slot::Extra };
        let mut outfit = Outfit::NONE;
        outfit.set(slot, design);
        let tile = tile(species, outfit, side);
        let (col, row) = (i % cols, i / cols);
        let top = row * (side + label);
        stamp(&mut sheet, width, col * side + 3, top + 3, &format!("{id} {design}"));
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
    write_pam(path, width, height, &sheet);
}

fn species_slot_sheet(path: &str, species: Species, slot: Slot, side: usize) {
    let names = Outfit::names(slot);
    let cols = names.len().min(10);
    let rows = names.len().div_ceil(cols);
    let label = 16usize;
    let width = cols * side;
    let height = rows * (side + label);
    let mut sheet = vec![255u8; width * height * 4];
    for (i, _) in names.iter().enumerate() {
        let mut outfit = Outfit::NONE;
        outfit.set(slot, (i + 1) as u8);
        let tile = tile(species, outfit, side);
        let (col, row) = (i % cols, i / cols);
        let top = row * (side + label);
        stamp(&mut sheet, width, col * side + 3, top + 3, &format!("{} {}", i + 1, species.id()));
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
    write_pam(path, width, height, &sheet);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map(String::as_str).unwrap_or("/tmp/qa-outfits");
    std::fs::create_dir_all(dir).unwrap();
    if args.get(2).map(String::as_str) == Some("bare") {
        for species in
            [Species::WhaleShark, Species::Dolphin, Species::Puffer, Species::Birb, Species::MaineCoon]
        {
            species_slot_sheet(&format!("{dir}/{}-clothes.pam", species.id()), species, Slot::Clothes, 160);
            let mut pet = Pet::with_grain(species, 0, Accessory::None, 1, 0.014);
            pet.dress(0, Accessory::None);
            let mut canvas = Canvas::default();
            pet.draw_portrait(&mut canvas, 140.0, Outline::Sticker);
            let mut bytes = Vec::new();
            for p in &canvas.pixels {
                let [r, g, b, a] = p.to_le_bytes();
                let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
                bytes.extend([whole(r), whole(g), whole(b), a]);
            }
            write_pam(&format!("{dir}/{}-bare-only.pam", species.id()), canvas.width, canvas.height, &bytes);
            let mut outfit = Outfit::NONE;
            outfit.set(Slot::Extra, 1);
            pet.outfit = outfit;
            pet.dress(0, Accessory::None);
            let mut canvas = Canvas::default();
            pet.draw_portrait(&mut canvas, 140.0, Outline::Sticker);
            let mut bytes = Vec::new();
            for p in &canvas.pixels {
                let [r, g, b, a] = p.to_le_bytes();
                let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
                bytes.extend([whole(r), whole(g), whole(b), a]);
            }
            write_pam(&format!("{dir}/{}-glasses.pam", species.id()), canvas.width, canvas.height, &bytes);
        }
        return;
    }
    if args.get(2).map(String::as_str) == Some("closeups") {
        for species in [
            Species::Birb,
            Species::Hedgehog,
            Species::Tortoise,
            Species::WhaleShark,
            Species::Dolphin,
            Species::Eel,
            Species::Jellyfish,
            Species::Puffer,
            Species::Octopus,
            Species::Frog,
        ] {
            let id = species.id();
            species_slot_sheet(&format!("{dir}/{id}-clothes.pam"), species, Slot::Clothes, 120);
            species_slot_sheet(&format!("{dir}/{id}-extras.pam"), species, Slot::Extra, 120);
        }
        return;
    }
    let workers = thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(2, 8);
    let flags = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    for worker in 0..workers {
        let flags = flags.clone();
        handles.push(thread::spawn(move || {
            for (i, species) in Species::ALL.iter().copied().enumerate() {
                if i % workers != worker {
                    continue;
                }
                let found = check_species(species);
                flags.lock().unwrap().extend(found);
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let mut flags = flags.lock().unwrap().clone();
    flags.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap().then(a.species.cmp(b.species)));
    let combos = Species::ALL.len() * (Slot::Clothes.most() + Slot::Extra.most()) as usize;
    let mut report = std::fs::File::create(format!("{dir}/report.tsv")).unwrap();
    writeln!(report, "kind\tspecies\tslot\tdesign\tname\tscore\tdetail").unwrap();
    for flag in &flags {
        writeln!(
            report,
            "{}\t{}\t{}\t{}\t{}\t{:.3}\t{}",
            flag.kind, flag.species, flag.slot, flag.design, flag.name, flag.score, flag.detail
        )
        .unwrap();
        println!(
            "{} {} {} {} {} {:.3} {}",
            flag.kind, flag.species, flag.slot, flag.design, flag.name, flag.score, flag.detail
        );
    }
    let invisible = flags.iter().filter(|f| f.kind == "invisible").count();
    let detached = flags.iter().filter(|f| f.kind == "detached").count();
    let oversized = flags.iter().filter(|f| f.kind == "oversized").count();
    println!(
        "checked {combos} combos; flags invisible={invisible} detached={detached} oversized={oversized} total={}",
        flags.len()
    );
    species_sheet(&format!("{dir}/all-sweater-17.pam"), Slot::Clothes, 17, 96);
    species_sheet(&format!("{dir}/all-glasses-1.pam"), Slot::Extra, 1, 96);
    species_sheet(&format!("{dir}/all-bandana-1.pam"), Slot::Clothes, 1, 96);
    species_sheet(&format!("{dir}/all-backpack-8.pam"), Slot::Extra, 8, 96);
    worst_sheet(&format!("{dir}/worst.pam"), &flags, 120);
}
