use pitterpat_core::anatomy::{Blueprint, Part};
use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Quat, Vec3};
use pitterpat_core::model::{Model, field};
use pitterpat_core::raster::{Canvas, Outline, Shot};
use pitterpat_core::rig::Pose;
use pitterpat_core::sdf::Shape;
use pitterpat_core::wardrobe::{Outfit, Slot};
use pitterpat_core::wear::Accessory;
use std::f32::consts::PI;
use std::io::Write;
use std::sync::Mutex;
use std::thread;

const CELL: f32 = 0.048;
const SCALE: f32 = 72.0;
const SHEET: usize = 108;

#[derive(Clone)]
struct Flag {
    species: &'static str,
    slot: &'static str,
    design: u8,
    name: String,
    reasons: Vec<&'static str>,
    visible: u32,
    gap: f32,
    size: f32,
    edge: u32,
}

fn slots() -> [(Slot, u8); 4] {
    [(Slot::Collar, 10), (Slot::CharmLeft, 10), (Slot::CharmRight, 10), (Slot::Hat, 40)]
}

fn outfit_of(slot: Slot, design: u8) -> Outfit {
    let mut outfit = Outfit::NONE;
    outfit.set(slot, design);
    outfit
}

fn samples(part: &Part) -> (Vec3, f32, Vec<Vec3>) {
    match part.shape {
        Shape::Ball { c, r, q } => {
            let reach = r.max_element();
            let mut pts = vec![c];
            for axis in [Vec3::X, Vec3::Y, Vec3::Z, -Vec3::X, -Vec3::Y, -Vec3::Z] {
                pts.push(c + q * (axis * r * 0.72));
            }
            (c, reach, pts)
        }
        Shape::Cone { a, b, ra, rb, .. } => {
            let mid = (a + b) * 0.5;
            let reach = ra.max(rb).max((b - a).length() * 0.5);
            (mid, reach, vec![a, b, mid, a.lerp(b, 0.25), a.lerp(b, 0.75)])
        }
        Shape::Ring { c, q, major, minor } => {
            let mut pts = vec![c];
            for i in 0..8 {
                let t = i as f32 / 8.0 * std::f32::consts::TAU;
                pts.push(c + q * Vec3::new(t.cos() * major, t.sin() * major, 0.0));
            }
            (c, major + minor, pts)
        }
    }
}

fn body_box(b: &Blueprint) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for part in &b.parts {
        let (c, reach, _) = samples(part);
        lo = lo.min(c - Vec3::splat(reach));
        hi = hi.max(c + Vec3::splat(reach));
    }
    (lo, hi)
}

fn item_box(parts: &[Part]) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for part in parts {
        let (c, reach, _) = samples(part);
        lo = lo.min(c - Vec3::splat(reach));
        hi = hi.max(c + Vec3::splat(reach));
    }
    (lo, hi)
}

fn pose_of(b: &Blueprint) -> Pose {
    let mut pose = Pose::rest(b);
    pose.head = Quat::from_rotation_y(-0.25);
    let aside = if b.swim.is_some() && b.arms.is_empty() { 0.33 } else { 0.42 };
    pose.turned(b, Quat::from_rotation_z(-PI * aside))
}

fn draw(species: Species, outfit: Outfit) -> Canvas {
    let model = Model::dressed(species, 0, Accessory::None, outfit, CELL);
    let pose = pose_of(&model.blueprint);
    let mut canvas = Canvas::default();
    canvas.draw(&model, &pose, &Shot { scale: SCALE, outline: Outline::None, shadow: false, fine: false });
    canvas
}

fn portrait_tile(species: Species, outfit: Outfit, side: usize) -> Vec<u8> {
    let model = Model::dressed(species, 0, Accessory::None, outfit, 0.032);
    let pose = pose_of(&model.blueprint);
    let mut canvas = Canvas::default();
    canvas.draw(
        &model,
        &pose,
        &Shot { scale: side as f32 * 0.72, outline: Outline::Sticker, shadow: false, fine: true },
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

fn edge_hits(canvas: &Canvas) -> u32 {
    let w = canvas.width;
    let h = canvas.height;
    let mut n = 0u32;
    for x in 0..w {
        if canvas.pixels[x] >> 24 > 40 {
            n += 1;
        }
        if canvas.pixels[(h - 1) * w + x] >> 24 > 40 {
            n += 1;
        }
    }
    for y in 0..h {
        if canvas.pixels[y * w] >> 24 > 40 {
            n += 1;
        }
        if canvas.pixels[y * w + w - 1] >> 24 > 40 {
            n += 1;
        }
    }
    n
}

fn visible_diff(bare: &Canvas, dressed: &Canvas) -> u32 {
    let n = bare.pixels.len().min(dressed.pixels.len());
    let mut seen = 0u32;
    for i in 0..n {
        let a = bare.pixels[i];
        let b = dressed.pixels[i];
        if a == b {
            continue;
        }
        let aa = a >> 24;
        let ba = b >> 24;
        if ba < 28 {
            continue;
        }
        let dr = ((a & 255) as i32 - (b & 255) as i32).unsigned_abs();
        let dg = (((a >> 8) & 255) as i32 - ((b >> 8) & 255) as i32).unsigned_abs();
        let db = (((a >> 16) & 255) as i32 - ((b >> 16) & 255) as i32).unsigned_abs();
        if ba > aa + 12 || dr + dg + db > 36 {
            seen += 1;
        }
    }
    seen
}

fn inspect(species: Species, slot: Slot, design: u8, bare: &Canvas) -> Flag {
    let b = species.blueprint();
    let outfit = outfit_of(slot, design);
    let parts = outfit.parts(&b);
    let name = Outfit::names(slot)[(design as usize - 1).min(Outfit::names(slot).len() - 1)].to_string();
    let mut reasons = Vec::new();
    if parts.is_empty() {
        reasons.push("empty");
        return Flag {
            species: species.id(),
            slot: slot.id(),
            design,
            name,
            reasons,
            visible: 0,
            gap: 9.0,
            size: 0.0,
            edge: 0,
        };
    }
    let (blo, bhi) = body_box(&b);
    let (ilo, ihi) = item_box(&parts);
    let body_span = (bhi - blo).max_element().max(0.05);
    let item_span = (ihi - ilo).max_element();
    let size = item_span / body_span;
    let mut closest = f32::MAX;
    let mut buried = 0usize;
    let mut total = 0usize;
    for part in &parts {
        let (_, _, pts) = samples(part);
        for p in pts {
            total += 1;
            let d = field(&b.parts, p);
            closest = closest.min(d);
            if d < -0.012 {
                buried += 1;
            }
        }
    }
    let gap = closest;
    let pad = 0.22 + b.head_radius.max_element() * 0.85;
    let outside_box = ilo.x < blo.x - pad
        || ilo.y < blo.y - pad
        || ilo.z < blo.z - pad
        || ihi.x > bhi.x + pad
        || ihi.y > bhi.y + pad
        || ihi.z > bhi.z + pad + b.head_radius.z * 1.6;
    let dressed = draw(species, outfit);
    let visible = visible_diff(bare, &dressed);
    let edge = edge_hits(&dressed).saturating_sub(edge_hits(bare));
    let vis_floor = match slot {
        Slot::Collar => 18,
        Slot::Hat => 8,
        _ => 6,
    };
    if visible < vis_floor {
        reasons.push("invisible");
    }
    if buried * 5 > total * 4 && visible < 10 {
        reasons.push("buried");
    }
    let float_limit = match slot {
        Slot::Hat => 0.22 + b.head_radius.max_element() * 0.85,
        Slot::Collar => 0.08,
        _ => 0.12 + b.neck_ring * 0.8,
    };
    if gap > float_limit {
        reasons.push("floating");
    }
    let size_limit = match slot {
        Slot::Hat => 1.55,
        Slot::Collar => 1.05,
        _ => 0.95,
    };
    if size > size_limit {
        reasons.push("oversized");
    }
    if outside_box {
        reasons.push("outside-body");
    }
    if edge > 3 {
        reasons.push("clipped");
    }
    Flag { species: species.id(), slot: slot.id(), design, name, reasons, visible, gap, size, edge }
}

fn check_species(species: Species) -> (usize, Vec<Flag>) {
    let bare = draw(species, Outfit::NONE);
    let mut flags = Vec::new();
    let mut n = 0usize;
    for (slot, most) in slots() {
        for design in 1..=most {
            n += 1;
            let flag = inspect(species, slot, design, &bare);
            if !flag.reasons.is_empty() {
                flags.push(flag);
            }
        }
    }
    (n, flags)
}

fn run_scan(dir: &str) {
    let workers = thread::available_parallelism().map(|n| n.get()).unwrap_or(4).max(1);
    let all = Species::ALL;
    let next = Mutex::new(0usize);
    let rows = Mutex::new(Vec::<(u32, String)>::new());
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let i = {
                        let mut n = next.lock().unwrap();
                        let i = *n;
                        *n += 1;
                        i
                    };
                    if i >= all.len() {
                        break;
                    }
                    let species = all[i];
                    let bare = draw(species, Outfit::NONE);
                    let mut local = Vec::new();
                    for (slot, most) in slots() {
                        for design in 1..=most {
                            let dressed = draw(species, outfit_of(slot, design));
                            let vis = visible_diff(&bare, &dressed);
                            if vis < 14 {
                                local.push((
                                    vis,
                                    format!(
                                        "{} {} {} {} vis={vis}",
                                        species.id(),
                                        slot.id(),
                                        design,
                                        Outfit::names(slot)[design as usize - 1]
                                    ),
                                ));
                            }
                        }
                    }
                    rows.lock().unwrap().extend(local);
                }
            });
        }
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|r| r.0);
    let mut out = std::fs::File::create(format!("{dir}/qa-lowvis.txt")).unwrap();
    for (_, line) in &rows {
        writeln!(out, "{line}").unwrap();
        println!("{line}");
    }
    println!("lowvis {}", rows.len());
}

fn run_check(dir: &str) {
    let workers = thread::available_parallelism().map(|n| n.get()).unwrap_or(4).max(1);
    let all = Species::ALL;
    let next = Mutex::new(0usize);
    let checked = Mutex::new(0usize);
    let flags = Mutex::new(Vec::<Flag>::new());
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let i = {
                        let mut n = next.lock().unwrap();
                        let i = *n;
                        *n += 1;
                        i
                    };
                    if i >= all.len() {
                        break;
                    }
                    let (n, found) = check_species(all[i]);
                    *checked.lock().unwrap() += n;
                    flags.lock().unwrap().extend(found);
                }
            });
        }
    });
    let mut flags = flags.into_inner().unwrap();
    flags.sort_by(|a, b| {
        b.reasons
            .len()
            .cmp(&a.reasons.len())
            .then(b.gap.partial_cmp(&a.gap).unwrap())
            .then(a.visible.cmp(&b.visible))
    });
    let checked = *checked.lock().unwrap();
    let mut report = std::fs::File::create(format!("{dir}/qa-report.txt")).unwrap();
    writeln!(report, "checked {checked}").unwrap();
    writeln!(report, "failed {}", flags.len()).unwrap();
    for flag in &flags {
        writeln!(
            report,
            "{} {} {} {} vis={} gap={:.3} size={:.2} edge={} {}",
            flag.species,
            flag.slot,
            flag.design,
            flag.name,
            flag.visible,
            flag.gap,
            flag.size,
            flag.edge,
            flag.reasons.join(",")
        )
        .unwrap();
    }
    println!("checked {checked}");
    println!("failed {}", flags.len());
    for flag in flags.iter().take(40) {
        println!(
            "{} {} {} {} vis={} gap={:.3} size={:.2} edge={} {}",
            flag.species,
            flag.slot,
            flag.design,
            flag.name,
            flag.visible,
            flag.gap,
            flag.size,
            flag.edge,
            flag.reasons.join(",")
        );
    }
}

fn sheet_group(dir: &str, name: &str, species: &[Species]) {
    let cols = 5usize;
    let rows = species.len();
    let width = cols * SHEET;
    let height = rows * SHEET;
    let mut sheet = vec![255u8; width * height * 4];
    let picks = [
        Outfit::NONE,
        Outfit { collar: 1, ..Outfit::NONE },
        Outfit { charm_left: 1, ..Outfit::NONE },
        Outfit { charm_right: 12, ..Outfit::NONE },
        Outfit { hat: 2, ..Outfit::NONE },
    ];
    for (row, &who) in species.iter().enumerate() {
        for (col, outfit) in picks.into_iter().enumerate() {
            let tile = portrait_tile(who, outfit, SHEET);
            blit(&mut sheet, width, &tile, SHEET, col, row);
        }
    }
    write_pam(&format!("{dir}/{name}.pam"), width, height, &sheet);
}

fn extra_hats(dir: &str, name: &str, species: &[Species], hats: &[u8]) {
    let cols = hats.len();
    let rows = species.len();
    let width = cols * SHEET;
    let height = rows * SHEET;
    let mut sheet = vec![255u8; width * height * 4];
    for (row, &who) in species.iter().enumerate() {
        for (col, &hat) in hats.iter().enumerate() {
            let tile = portrait_tile(who, Outfit { hat, ..Outfit::NONE }, SHEET);
            blit(&mut sheet, width, &tile, SHEET, col, row);
        }
    }
    write_pam(&format!("{dir}/{name}.pam"), width, height, &sheet);
}

fn run_sheets(dir: &str) {
    let all = Species::ALL;
    sheet_group(dir, "qa-species-1", &all[0..13]);
    sheet_group(dir, "qa-species-2", &all[13..26]);
    sheet_group(dir, "qa-species-3", &all[26..39]);
    sheet_group(dir, "qa-species-4", &all[39..52]);
    extra_hats(
        dir,
        "qa-hats-land",
        &[Species::MaineCoon, Species::Bunny, Species::Penguin, Species::Horse],
        &[5, 6, 12, 16, 18, 27, 32, 35],
    );
    extra_hats(
        dir,
        "qa-hats-sea",
        &[Species::Goldfish, Species::Jellyfish, Species::Octopus, Species::WhaleShark],
        &[5, 6, 12, 16, 18, 27, 32, 35],
    );
    let collar_who =
        [Species::MaineCoon, Species::Hedgehog, Species::Goldfish, Species::Jellyfish, Species::Eel];
    let cols = 5usize;
    let rows = collar_who.len();
    let width = cols * SHEET;
    let height = rows * SHEET;
    let mut sheet = vec![255u8; width * height * 4];
    for (row, who) in collar_who.into_iter().enumerate() {
        for (col, outfit) in [
            Outfit { collar: 1, ..Outfit::NONE },
            Outfit { charm_left: 2, ..Outfit::NONE },
            Outfit { charm_right: 14, ..Outfit::NONE },
            Outfit { hat: 16, ..Outfit::NONE },
            Outfit { hat: 5, ..Outfit::NONE },
        ]
        .into_iter()
        .enumerate()
        {
            let tile = portrait_tile(who, outfit, SHEET);
            blit(&mut sheet, width, &tile, SHEET, col, row);
        }
    }
    write_pam(&format!("{dir}/qa-necks-halos.pam"), width, height, &sheet);
}

fn dump_worst(dir: &str, report: &str) {
    let text = std::fs::read_to_string(report).unwrap_or_default();
    let mut n = 0usize;
    let cols = 6usize;
    let mut tiles = Vec::new();
    for line in text.lines().skip(2) {
        if n >= 24 {
            break;
        }
        let mut bits = line.split_whitespace();
        let Some(id) = bits.next() else { continue };
        let Some(slot) = bits.next() else { continue };
        let Some(design) = bits.next().and_then(|s| s.parse::<u8>().ok()) else { continue };
        let Some(species) = Species::from_id(id) else { continue };
        let slot = match slot {
            "collar" => Slot::Collar,
            "charm" | "charm-left" => Slot::CharmLeft,
            "charm-right" | "tag" => Slot::CharmRight,
            "hat" => Slot::Hat,
            _ => continue,
        };
        tiles.push(portrait_tile(species, outfit_of(slot, design), SHEET));
        n += 1;
    }
    if tiles.is_empty() {
        return;
    }
    let rows = tiles.len().div_ceil(cols);
    let width = cols * SHEET;
    let height = rows * SHEET;
    let mut sheet = vec![255u8; width * height * 4];
    for (i, tile) in tiles.iter().enumerate() {
        blit(&mut sheet, width, tile, SHEET, i % cols, i / cols);
    }
    write_pam(&format!("{dir}/qa-worst.pam"), width, height, &sheet);
}

fn closeups(dir: &str) {
    let side = 160usize;
    let rows_spec: &[(&[Species], &[Outfit])] = &[
        (
            &[
                Species::MaineCoon,
                Species::SeaLion,
                Species::Eel,
                Species::Turtle,
                Species::Seahorse,
                Species::SeaOtter,
                Species::Chicken,
            ],
            &[
                Outfit::NONE,
                Outfit { hat: 16, ..Outfit::NONE },
                Outfit { hat: 24, ..Outfit::NONE },
                Outfit { hat: 3, ..Outfit::NONE },
                Outfit { hat: 26, ..Outfit::NONE },
                Outfit { hat: 2, ..Outfit::NONE },
            ],
        ),
        (
            &[
                Species::Turtle,
                Species::Tortoise,
                Species::Seahorse,
                Species::Eel,
                Species::Gecko,
                Species::Mouse,
                Species::Bunny,
                Species::Duck,
                Species::Horse,
                Species::MaineCoon,
            ],
            &[
                Outfit::NONE,
                Outfit { charm_left: 3, ..Outfit::NONE },
                Outfit { charm_left: 10, ..Outfit::NONE },
                Outfit { charm_right: 14, ..Outfit::NONE },
                Outfit { charm_right: 15, ..Outfit::NONE },
                Outfit { collar: 1, charm_left: 1, charm_right: 12, ..Outfit::NONE },
            ],
        ),
    ];
    for (si, (who, outfits)) in rows_spec.iter().enumerate() {
        let cols = outfits.len();
        let rows = who.len();
        let width = cols * side;
        let height = rows * side;
        let mut sheet = vec![255u8; width * height * 4];
        for (row, &species) in who.iter().enumerate() {
            for (col, &outfit) in outfits.iter().enumerate() {
                let tile = portrait_tile(species, outfit, side);
                blit(&mut sheet, width, &tile, side, col, row);
            }
        }
        write_pam(&format!("{dir}/qa-close-{si}.pam"), width, height, &sheet);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map(String::as_str).unwrap_or("/tmp/wardrobe-qa");
    let mode = args.get(2).map(String::as_str).unwrap_or("both");
    std::fs::create_dir_all(dir).unwrap();
    if mode == "check" || mode == "both" {
        run_check(dir);
    }
    if mode == "scan" {
        run_scan(dir);
    }
    if mode == "close" {
        closeups(dir);
    }
    if mode == "eel" {
        let side = 220usize;
        let who = Species::Eel;
        let outfits = [
            Outfit::NONE,
            Outfit { hat: 2, ..Outfit::NONE },
            Outfit { hat: 16, ..Outfit::NONE },
            Outfit { hat: 5, ..Outfit::NONE },
            Outfit { collar: 1, ..Outfit::NONE },
        ];
        let width = outfits.len() * side;
        let mut sheet = vec![255u8; width * side * 4];
        for (col, outfit) in outfits.into_iter().enumerate() {
            let tile = portrait_tile(who, outfit, side);
            blit(&mut sheet, width, &tile, side, col, 0);
        }
        write_pam(&format!("{dir}/qa-eel.pam"), width, side, &sheet);
    }
    if mode == "debug" {
        for id in ["eel", "sealion", "turtle", "mainecoon", "goldfish"] {
            let s = Species::from_id(id).unwrap();
            let b = s.blueprint();
            println!(
                "{} head={:?} r={:?} atlas={:?} neck={:?} thorax={:?} span={:.3}",
                id,
                b.head_centre,
                b.head_radius,
                b.spine.atlas,
                b.spine.neck,
                b.spine.waist,
                b.head_radius.max_element()
            );
            let parts = Outfit { hat: 16, ..Outfit::NONE }.parts(&b);
            for p in &parts {
                let (c, reach, _) = samples(p);
                println!("  halo c={c:?} reach={reach:.3} bone={}", p.bone);
            }
            let parts = Outfit { hat: 2, ..Outfit::NONE }.parts(&b);
            if let Some(p) = parts.first() {
                let (c, _, _) = samples(p);
                println!("  crown c={c:?}");
            }
        }
    }
    if mode == "sheets" || mode == "both" {
        run_sheets(dir);
        dump_worst(dir, &format!("{dir}/qa-report.txt"));
    }
}
