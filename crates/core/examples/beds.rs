use pitterpat_core::anatomy::rgb;
use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use pitterpat_core::homes;
use pitterpat_core::moves::Mood;
use pitterpat_core::pet::{Input, Pet};
use pitterpat_core::raster::{Canvas, Outline, PITCH};
use pitterpat_core::wear::Accessory;
use pitterpat_core::yard::Layer;
use std::f32::consts::{PI, TAU};
use std::path::{Path, PathBuf};
use std::process::Command;

const LIGHT: Vec3 = Vec3::new(-0.392, -0.522, 0.757);
const VIEW: Vec3 = Vec3::new(0.0, -0.867_82, 0.496_88);
const INK: Vec3 = Vec3::new(0.227, 0.153, 0.259);
const HALO: Vec3 = Vec3::new(0.996, 0.988, 0.996);
const COUNT: u8 = 20;
const LIGHT_BG: u32 = 0xF3EEE6;
const DARK_BG: u32 = 0x2A2433;
const CONCEPT_DIR: &str = "/cursor/stores/bot/bed-concepts";

const NAMES: [&str; 20] = [
    "Plush Donut",
    "Cloud",
    "Cat Cave",
    "Wicker Basket with Checkered Blanket",
    "Teacup with Saucer",
    "Strawberry",
    "Watermelon Slice",
    "Bread Loaf",
    "Lily Pad with Flower",
    "Clam Shell with Pearl",
    "Mini Sofa",
    "Pumpkin",
    "Mushroom",
    "Crescent Moon with Stars",
    "Heart Pillow",
    "Sushi Roll",
    "Cardboard Box with Blanket",
    "Gift Box with Bow",
    "Tiny Teepee Tent",
    "Shag Rug with Paw Print",
];

const SHORT: [&str; 20] = [
    "Plush Donut",
    "Cloud",
    "Cat Cave",
    "Wicker Basket",
    "Teacup",
    "Strawberry",
    "Watermelon Slice",
    "Bread Loaf",
    "Lily Pad",
    "Clam Shell",
    "Mini Sofa",
    "Pumpkin",
    "Mushroom",
    "Crescent Moon",
    "Heart Pillow",
    "Sushi Roll",
    "Cardboard Box",
    "Gift Box",
    "Tiny Teepee Tent",
    "Shag Rug",
];

const CURRENT: [&str; 11] = [
    "Simple Pad",
    "Round Cushion",
    "Wicker Basket",
    "Donut Bed",
    "Cloud Bed",
    "Leaf Nest",
    "Cardboard Box",
    "Cat Tree",
    "Little Hammock",
    "Snow Igloo",
    "Flower Bed",
];

const CONCEPT_SHEETS: [&str; 4] = ["beds-01-05.jpg", "beds-06-10.jpg", "beds-11-15.jpg", "beds-16-20.jpg"];

const CONCEPT_CROPS: [(usize, usize, usize, usize); 20] = [
    (18, 228, 278, 506),
    (278, 230, 534, 506),
    (534, 214, 790, 506),
    (790, 224, 1046, 506),
    (1046, 222, 1278, 510),
    (24, 184, 250, 506),
    (250, 254, 512, 504),
    (512, 208, 768, 504),
    (768, 224, 1040, 506),
    (1040, 182, 1264, 504),
    (18, 228, 262, 506),
    (262, 216, 508, 510),
    (508, 204, 772, 506),
    (772, 216, 1028, 506),
    (1028, 230, 1266, 506),
    (28, 244, 258, 516),
    (278, 204, 526, 516),
    (526, 184, 770, 516),
    (770, 180, 1014, 520),
    (1014, 248, 1270, 520),
];

#[derive(Clone, Copy)]
struct Hit {
    d: f32,
    c: Vec3,
    shine: f32,
}

#[derive(Clone)]
struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
}

fn main() {
    let out =
        std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/opt/cursor/artifacts"));
    let only = std::env::args().nth(2).and_then(|s| s.parse::<u8>().ok());
    std::fs::create_dir_all(&out).expect("artifacts folder");
    if let Some(kind) = only {
        let bed = render_bed(kind, 360, 2);
        save_png(
            &out.join(format!("{:02}-{}-light.png", kind + 1, slug(NAMES[kind as usize]))),
            &fit_bg(&bed, LIGHT_BG, 300),
        );
        return;
    }
    let beds: Vec<Picture> = (0..COUNT).map(|kind| render_bed(kind, 360, 2)).collect();
    for (kind, bed) in beds.iter().enumerate() {
        save_png(
            &out.join(format!("{:02}-{}-light.png", kind + 1, slug(NAMES[kind]))),
            &fit_bg(bed, LIGHT_BG, 300),
        );
        save_png(
            &out.join(format!("{:02}-{}-dark.png", kind + 1, slug(NAMES[kind]))),
            &fit_bg(bed, DARK_BG, 300),
        );
    }
    save_png(&out.join("beds-sheet-light.png"), &sheet(&beds, LIGHT_BG));
    save_png(&out.join("beds-sheet-dark.png"), &sheet(&beds, DARK_BG));
    save_png(&out.join("current-beds-light.png"), &current_sheet(LIGHT_BG));
    save_png(&out.join("current-beds-dark.png"), &current_sheet(DARK_BG));
    let cat = napping_coon(122.0);
    save_png(&out.join("nap-coon.png"), &fit_bg(&cat, LIGHT_BG, 300));
    for kind in [0u8, 1, 2, 10] {
        save_png(
            &out.join(format!("mockup-{}-light.png", slug(NAMES[kind as usize]))),
            &mockup(&beds[kind as usize], &cat, LIGHT_BG, kind),
        );
        save_png(
            &out.join(format!("mockup-{}-dark.png", slug(NAMES[kind as usize]))),
            &mockup(&beds[kind as usize], &cat, DARK_BG, kind),
        );
    }
    save_png(&out.join("mockups-sheet-light.png"), &mockup_sheet(&beds, &cat, LIGHT_BG));
    save_png(&out.join("mockups-sheet-dark.png"), &mockup_sheet(&beds, &cat, DARK_BG));
    match load_concepts() {
        Some(concepts) => {
            for group in 0..4 {
                let start = group * 5;
                save_png(
                    &out.join(format!("beds-vs-concepts-{:02}-{:02}.png", start + 1, start + 5)),
                    &compare_group(&concepts, &beds, start),
                );
            }
            save_png(&out.join("beds-vs-concepts.png"), &compare_all(&concepts, &beds));
        }
        None => eprintln!("concept images were not readable at {CONCEPT_DIR}"),
    }
}

fn slug(name: &str) -> String {
    name.to_ascii_lowercase().replace(' ', "-")
}

fn framing(kind: u8) -> (f32, f32) {
    match kind {
        2 => (0.50, 0.68),
        5 => (0.48, 0.58),
        6 => (0.52, 0.56),
        7 => (0.50, 0.58),
        11 => (0.48, 0.58),
        12 => (0.48, 0.62),
        14 => (0.48, 0.58),
        16 | 17 => (0.46, 0.64),
        18 => (0.46, 0.70),
        _ => (0.56, 0.64),
    }
}

fn render_bed(kind: u8, side: usize, aa: usize) -> Picture {
    let hi = side * aa;
    let (zoom, lift) = framing(kind);
    let scale = side as f32 * zoom;
    let anchor = vec2(hi as f32 * 0.5, hi as f32 * lift);
    let mut colour = vec![Vec3::ZERO; hi * hi];
    let mut cover = vec![0.0f32; hi * hi];
    let (sin, cos) = PITCH.sin_cos();
    let dir = vec3(0.0, cos, -sin);
    for y in 0..hi {
        for x in 0..hi {
            let px = (x as f32 + 0.5 - anchor.x) / (scale * aa as f32);
            let pv = -((y as f32 + 0.5 - anchor.y) / (scale * aa as f32));
            let far = 3.6;
            let ro = vec3(px, pv * sin - far * cos, pv * cos + far * sin);
            if let Some((_, p)) = march(kind, ro, dir) {
                let n = normal(kind, p);
                let hit = scene(kind, p);
                let ao = occlusion(kind, p, n);
                let mut lit = glow(hit.c, n, ao);
                let spec = n.dot((LIGHT + VIEW).normalize()).max(0.0).powf(26.0) * hit.shine;
                lit = (lit + Vec3::splat(spec)).min(Vec3::ONE);
                let shadow = soft_shadow(kind, p + n * 0.012, LIGHT);
                lit *= 0.64 + 0.36 * shadow;
                colour[y * hi + x] = lit;
                cover[y * hi + x] = 1.0;
            }
        }
    }
    let mut rgba = vec![0u32; hi * hi];
    let ink = (1.85 * aa as f32).round() as i32;
    let halo = ink + aa as i32 + 1;
    for y in 0..hi {
        for x in 0..hi {
            let i = y * hi + x;
            if cover[i] > 0.5 {
                rgba[i] = pack(colour[i], 1.0);
                continue;
            }
            let mut near = (halo + 2) as f32;
            for oy in -halo - 1..=halo + 1 {
                for ox in -halo - 1..=halo + 1 {
                    let nx = x as i32 + ox;
                    let ny = y as i32 + oy;
                    if nx < 0 || ny < 0 || nx >= hi as i32 || ny >= hi as i32 {
                        continue;
                    }
                    if cover[ny as usize * hi + nx as usize] > 0.5 {
                        near = near.min(((ox * ox + oy * oy) as f32).sqrt());
                    }
                }
            }
            if near <= ink as f32 {
                rgba[i] = pack(INK, 1.0);
            } else if near <= halo as f32 {
                rgba[i] = pack(HALO, 0.94);
            }
        }
    }
    downsample(&rgba, hi, side, aa, kind, scale)
}

fn downsample(src: &[u32], hi: usize, side: usize, aa: usize, kind: u8, scale: f32) -> Picture {
    let mut pixels = vec![0u32; side * side];
    for y in 0..side {
        for x in 0..side {
            let mut acc = [0.0f32; 4];
            for oy in 0..aa {
                for ox in 0..aa {
                    let p = src[(y * aa + oy) * hi + x * aa + ox];
                    let [r, g, b, a] = p.to_le_bytes();
                    let af = a as f32 / 255.0;
                    acc[0] += r as f32 * af;
                    acc[1] += g as f32 * af;
                    acc[2] += b as f32 * af;
                    acc[3] += af;
                }
            }
            let n = (aa * aa) as f32;
            let a = acc[3] / n;
            if a > 0.001 {
                pixels[y * side + x] = pack(vec3(acc[0], acc[1], acc[2]) / (acc[3] * 255.0), a);
            }
        }
    }
    let mut picture = Picture { width: side, height: side, pixels };
    stamp_shadow(&mut picture, kind, scale);
    picture
}

fn stamp_shadow(picture: &mut Picture, kind: u8, scale: f32) {
    let (rx, ry) = shadow_size(kind);
    let at = vec2(picture.width as f32 * 0.5, picture.height as f32 * 0.72);
    let rx = rx * scale;
    let ry = ry * scale;
    for y in 0..picture.height {
        for x in 0..picture.width {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
            let d = ((p - at) / vec2(rx, ry)).length();
            if d >= 1.0 {
                continue;
            }
            let i = y * picture.width + x;
            if picture.pixels[i] >> 24 > 40 {
                continue;
            }
            let a = (1.0 - d).powf(1.6) * 0.26;
            picture.pixels[i] = over(picture.pixels[i], vec3(0.29, 0.23, 0.41), a);
        }
    }
}

fn shadow_size(kind: u8) -> (f32, f32) {
    match kind {
        6 => (0.78, 0.18),
        8 => (0.92, 0.20),
        5 | 13 | 18 => (0.70, 0.16),
        2 | 17 => (0.74, 0.18),
        _ => (0.80, 0.18),
    }
}

fn march(kind: u8, ro: Vec3, rd: Vec3) -> Option<(f32, Vec3)> {
    let mut t = 0.0;
    for _ in 0..160 {
        let p = ro + rd * t;
        let d = scene(kind, p).d;
        if d < 0.0010 {
            return Some((t, p));
        }
        t += d.max(0.0008);
        if t > 8.0 {
            break;
        }
    }
    None
}

fn round_rect(p: Vec2, b: Vec2, r: f32) -> f32 {
    let q = p.abs() - b + Vec2::splat(r);
    q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - r
}

fn normal(kind: u8, p: Vec3) -> Vec3 {
    let e = 0.0014;
    vec3(
        scene(kind, p + vec3(e, 0.0, 0.0)).d - scene(kind, p - vec3(e, 0.0, 0.0)).d,
        scene(kind, p + vec3(0.0, e, 0.0)).d - scene(kind, p - vec3(0.0, e, 0.0)).d,
        scene(kind, p + vec3(0.0, 0.0, e)).d - scene(kind, p - vec3(0.0, 0.0, e)).d,
    )
    .normalize_or(Vec3::Z)
}

fn occlusion(kind: u8, p: Vec3, n: Vec3) -> f32 {
    let mut occ = 0.0;
    let mut w = 1.0;
    for i in 1..5 {
        let h = 0.02 * i as f32;
        occ += (h - scene(kind, p + n * h).d).max(0.0) * w;
        w *= 0.65;
    }
    (1.0 - occ * 1.7).clamp(0.30, 1.0)
}

fn soft_shadow(kind: u8, p: Vec3, l: Vec3) -> f32 {
    let mut t = 0.02;
    let mut res = 1.0f32;
    for _ in 0..18 {
        let d = scene(kind, p + l * t).d;
        if d < 0.001 {
            return 0.20;
        }
        res = res.min(8.0 * d / t);
        t += d.clamp(0.02, 0.12);
        if t > 1.6 {
            break;
        }
    }
    res.clamp(0.20, 1.0)
}

fn glow(c: Vec3, n: Vec3, ao: f32) -> Vec3 {
    let sun = n.dot(LIGHT);
    let cool = c * vec3(0.77, 0.70, 0.88) + vec3(0.020, 0.005, 0.045);
    let t = ramp(-0.60, 0.45, sun) * (0.40 + 0.60 * ao);
    cool.lerp(c, t)
}

fn ramp(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn scene(kind: u8, p: Vec3) -> Hit {
    match kind {
        0 => donut(p),
        1 => cloud(p),
        2 => cave(p),
        3 => basket(p),
        4 => teacup(p),
        5 => strawberry(p),
        6 => melon(p),
        7 => bread(p),
        8 => lily(p),
        9 => clam(p),
        10 => sofa(p),
        11 => pumpkin(p),
        12 => mushroom(p),
        13 => moon(p),
        14 => heart(p),
        15 => sushi(p),
        16 => cardboard(p),
        17 => gift_box(p),
        18 => teepee(p),
        _ => shag_paw(p),
    }
}

fn closer(a: Hit, b: Hit) -> Hit {
    if b.d < a.d { b } else { a }
}

fn solid(d: f32, c: Vec3, shine: f32) -> Hit {
    Hit { d, c, shine }
}

fn donut(p: Vec3) -> Hit {
    let c = vec3(0.0, 0.0, 0.22);
    let q = p - c;
    let ang = q.y.atan2(q.x);
    let radial = q.xy().length() - 0.48;
    let tube = q.z.atan2(radial);
    let pile = 0.007 * (tube * 18.0 + ang * 2.2).sin().abs();
    let rim = torus(p, c, 0.48, 0.168) - pile;
    let nest = ellip(p, vec3(0.0, 0.0, 0.07), vec3(0.20, 0.18, 0.030));
    let d = rim.min(nest);
    let colour = if nest < rim - 0.006 && p.xy().length() < 0.24 {
        shag_nest(rgb(0xF7D0D8), p, rgb(0xD8889C))
    } else {
        shag_tube(p, rgb(0xF8D0D8), rgb(0xC45A78))
    };
    solid(d, colour, 0.03)
}

fn cloud(p: Vec3) -> Hit {
    let puffs = [
        (vec3(0.00, 0.02, 0.20), 0.24),
        (vec3(-0.38, 0.04, 0.26), 0.22),
        (vec3(0.38, 0.02, 0.26), 0.22),
        (vec3(-0.20, -0.34, 0.24), 0.21),
        (vec3(0.22, -0.32, 0.24), 0.21),
        (vec3(-0.18, 0.34, 0.28), 0.20),
        (vec3(0.20, 0.32, 0.28), 0.20),
        (vec3(0.00, 0.04, 0.42), 0.20),
        (vec3(-0.26, 0.00, 0.40), 0.17),
        (vec3(0.26, -0.02, 0.40), 0.17),
    ];
    let mut d = 1e3f32;
    for (at, r) in puffs {
        d = smin(d, (p - at).length() - r, 0.018);
    }
    let nest = ellip(p, vec3(0.0, -0.02, 0.52), vec3(0.16, 0.14, 0.10));
    d = d.max(-nest);
    let pad = ellip(p, vec3(0.0, -0.02, 0.40), vec3(0.15, 0.13, 0.028));
    d = d.min(pad);
    let colour = if pad < 0.012 && p.z > 0.37 { rgb(0xFFFDF8) } else { rgb(0xF6F0E6) };
    solid(d, colour, 0.05)
}

fn cave(p: Vec3) -> Hit {
    let outer = ellip(p, vec3(0.0, 0.10, 0.42), vec3(0.54, 0.50, 0.50));
    let inner = ellip(p, vec3(0.0, 0.08, 0.40), vec3(0.42, 0.38, 0.40));
    let mouth = ellip(p, vec3(0.0, -0.42, 0.30), vec3(0.28, 0.30, 0.26));
    let hood = outer.max(-inner).max(-mouth).max(-p.z + 0.05);
    let lip = torus_xz(p, vec3(0.0, -0.30, 0.30), 0.27, 0.038).max(p.y + 0.18);
    let knob = ellip(p, vec3(0.0, 0.10, 0.96), vec3(0.075, 0.075, 0.062));
    let base = ellip(p, vec3(0.0, 0.04, 0.05), vec3(0.52, 0.48, 0.05));
    let cushion = ellip(p, vec3(0.0, -0.12, 0.12), vec3(0.28, 0.22, 0.055));
    let mut hit = solid(hood, diamond_quilt(p, rgb(0xCDB6EE), rgb(0xB394DC)), 0.06);
    hit = closer(hit, solid(lip, rgb(0xDCC8F4), 0.07));
    hit = closer(hit, solid(knob, rgb(0xC4A8E8), 0.08));
    hit = closer(hit, solid(base, rgb(0xB79AD8), 0.06));
    closer(hit, solid(cushion, rgb(0xF4EEF8), 0.08))
}

fn basket(p: Vec3) -> Hit {
    let wall = cylinder(p, vec3(0.0, 0.04, 0.20), 0.56, 0.18)
        .max(-cylinder(p, vec3(0.0, 0.04, 0.28), 0.46, 0.20))
        .max(-p.z + 0.03);
    let rim = torus(p, vec3(0.0, 0.04, 0.38), 0.51, 0.058);
    let floor = ellip(p, vec3(0.0, 0.04, 0.06), vec3(0.48, 0.48, 0.05));
    let cloth = ellip(p, vec3(-0.02, 0.04, 0.32), vec3(0.40, 0.34, 0.045));
    let fold = ellip(p, vec3(0.22, -0.36, 0.44), vec3(0.22, 0.14, 0.04));
    let hang = round_box(
        rot_z(p - vec3(0.30, -0.50, 0.22), -0.35),
        vec3(0.0, 0.0, 0.0),
        vec3(0.16, 0.035, 0.20),
        0.03,
    );
    let corner = ellip(p, vec3(0.38, -0.42, 0.16), vec3(0.10, 0.08, 0.12));
    let weave = wall.min(rim).min(floor);
    let blanket = cloth.min(fold).min(hang).min(corner);
    let d = weave.min(blanket);
    let colour = if blanket < weave { gingham(p) } else { wicker(p) };
    solid(d, colour, 0.05)
}

fn teacup(p: Vec3) -> Hit {
    let cup = cylinder(p, vec3(-0.06, 0.02, 0.28), 0.34, 0.22).max(-p.z + 0.08);
    let hollow = cylinder(p, vec3(-0.06, 0.02, 0.40), 0.26, 0.20);
    let shell = cup.max(-hollow);
    let handle = torus_xz(p, vec3(0.36, 0.02, 0.30), 0.15, 0.036);
    let saucer = ellip(p, vec3(-0.04, 0.0, 0.04), vec3(0.60, 0.48, 0.038));
    let saucer_rim = torus(p, vec3(-0.04, 0.0, 0.055), 0.54, 0.026);
    let cushion = ellip(p, vec3(-0.06, 0.00, 0.40), vec3(0.20, 0.18, 0.07));
    let tuft = ellip(p, vec3(-0.06, 0.00, 0.47), vec3(0.040, 0.040, 0.024));
    let mut hit = solid(shell, cup_band(p), 0.22);
    hit = closer(hit, solid(handle, rgb(0xF0C4D0), 0.20));
    hit = closer(hit, solid(saucer, rgb(0xC9B4E4), 0.18));
    hit = closer(hit, solid(saucer_rim, rgb(0xF0C4D0), 0.18));
    hit = closer(hit, solid(cushion, rgb(0xF4B8C6), 0.10));
    closer(hit, solid(tuft, rgb(0xE89AAE), 0.10))
}

fn cup_band(p: Vec3) -> Vec3 {
    if p.z > 0.24 && p.z < 0.38 { rgb(0xB9D4EA) } else { rgb(0xF0C4D0) }
}

fn strawberry(p: Vec3) -> Hit {
    let q = p - vec3(0.0, 0.02, 0.0);
    let berry = berry_body(q);
    let nest = ellip(p, vec3(0.0, -0.02, 0.50), vec3(0.18, 0.16, 0.045));
    let body = berry.max(-nest).max(p.z - 0.52);
    let pad = ellip(p, vec3(0.0, -0.02, 0.46), vec3(0.17, 0.15, 0.028));
    let mut leaves = 1e3f32;
    for i in 0..7 {
        let a = i as f32 / 7.0 * TAU + 0.1;
        let at = vec3(a.cos() * 0.16, 0.02 + a.sin() * 0.14, 0.54);
        let leaf = ellip(rot_z(p - at, a), vec3(0.05, 0.0, 0.0), vec3(0.20, 0.048, 0.016));
        leaves = leaves.min(leaf);
    }
    let stem = capsule(p, vec3(0.0, 0.02, 0.52), vec3(0.0, 0.05, 0.66), 0.022);
    let d = body.min(pad).min(leaves).min(stem);
    let colour = if leaves.min(stem) < berry + 0.02 {
        rgb(0x4FA046)
    } else if pad < berry + 0.02 && p.z > 0.42 {
        rgb(0xFFE8DC)
    } else if berry_seed(p) && p.z > 0.08 && p.z < 0.48 {
        rgb(0xF6E27A)
    } else {
        rgb(0xE24E58)
    };
    solid(d, colour, 0.12)
}

fn berry_body(q: Vec3) -> f32 {
    let t = (q.z / 0.54).clamp(0.0, 1.0);
    let radius = 0.10 + 0.36 * t.powf(0.42) * (1.0 - 0.08 * t);
    let radial = q.xy().length() - radius;
    radial.max(-q.z).max(q.z - 0.54) * 0.78
}

fn melon(p: Vec3) -> Hit {
    let q = p - vec3(0.0, 0.06, 0.11);
    let radial = q.xy().length();
    let disk = radial - 0.64;
    let thick = q.z.abs() - 0.10;
    let cut = q.y - 0.02;
    let slice = disk.max(thick).max(cut);
    let well = ellip(p, vec3(0.0, -0.08, 0.20), vec3(0.22, 0.16, 0.028));
    let d = slice.min(well);
    let stripe = (q.x.atan2(-q.y) * 9.0).sin().abs() > 0.42;
    let top = p.z > 0.16;
    let c = if well < slice + 0.012 && p.z > 0.16 {
        rgb(0xFFE8E4)
    } else if top && melon_seed(p) && radial < 0.42 {
        rgb(0x2A2030)
    } else if radial > 0.54 {
        if stripe { rgb(0x2F7A3C) } else { rgb(0x6FBF62) }
    } else if radial > 0.46 {
        rgb(0xF4F0D8)
    } else {
        rgb(0xF07884)
    };
    solid(d, c, 0.10)
}

fn bread(p: Vec3) -> Hit {
    let outline = bread_slice(vec2(p.x, p.y - 0.02));
    let loaf = pillow(outline, p.z - 0.08, 0.055, 0.028);
    let nest = ellip(p, vec3(0.0, -0.06, 0.13), vec3(0.20, 0.16, 0.028));
    let d = loaf.min(nest);
    let crust = outline > -0.07;
    let colour = if nest < loaf + 0.01 && p.z > 0.10 {
        rgb(0xFFF8EC)
    } else if crust {
        rgb(0xC9843A)
    } else {
        rgb(0xF6E0B4)
    };
    solid(d, colour, 0.06)
}

fn bread_slice(p: Vec2) -> f32 {
    let body = round_rect(p - vec2(0.0, -0.12), vec2(0.38, 0.26), 0.06);
    let crown = (p - vec2(0.0, 0.16)).length() - 0.42;
    let top = crown.max(-(p.y - 0.00));
    body.min(top)
}

fn lily(p: Vec3) -> Hit {
    let pad = cylinder(p, vec3(0.0, 0.02, 0.055), 0.64, 0.04);
    let notch = ellip(p, vec3(0.46, -0.42, 0.055), vec3(0.18, 0.22, 0.10));
    let well = ellip(p, vec3(-0.06, -0.06, 0.10), vec3(0.30, 0.24, 0.03));
    let mut flower = 1e3f32;
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + 0.15;
        let at = vec3(0.10 + a.cos() * 0.16, 0.18 + a.sin() * 0.14, 0.22);
        let petal = ellip(rot_z(p - at, a), vec3(0.0, 0.0, 0.0), vec3(0.15, 0.05, 0.028));
        flower = flower.min(petal);
    }
    let bud = ellip(p, vec3(0.10, 0.18, 0.26), vec3(0.055, 0.055, 0.04));
    let pad = pad.max(-notch);
    let d = pad.min(well).min(flower).min(bud);
    let radial = p.xy().length().max(0.04);
    let vein = ((p.y.atan2(p.x) * 7.0).sin().abs() < 0.08) && radial < 0.58 && p.z < 0.12;
    let c = if flower.min(bud) < pad + 0.01 {
        if bud < flower { rgb(0xF6D56A) } else { rgb(0xF4A8C0) }
    } else if well < 0.02 && p.z > 0.08 {
        rgb(0xD4EEC4)
    } else if vein {
        rgb(0x5A9A58)
    } else {
        rgb(0x7FCB74)
    };
    solid(d, c, 0.09)
}

fn clam(p: Vec3) -> Hit {
    let bottom = scallop_fan(p, vec3(0.0, -0.16, 0.08), 0.60, 0.08, false);
    let dish = bottom.max(-ellip(p, vec3(0.0, -0.16, 0.14), vec3(0.46, 0.36, 0.08)));
    let top_q = rot_x(p - vec3(0.0, 0.26, 0.18), -0.72);
    let top = scallop_fan(top_q, vec3(0.0, 0.0, 0.0), 0.52, 0.05, true);
    let hinge = ellip(p, vec3(0.0, 0.20, 0.14), vec3(0.12, 0.08, 0.06));
    let cushion = ellip(p, vec3(0.0, -0.16, 0.12), vec3(0.34, 0.24, 0.05));
    let pearl = ellip(p, vec3(0.0, -0.10, 0.22), vec3(0.13, 0.13, 0.13));
    let mut hit = solid(dish, ribbed(p, rgb(0xF6D0DC), rgb(0xE8A8C0)), 0.18);
    hit = closer(hit, solid(top, ribbed(p, rgb(0xF8D8E2), rgb(0xE09AB4)), 0.20));
    hit = closer(hit, solid(hinge, rgb(0xE8B4C8), 0.16));
    hit = closer(hit, solid(cushion, rgb(0xFFE8F0), 0.10));
    closer(hit, solid(pearl, rgb(0xFFF8F4), 0.42))
}

fn scallop_fan(p: Vec3, c: Vec3, radius: f32, thick: f32, upright: bool) -> f32 {
    let q = p - c;
    let ang = if upright { q.x.atan2(q.z) } else { q.x.atan2(-q.y) };
    let lobes = 1.0 + 0.055 * (ang * 11.0).cos();
    let radial = if upright {
        vec2(q.x, q.z).length() / (radius * lobes) - 1.0
    } else {
        vec2(q.x, q.y).length() / (radius * lobes) - 1.0
    };
    let slab = if upright { q.y.abs() - thick } else { q.z.abs() - thick };
    radial.max(slab) * radius * 0.55
}

fn sofa(p: Vec3) -> Hit {
    let seat = round_box(p, vec3(0.0, -0.08, 0.12), vec3(0.38, 0.30, 0.10), 0.12);
    let back = round_box(p, vec3(0.0, 0.30, 0.42), vec3(0.46, 0.12, 0.30), 0.14);
    let arm_l = capsule(p, vec3(-0.48, -0.28, 0.30), vec3(-0.48, 0.22, 0.30), 0.13);
    let arm_r = capsule(p, vec3(0.48, -0.28, 0.30), vec3(0.48, 0.22, 0.30), 0.13);
    let cushion = round_box(p, vec3(0.0, -0.08, 0.23), vec3(0.30, 0.22, 0.05), 0.08);
    let tuft_a = ellip(p, vec3(-0.16, 0.16, 0.48), vec3(0.032, 0.024, 0.032));
    let tuft_b = ellip(p, vec3(0.16, 0.16, 0.48), vec3(0.032, 0.024, 0.032));
    let tuft_c = ellip(p, vec3(0.00, 0.16, 0.34), vec3(0.032, 0.024, 0.032));
    let tuft_d = ellip(p, vec3(-0.16, 0.16, 0.34), vec3(0.028, 0.022, 0.028));
    let tuft_e = ellip(p, vec3(0.16, 0.16, 0.34), vec3(0.028, 0.022, 0.028));
    let buttons = tuft_a.min(tuft_b).min(tuft_c).min(tuft_d).min(tuft_e);
    let mut hit = solid(seat, rgb(0xB7D4EA), 0.08);
    hit = closer(hit, solid(back, rgb(0xC5DDF0), 0.08));
    hit = closer(hit, solid(arm_l.min(arm_r), rgb(0xA9C8E2), 0.09));
    hit = closer(hit, solid(cushion, rgb(0xD4E6F4), 0.08));
    closer(hit, solid(buttons, rgb(0x8FB4D0), 0.08))
}

fn pumpkin(p: Vec3) -> Hit {
    let centre = vec3(0.0, 0.06, 0.34);
    let mut shell = ellip(p, centre, vec3(0.40, 0.38, 0.34));
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let at = centre + vec3(a.cos() * 0.18, a.sin() * 0.16, 0.0);
        shell = smin(shell, ellip(p, at, vec3(0.30, 0.28, 0.34)), 0.035);
    }
    let scoop = round_box(p, vec3(0.0, -0.40, 0.26), vec3(0.28, 0.20, 0.16), 0.08);
    let body = shell.max(-scoop).max(-p.z + 0.04);
    let seat = ellip(p, vec3(0.0, -0.28, 0.13), vec3(0.24, 0.16, 0.045));
    let stem = capsule(p, vec3(0.0, 0.08, 0.66), vec3(0.02, 0.10, 0.82), 0.048);
    let leaf = ellip(rot_z(p - vec3(0.16, 0.14, 0.72), 0.45), vec3(0.0, 0.0, 0.0), vec3(0.16, 0.08, 0.024));
    let d = body.min(seat).min(stem).min(leaf);
    let ang = p.x.atan2(p.y);
    let groove = (ang * 8.0).cos() < -0.45;
    let c = if seat < body + 0.02 && p.z > 0.16 {
        rgb(0xFFE0B0)
    } else if stem < body {
        rgb(0x8A5A32)
    } else if leaf < body {
        rgb(0x6FBE62)
    } else if groove {
        rgb(0xE89448)
    } else {
        rgb(0xF0A04A)
    };
    solid(d, c, 0.10)
}

fn mushroom(p: Vec3) -> Hit {
    let bowl = ellip(p, vec3(0.0, -0.16, 0.16), vec3(0.46, 0.40, 0.16)).max(-p.z + 0.03);
    let hollow = ellip(p, vec3(0.0, -0.18, 0.26), vec3(0.34, 0.28, 0.12));
    let base = bowl.max(-hollow);
    let cap = ellip(p, vec3(0.0, 0.16, 0.50), vec3(0.56, 0.42, 0.26)).max(-p.z + 0.34);
    let well = ellip(p, vec3(0.0, -0.18, 0.16), vec3(0.24, 0.20, 0.04));
    let d = smin(base, cap, 0.03).min(well);
    let c = if well < base + 0.02 && p.z > 0.12 {
        rgb(0xFFF4EA)
    } else if cap < base + 0.01 {
        if mushroom_spot(p) { rgb(0xFFF8F2) } else { rgb(0xE85A62) }
    } else {
        rgb(0xF3E4D0)
    };
    solid(d, c, 0.12)
}

fn moon(p: Vec3) -> Hit {
    let spun = rot_z(p, -0.35);
    let q = vec2(spun.x + 0.02, spun.y * 0.96);
    let outer = q.length() - 0.64;
    let inner = (q - vec2(0.34, 0.04)).length() - 0.50;
    let crescent = outer.max(-inner);
    let body = pillow(crescent, p.z - 0.16, 0.13, 0.07);
    let star_a = star_at(spun, vec3(-0.38, 0.24, 0.37), 0.12);
    let star_b = star_at(spun, vec3(-0.42, -0.18, 0.37), 0.10);
    let star_c = star_at(spun, vec3(-0.12, -0.46, 0.37), 0.09);
    let d = body.min(star_a).min(star_b).min(star_c);
    let nest = spun.x < -0.08 && spun.xy().length() < 0.42 && p.z > 0.24;
    let c = if star_a.min(star_b).min(star_c) < body + 0.02 {
        rgb(0xE0A820)
    } else if nest {
        rgb(0xFFF4C8)
    } else {
        rgb(0xF6E08A)
    };
    solid(d, c, 0.10)
}

fn heart(p: Vec3) -> Hit {
    let body = heart_pillow(p, vec3(0.0, 0.02, 0.12), 0.78, 0.09);
    let top = heart_pillow(p, vec3(0.0, 0.06, 0.30), 0.52, 0.07);
    let well = ellip(p, vec3(0.0, -0.04, 0.24), vec3(0.18, 0.14, 0.03));
    let d = body.min(top).min(well);
    let c = if top < body + 0.008 {
        rgb(0xF8C4D2)
    } else if well < body + 0.01 && p.z > 0.20 {
        rgb(0xFFE0EA)
    } else {
        rgb(0xF0A0B4)
    };
    solid(d, c, 0.10)
}

fn heart_pillow(p: Vec3, c: Vec3, s: f32, thick: f32) -> f32 {
    let q = vec2(p.x - c.x, p.y - c.y) / s;
    pillow(heart2(q) * s, p.z - c.z, thick, 0.028)
}

fn sushi(p: Vec3) -> Hit {
    let wrap = cylinder(p, vec3(0.0, 0.0, 0.20), 0.50, 0.20);
    let rice = cylinder(p, vec3(0.0, 0.0, 0.38), 0.44, 0.05);
    let well = ellip(p, vec3(0.0, 0.0, 0.43), vec3(0.26, 0.26, 0.03));
    let salmon = ellip(p, vec3(-0.10, 0.06, 0.44), vec3(0.14, 0.11, 0.03));
    let shrimp = ellip(p, vec3(0.11, 0.05, 0.44), vec3(0.13, 0.10, 0.028));
    let avo = ellip(p, vec3(-0.05, -0.11, 0.44), vec3(0.13, 0.10, 0.028));
    let tamago = ellip(p, vec3(0.11, -0.09, 0.44), vec3(0.11, 0.09, 0.026));
    let fill = salmon.min(shrimp).min(avo).min(tamago);
    let d = wrap.min(rice).min(well).min(fill);
    let r = p.xy().length();
    let c = if fill < wrap && fill < rice + 0.01 {
        if salmon < shrimp && salmon < avo && salmon < tamago {
            rgb(0xF08A62)
        } else if shrimp < avo && shrimp < tamago {
            rgb(0xF4C6B0)
        } else if avo < tamago {
            rgb(0x8FCB6A)
        } else {
            rgb(0xF6E27A)
        }
    } else if rice < wrap + 0.01 || (p.z > 0.34 && r < 0.46) {
        rice_grain(p)
    } else {
        rgb(0x2F4A38)
    };
    solid(d, c, 0.08)
}

fn cardboard(p: Vec3) -> Hit {
    let q = rot_z(p, 0.42);
    let floor = round_box(q, vec3(0.0, 0.0, 0.04), vec3(0.46, 0.38, 0.035), 0.018);
    let left = round_box(q, vec3(-0.46, 0.0, 0.26), vec3(0.026, 0.38, 0.22), 0.012);
    let right = round_box(q, vec3(0.46, 0.0, 0.26), vec3(0.026, 0.38, 0.22), 0.012);
    let back = round_box(q, vec3(0.0, 0.38, 0.26), vec3(0.46, 0.026, 0.22), 0.012);
    let front = round_box(q, vec3(0.0, -0.38, 0.16), vec3(0.46, 0.026, 0.12), 0.012);
    let flap_l = round_box(
        rot_y(q - vec3(-0.46, 0.0, 0.48), -0.42),
        vec3(-0.08, 0.0, 0.20),
        vec3(0.016, 0.32, 0.20),
        0.012,
    );
    let flap_r = round_box(
        rot_y(q - vec3(0.46, 0.0, 0.48), 0.42),
        vec3(0.08, 0.0, 0.20),
        vec3(0.016, 0.32, 0.20),
        0.012,
    );
    let flap_b = round_box(
        rot_x(q - vec3(0.0, 0.38, 0.48), -0.38),
        vec3(0.0, 0.08, 0.20),
        vec3(0.34, 0.016, 0.20),
        0.012,
    );
    let flap_f = round_box(
        rot_x(q - vec3(0.0, -0.38, 0.28), 0.95),
        vec3(0.0, -0.14, 0.0),
        vec3(0.32, 0.14, 0.016),
        0.012,
    );
    let pink = ellip(q, vec3(-0.12, 0.02, 0.28), vec3(0.24, 0.18, 0.12));
    let blue = ellip(q, vec3(0.14, 0.04, 0.26), vec3(0.20, 0.16, 0.11));
    let yellow = ellip(q, vec3(0.02, -0.10, 0.24), vec3(0.18, 0.14, 0.10));
    let boxd =
        floor.min(left).min(right).min(back).min(front).min(flap_l).min(flap_r).min(flap_b).min(flap_f);
    let cloth = pink.min(blue).min(yellow);
    let d = boxd.min(cloth);
    let c = if cloth < boxd {
        if pink < blue && pink < yellow {
            rgb(0xF4B8C6)
        } else if blue < yellow {
            rgb(0xB7D4EA)
        } else {
            rgb(0xF6E08A)
        }
    } else {
        rgb(0xD7A56A)
    };
    solid(d, c, 0.04)
}

fn gift_box(p: Vec3) -> Hit {
    let q = rot_z(p, 0.48);
    let floor = round_box(q, vec3(0.0, 0.02, 0.04), vec3(0.40, 0.34, 0.035), 0.018);
    let left = round_box(q, vec3(-0.40, 0.02, 0.20), vec3(0.026, 0.34, 0.16), 0.012);
    let right = round_box(q, vec3(0.40, 0.02, 0.20), vec3(0.026, 0.34, 0.16), 0.012);
    let back = round_box(q, vec3(0.0, 0.34, 0.20), vec3(0.40, 0.026, 0.16), 0.012);
    let front = round_box(q, vec3(0.0, -0.34, 0.12), vec3(0.40, 0.026, 0.08), 0.012);
    let shell = floor.min(left).min(right).min(back).min(front);
    let lid_q = rot_x(q - vec3(0.0, 0.34, 0.36), -0.85);
    let hinge = capsule(q, vec3(-0.34, 0.34, 0.36), vec3(0.34, 0.34, 0.36), 0.02);
    let lid = round_box(lid_q, vec3(0.0, 0.24, 0.02), vec3(0.42, 0.26, 0.024), 0.018);
    let ribbon_x = round_box(q, vec3(0.0, 0.02, 0.20), vec3(0.04, 0.34, 0.165), 0.01);
    let ribbon_y = round_box(q, vec3(0.0, 0.02, 0.20), vec3(0.41, 0.04, 0.165), 0.01);
    let lid_rx = round_box(lid_q, vec3(0.0, 0.24, 0.02), vec3(0.04, 0.27, 0.03), 0.01);
    let lid_ry = round_box(lid_q, vec3(0.0, 0.24, 0.02), vec3(0.43, 0.04, 0.03), 0.01);
    let bow_l = torus(lid_q, vec3(-0.11, 0.24, 0.09), 0.10, 0.026);
    let bow_r = torus(lid_q, vec3(0.11, 0.24, 0.09), 0.10, 0.026);
    let knot = ellip(lid_q, vec3(0.0, 0.24, 0.08), vec3(0.045, 0.038, 0.038));
    let cushion = ellip(q, vec3(-0.04, -0.02, 0.22), vec3(0.20, 0.16, 0.08));
    let ball_a = ellip(q, vec3(0.16, 0.08, 0.24), vec3(0.065, 0.065, 0.065));
    let ball_b = ellip(q, vec3(0.18, -0.10, 0.22), vec3(0.055, 0.055, 0.055));
    let ball_c = ellip(q, vec3(0.06, -0.14, 0.22), vec3(0.05, 0.05, 0.05));
    let paper = shell.min(lid).min(hinge);
    let ribbon = ribbon_x.min(ribbon_y).min(lid_rx).min(lid_ry).min(bow_l).min(bow_r).min(knot);
    let toys = cushion.min(ball_a).min(ball_b).min(ball_c);
    let d = paper.min(ribbon).min(toys);
    let lid_p = lid_q + vec3(0.0, 0.24, 0.02);
    let c = if toys < paper && toys < ribbon {
        if cushion < ball_a.min(ball_b).min(ball_c) {
            rgb(0xF4B8C6)
        } else if ball_a < ball_b && ball_a < ball_c {
            rgb(0xC9B4E4)
        } else if ball_b < ball_c {
            rgb(0xF0C4A0)
        } else {
            rgb(0xB7D4EA)
        }
    } else if ribbon < paper {
        rgb(0xF0A0B8)
    } else if lid < shell {
        plaid(lid_p)
    } else {
        plaid(q)
    };
    solid(d, c, 0.10)
}

fn teepee(p: Vec3) -> Hit {
    let cone = capped_cone(p, 0.96, 0.60);
    let hollow = capped_cone(p - vec3(0.0, 0.0, 0.04), 0.86, 0.50);
    let door = round_box(p, vec3(0.0, -0.40, 0.28), vec3(0.18, 0.22, 0.26), 0.05);
    let cloth = cone.max(-hollow).max(-door).max(-p.z + 0.02);
    let flap = round_box(
        rot_y(p - vec3(-0.20, -0.44, 0.30), 0.40),
        vec3(0.0, 0.0, 0.0),
        vec3(0.035, 0.028, 0.24),
        0.018,
    );
    let pole_a = capsule(p, vec3(-0.26, -0.20, 0.02), vec3(0.0, 0.04, 1.06), 0.024);
    let pole_b = capsule(p, vec3(0.26, -0.20, 0.02), vec3(0.0, 0.04, 1.06), 0.024);
    let pole_c = capsule(p, vec3(0.0, 0.32, 0.02), vec3(0.0, 0.04, 1.08), 0.024);
    let tie = torus(p, vec3(0.0, 0.04, 1.00), 0.07, 0.024);
    let floor = ellip(p, vec3(0.0, -0.04, 0.05), vec3(0.38, 0.32, 0.045));
    let pillow = round_box(p, vec3(0.0, -0.10, 0.12), vec3(0.16, 0.13, 0.045), 0.045);
    let poles = pole_a.min(pole_b).min(pole_c).min(tie);
    let d = cloth.min(flap).min(poles).min(floor).min(pillow);
    let c = if pillow < floor + 0.01 && pillow < cloth {
        rgb(0xF4B8C6)
    } else if floor < cloth && floor < poles {
        rgb(0xF6D0C8)
    } else if poles < cloth {
        rgb(0xC4A070)
    } else {
        teepee_stripe(p)
    };
    solid(d, c, 0.06)
}

fn teepee_stripe(p: Vec3) -> Vec3 {
    let band = (p.z * 8.0).floor() as i32;
    if band.rem_euclid(2) == 0 { rgb(0xF4B8C6) } else { rgb(0xFFF4EA) }
}

fn shag_paw(p: Vec3) -> Hit {
    let ang = p.y.atan2(p.x);
    let rad = p.xy().length();
    let rim = ((rad - 0.48) / 0.18).clamp(0.0, 1.0);
    let pile = 0.014 * (ang * 28.0).sin().abs() * rim;
    let rug = ellip(p, vec3(0.0, 0.0, 0.10), vec3(0.66, 0.62, 0.11)) - pile;
    let paw = paw_print(vec2(p.x, -p.y + 0.02));
    let d = if paw < 0.0 && p.z > 0.05 { rug + 0.014 } else { rug };
    let c = if paw < 0.0 && p.z > 0.05 { rgb(0xC45A78) } else { shag_fuzz(rgb(0xF8C8D2), p, rgb(0xD07088)) };
    solid(d, c, 0.03)
}

fn shag_tube(p: Vec3, base: Vec3, dark: Vec3) -> Vec3 {
    let q = p - vec3(0.0, 0.0, 0.22);
    let ang = q.y.atan2(q.x);
    let radial = q.xy().length() - 0.48;
    let tube = q.z.atan2(radial);
    let strand = (tube * 9.0 + ang * 1.6).sin().abs();
    let wrap = (ang * 7.0 - tube * 1.3).cos().abs();
    yarn_groove(base, dark, strand.min(wrap))
}

fn shag_nest(base: Vec3, p: Vec3, dark: Vec3) -> Vec3 {
    let ang = p.y.atan2(p.x);
    let rad = p.xy().length();
    let strand = (ang * 8.0 + rad * 10.0).sin().abs();
    let wrap = (rad * 14.0).cos().abs();
    yarn_groove(base, dark, strand.min(wrap))
}

fn shag_fuzz(base: Vec3, p: Vec3, dark: Vec3) -> Vec3 {
    let ang = p.y.atan2(p.x);
    let rad = p.xy().length();
    let strand = (ang * 11.0 + rad * 3.4).sin().abs();
    let wrap = (rad * 8.0 - ang * 1.1).cos().abs();
    yarn_groove(base, dark, strand.min(wrap))
}

fn yarn_groove(base: Vec3, dark: Vec3, groove: f32) -> Vec3 {
    if groove < 0.16 {
        dark
    } else if groove < 0.34 {
        mix(base, dark, 0.35)
    } else {
        base
    }
}

fn wicker(p: Vec3) -> Vec3 {
    let ang = p.x.atan2(p.y);
    let u = ang * 16.0;
    let v = p.z * 20.0 + p.xy().length() * 1.4;
    let iu = u.floor() as i32;
    let iv = v.floor() as i32;
    let fu = u - u.floor();
    let fv = v - v.floor();
    let over = (iu + iv).rem_euclid(2) == 0;
    let along = if over { fv } else { fu };
    let gap = if over { fu < 0.08 || fu > 0.92 } else { fv < 0.08 || fv > 0.92 };
    let ridge = (along - 0.5).abs();
    if gap {
        rgb(0x8A5428)
    } else if ridge > 0.34 {
        rgb(0xC48A4A)
    } else if over {
        rgb(0xE8C48A)
    } else {
        rgb(0xD7A86A)
    }
}

fn gingham(p: Vec3) -> Vec3 {
    let x = (p.x * 8.0).rem_euclid(2.0);
    let y = (if p.y < -0.42 { p.z } else { p.y } * 8.0).rem_euclid(2.0);
    let pink = x < 1.0;
    let blue = y < 1.0;
    match (pink, blue) {
        (false, false) => rgb(0xFFF6F0),
        (true, false) => rgb(0xF4B8C6),
        (false, true) => rgb(0xB7D4EA),
        (true, true) => rgb(0xD4C0E0),
    }
}

fn plaid(p: Vec3) -> Vec3 {
    let x = (p.x * 6.0).rem_euclid(1.0);
    let y = ((p.y + p.z * 0.35) * 6.0).rem_euclid(1.0);
    let band_x = (0.28..0.72).contains(&x);
    let band_y = (0.28..0.72).contains(&y);
    let thin_x = (0.46..0.54).contains(&x);
    let thin_y = (0.46..0.54).contains(&y);
    if thin_x || thin_y {
        rgb(0xF0A0B8)
    } else if band_x && band_y {
        rgb(0xC9B4E4)
    } else if band_x {
        rgb(0xB7D4EA)
    } else if band_y {
        rgb(0xF4C6B0)
    } else {
        rgb(0xF6E2C4)
    }
}

fn diamond_quilt(p: Vec3, base: Vec3, line: Vec3) -> Vec3 {
    let u = ((p.x + p.z) * 8.5).rem_euclid(1.0);
    let v = ((p.x - p.z + p.y * 0.35) * 8.5).rem_euclid(1.0);
    if u < 0.07 || v < 0.07 { line } else { base }
}

fn ribbed(p: Vec3, base: Vec3, groove: Vec3) -> Vec3 {
    let ang = p.x.atan2(-p.y + 0.1);
    if (ang * 9.0).sin().abs() < 0.18 { groove } else { base }
}

fn rice_grain(p: Vec3) -> Vec3 {
    let gx = (p.x * 16.0).round();
    let gy = (p.y * 16.0).round();
    let cell = vec2(gx, gy) / 16.0;
    let local = vec2(p.x, p.y) - cell;
    let spin = hash(gx, gy) * TAU;
    let (s, c) = spin.sin_cos();
    let q = vec2(local.x * c - local.y * s, local.x * s + local.y * c);
    if (q / vec2(0.028, 0.014)).length() < 1.0 { rgb(0xFFFDF8) } else { rgb(0xE4D6C2) }
}

fn berry_seed(p: Vec3) -> bool {
    let q = p - vec3(0.0, 0.02, 0.0);
    let ang = q.y.atan2(q.x);
    let u = ang * 5.2;
    let v = q.z * 16.0 + ang * 0.7;
    let fu = u - u.round();
    let fv = v - v.round();
    fu * fu * 1.6 + fv * fv < 0.045
}

fn hash(x: f32, y: f32) -> f32 {
    let n = (x * 127.1 + y * 311.7).sin() * 43758.545;
    n - n.floor()
}

fn pillow(d2: f32, z: f32, half: f32, round: f32) -> f32 {
    let w = vec2(d2, z.abs() - half);
    w.x.max(w.y).min(0.0) + w.max(Vec2::ZERO).length() - round
}

fn paw_print(p: Vec2) -> f32 {
    let pad = ((p - vec2(0.0, 0.08)) / vec2(0.18, 0.14)).length() - 1.0;
    let t0 = ((p - vec2(-0.22, -0.08)) / vec2(0.062, 0.070)).length() - 1.0;
    let t1 = ((p - vec2(-0.08, -0.22)) / vec2(0.056, 0.066)).length() - 1.0;
    let t2 = ((p - vec2(0.08, -0.22)) / vec2(0.056, 0.066)).length() - 1.0;
    let t3 = ((p - vec2(0.22, -0.08)) / vec2(0.062, 0.070)).length() - 1.0;
    pad.min(t0).min(t1).min(t2).min(t3)
}

fn heart2(p: Vec2) -> f32 {
    let left = (p - vec2(-0.28, 0.16)).length() - 0.36;
    let right = (p - vec2(0.28, 0.16)).length() - 0.36;
    let lobes = left.min(right);
    let u = ((p.y + 0.70) / 0.82).clamp(0.0, 1.0);
    let half = 0.02 + 0.56 * u;
    let point = (p.x.abs() - half).max(-(p.y + 0.70)).max(p.y - 0.12);
    lobes.min(point)
}

fn melon_seed(p: Vec3) -> bool {
    let spots = [
        (-0.26, -0.10),
        (0.26, -0.08),
        (-0.16, -0.28),
        (0.18, -0.26),
        (-0.30, 0.02),
        (0.30, 0.04),
        (0.00, -0.32),
    ];
    spots.iter().any(|(x, y)| (p.x - x).hypot(p.y - y) < 0.028)
}

fn mushroom_spot(p: Vec3) -> bool {
    if p.z < 0.36 {
        return false;
    }
    let spots = [
        (-0.28, 0.18),
        (0.22, 0.22),
        (0.08, -0.08),
        (-0.12, 0.32),
        (0.34, 0.04),
        (-0.32, 0.02),
        (0.18, 0.36),
        (-0.04, 0.08),
    ];
    spots.iter().any(|(x, y)| (p.x - x).hypot(p.y - y) < 0.08)
}

fn star_at(p: Vec3, c: Vec3, s: f32) -> f32 {
    let q = (p - c) / s;
    let d2 = star2(q.xy());
    pillow(d2 * s, q.z * s, 0.025, 0.012)
}

fn star2(p: Vec2) -> f32 {
    let mut d = p.length() - 0.22;
    for i in 0..5 {
        let a = -PI * 0.5 + i as f32 * TAU / 5.0;
        let (s, c) = a.sin_cos();
        let q = vec2(p.x * c + p.y * s, -p.x * s + p.y * c);
        let arm = capsule(vec3(q.x, q.y, 0.0), vec3(0.0, 0.0, 0.0), vec3(0.0, 0.92, 0.0), 0.16);
        d = smin(d, arm, 0.05);
    }
    d
}

fn ellip(p: Vec3, c: Vec3, r: Vec3) -> f32 {
    let q = (p - c) / r;
    let k0 = q.length();
    let k1 = (q / r).length();
    if k1 < 1e-6 { -r.min_element() } else { k0 * (k0 - 1.0) / k1 }
}

fn torus(p: Vec3, c: Vec3, major: f32, minor: f32) -> f32 {
    let q = p - c;
    let radial = q.xy().length() - major;
    vec2(radial, q.z).length() - minor
}

fn torus_xz(p: Vec3, c: Vec3, major: f32, minor: f32) -> f32 {
    let q = p - c;
    let radial = vec2(q.x, q.z).length() - major;
    vec2(radial, q.y).length() - minor
}

fn capsule(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let t = (pa.dot(ba) / ba.length_squared()).clamp(0.0, 1.0);
    (pa - ba * t).length() - r
}

fn cylinder(p: Vec3, c: Vec3, r: f32, h: f32) -> f32 {
    let q = p - c;
    let d = vec2(q.xy().length() - r, q.z.abs() - h);
    d.x.max(d.y).min(0.0) + d.max(Vec2::ZERO).length()
}

fn round_box(p: Vec3, c: Vec3, b: Vec3, r: f32) -> f32 {
    let q = (p - c).abs() - b + Vec3::splat(r);
    q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r
}

fn capped_cone(p: Vec3, h: f32, r: f32) -> f32 {
    let q = vec2(p.xy().length(), p.z);
    let ba = vec2(-r, h);
    let pa = q - vec2(r, 0.0);
    let t = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);
    let side = (pa - ba * t).length();
    let inside = q.x <= r * (1.0 - (q.y / h).clamp(0.0, 1.0)) && q.y >= 0.0 && q.y <= h;
    let cap = q.y.min(h - q.y).abs();
    if inside {
        -side.min(cap)
    } else {
        side.min((q.y - h).max(-q.y).max(q.x - r * (1.0 - (q.y / h).clamp(0.0, 1.0))))
    }
}

fn rot_x(p: Vec3, a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    vec3(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
}

fn rot_y(p: Vec3, a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    vec3(p.x * c + p.z * s, p.y, -p.x * s + p.z * c)
}

fn rot_z(p: Vec3, a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    vec3(p.x * c - p.y * s, p.x * s + p.y * c, p.z)
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b * (1.0 - h) + a * h - k * h * (1.0 - h)
}

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t.clamp(0.0, 1.0))
}

fn napping_coon(scale: f32) -> Picture {
    let mut pet = Pet::new(Species::MaineCoon, 2, Accessory::None, 5);
    for _ in 0..90 {
        pet.update(1.0 / 60.0, Input { pointer: Some(vec2(0.4, -0.3)), ..Input::default() });
    }
    pet.start(Mood::Nap);
    for _ in 0..240 {
        pet.update(1.0 / 60.0, Input::default());
    }
    let mut canvas = Canvas::default();
    pet.draw(&mut canvas, scale, Outline::Sticker, true);
    crop_solid(&canvas)
}

fn crop_solid(canvas: &Canvas) -> Picture {
    let [x0, y0, x1, y1] = canvas.solid_bounds();
    let pad = 8usize;
    let x0 = x0.saturating_sub(pad);
    let y0 = y0.saturating_sub(pad);
    let x1 = (x1 + pad).min(canvas.width);
    let y1 = (y1 + pad).min(canvas.height);
    let width = x1 - x0;
    let height = y1 - y0;
    let mut pixels = vec![0u32; width * height];
    for y in 0..height {
        for x in 0..width {
            pixels[y * width + x] = canvas.pixels[(y0 + y) * canvas.width + x0 + x];
        }
    }
    Picture { width, height, pixels }
}

fn mockup(bed: &Picture, cat: &Picture, bg: u32, kind: u8) -> Picture {
    let width = 460;
    let height = 380;
    let mut picture = fill(width, height, bg);
    blit_center(&mut picture, bed, 230, 228);
    let (cx, cy) = match kind {
        2 => (230, 214),
        _ => (230, 198),
    };
    blit_center(&mut picture, cat, cx, cy);
    picture
}

fn mockup_sheet(beds: &[Picture], cat: &Picture, bg: u32) -> Picture {
    let cell_w = 460;
    let cell_h = 410;
    let kinds = [0usize, 1, 2, 10];
    let mut sheet = fill(cell_w * 4, cell_h, bg);
    for (i, kind) in kinds.into_iter().enumerate() {
        let mock = mockup(&beds[kind], cat, bg, kind as u8);
        blit(&mut sheet, i * cell_w, 0, &mock);
        label(&mut sheet, i * cell_w + 18, cell_h - 32, SHORT[kind], ink_for(bg), 2);
    }
    sheet
}

fn sheet(beds: &[Picture], bg: u32) -> Picture {
    let cell_w = 300;
    let cell_h = 330;
    let cols = 5;
    let rows = 4;
    let mut sheet = fill(cell_w * cols, cell_h * rows, bg);
    for (i, bed) in beds.iter().enumerate() {
        let ox = (i % cols) * cell_w;
        let oy = (i / cols) * cell_h;
        let tile = fit_bg(bed, bg, 260);
        blit(&mut sheet, ox + 20, oy + 6, &tile);
        let title = format!("{}  {}", i + 1, SHORT[i]);
        label(&mut sheet, ox + 18, oy + cell_h - 32, &title, ink_for(bg), 2);
    }
    sheet
}

fn current_sheet(bg: u32) -> Picture {
    let cell_w = 240;
    let cell_h = 260;
    let cols = 6;
    let rows = 2;
    let mut sheet = fill(cell_w * cols, cell_h * rows, bg);
    for style in 0..11u8 {
        let mut layer = Layer::new(220, 220);
        paint_bg(&mut layer, bg);
        let scale = if style == 7 { 0.78 } else { 1.45 };
        let y = if style == 7 { 206.0 } else { 140.0 };
        homes::paint(&mut layer, Vec2::new(110.0, y), scale, style);
        homes::front(&mut layer, Vec2::new(110.0, y), scale, style);
        let ox = (style as usize % cols) * cell_w;
        let oy = (style as usize / cols) * cell_h;
        blit_layer(&mut sheet, ox + 10, oy + 6, &layer);
        label(&mut sheet, ox + 14, oy + cell_h - 30, CURRENT[style as usize], ink_for(bg), 2);
    }
    sheet
}

fn load_concepts() -> Option<Vec<Picture>> {
    let mut sheets = Vec::new();
    for name in CONCEPT_SHEETS {
        sheets.push(decode_jpeg(&PathBuf::from(CONCEPT_DIR).join(name))?);
    }
    let mut crops = Vec::new();
    for (i, &(x0, y0, x1, y1)) in CONCEPT_CROPS.iter().enumerate() {
        crops.push(crop(&sheets[i / 5], x0, y0, x1, y1));
    }
    Some(crops)
}

fn decode_jpeg(path: &Path) -> Option<Picture> {
    let output = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(path)
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let width = 1280usize;
    let height = 720usize;
    if output.stdout.len() != width * height * 3 {
        return None;
    }
    let mut pixels = vec![0u32; width * height];
    for i in 0..width * height {
        let r = output.stdout[i * 3];
        let g = output.stdout[i * 3 + 1];
        let b = output.stdout[i * 3 + 2];
        pixels[i] = u32::from_le_bytes([r, g, b, 255]);
    }
    Some(Picture { width, height, pixels })
}

fn crop(src: &Picture, x0: usize, y0: usize, x1: usize, y1: usize) -> Picture {
    let x1 = x1.min(src.width);
    let y1 = y1.min(src.height);
    let width = x1.saturating_sub(x0);
    let height = y1.saturating_sub(y0);
    let mut pixels = vec![0u32; width * height];
    for y in 0..height {
        for x in 0..width {
            pixels[y * width + x] = src.pixels[(y0 + y) * src.width + x0 + x];
        }
    }
    Picture { width, height, pixels }
}

fn compare_group(concepts: &[Picture], beds: &[Picture], start: usize) -> Picture {
    let cell_w = 360;
    let cell_h = 380;
    let mut sheet = fill(cell_w * 2, 40 + cell_h * 5, LIGHT_BG);
    label(&mut sheet, 120, 12, "Concept", ink_for(LIGHT_BG), 2);
    label(&mut sheet, cell_w + 128, 12, "Render", ink_for(LIGHT_BG), 2);
    for i in 0..5 {
        let kind = start + i;
        let oy = 40 + i * cell_h;
        let concept = fit_rect(&concepts[kind], LIGHT_BG, 320, 300);
        let render = fit_bg(&beds[kind], LIGHT_BG, 320);
        blit(&mut sheet, 20, oy, &concept);
        blit(&mut sheet, cell_w + 20, oy, &render);
        let title = format!("{}  {}", kind + 1, SHORT[kind]);
        label(&mut sheet, 22, oy + 328, &title, ink_for(LIGHT_BG), 2);
    }
    sheet
}

fn compare_all(concepts: &[Picture], beds: &[Picture]) -> Picture {
    let group_w = 720;
    let group_h = 40 + 380 * 5;
    let mut sheet = fill(group_w * 2, group_h * 2, LIGHT_BG);
    for group in 0..4 {
        let panel = compare_group(concepts, beds, group * 5);
        blit(&mut sheet, (group % 2) * group_w, (group / 2) * group_h, &panel);
    }
    sheet
}

fn fit_rect(src: &Picture, bg: u32, width: usize, height: usize) -> Picture {
    let mut picture = fill(width, height, bg);
    let scale = (src.width as f32 / width as f32).max(src.height as f32 / height as f32).max(1.0);
    let dw = ((src.width as f32) / scale).round() as usize;
    let dh = ((src.height as f32) / scale).round() as usize;
    let ox = width.saturating_sub(dw) / 2;
    let oy = height.saturating_sub(dh) / 2;
    for y in 0..dh {
        for x in 0..dw {
            let sx = ((x as f32 + 0.5) * scale) as usize;
            let sy = ((y as f32 + 0.5) * scale) as usize;
            if sx < src.width && sy < src.height {
                picture.pixels[(oy + y) * width + ox + x] = src.pixels[sy * src.width + sx];
            }
        }
    }
    picture
}

fn fit_bg(src: &Picture, bg: u32, side: usize) -> Picture {
    let mut picture = fill(side, side, bg);
    blit_center(&mut picture, src, side / 2, side / 2);
    if src.width <= side && src.height <= side {
        return picture;
    }
    let mut scaled = fill(side, side, bg);
    let scale = (src.width.max(src.height) as f32) / side as f32;
    for y in 0..side {
        for x in 0..side {
            let sx = ((x as f32 + 0.5) * scale) as usize;
            let sy = ((y as f32 + 0.5) * scale) as usize;
            if sx < src.width && sy < src.height {
                let p = src.pixels[sy * src.width + sx];
                if p >> 24 > 0 {
                    scaled.pixels[y * side + x] = over_px(scaled.pixels[y * side + x], p);
                }
            }
        }
    }
    scaled
}

fn fill(width: usize, height: usize, hex: u32) -> Picture {
    let [r, g, b] = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
    Picture { width, height, pixels: vec![u32::from_le_bytes([r, g, b, 255]); width * height] }
}

fn paint_bg(layer: &mut Layer, hex: u32) {
    let [r, g, b] = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
    layer.pixels.fill(u32::from_le_bytes([r, g, b, 255]));
}

fn blit(dst: &mut Picture, ox: usize, oy: usize, src: &Picture) {
    for y in 0..src.height {
        for x in 0..src.width {
            let dx = ox + x;
            let dy = oy + y;
            if dx < dst.width && dy < dst.height {
                dst.pixels[dy * dst.width + dx] = src.pixels[y * src.width + x];
            }
        }
    }
}

fn blit_center(dst: &mut Picture, src: &Picture, cx: usize, cy: usize) {
    let ox = cx as i32 - src.width as i32 / 2;
    let oy = cy as i32 - src.height as i32 / 2;
    for y in 0..src.height {
        for x in 0..src.width {
            let dx = ox + x as i32;
            let dy = oy + y as i32;
            if dx >= 0 && dy >= 0 && (dx as usize) < dst.width && (dy as usize) < dst.height {
                let p = src.pixels[y * src.width + x];
                if p >> 24 > 0 {
                    let i = dy as usize * dst.width + dx as usize;
                    dst.pixels[i] = over_px(dst.pixels[i], p);
                }
            }
        }
    }
}

fn blit_layer(dst: &mut Picture, ox: usize, oy: usize, src: &Layer) {
    for y in 0..src.height {
        for x in 0..src.width {
            let dx = ox + x;
            let dy = oy + y;
            if dx < dst.width && dy < dst.height {
                dst.pixels[dy * dst.width + dx] = src.pixels[y * src.width + x];
            }
        }
    }
}

fn ink_for(bg: u32) -> u32 {
    if bg == DARK_BG { 0xF4EEF6 } else { 0x3A2742 }
}

fn label(picture: &mut Picture, x: usize, y: usize, text: &str, hex: u32, scale: usize) {
    let mut at = x;
    for ch in text.chars() {
        glyph(picture, at, y, ch, hex, scale);
        at += 6 * scale;
    }
}

fn glyph(picture: &mut Picture, x: usize, y: usize, ch: char, hex: u32, scale: usize) {
    let bits = bits(ch);
    let [r, g, b] = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
    let pixel = u32::from_le_bytes([r, g, b, 255]);
    for (row, bits) in bits.iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4 - col)) != 0 {
                for oy in 0..scale {
                    for ox in 0..scale {
                        let px = x + col * scale + ox;
                        let py = y + row * scale + oy;
                        if px < picture.width && py < picture.height {
                            picture.pixels[py * picture.width + px] = pixel;
                        }
                    }
                }
            }
        }
    }
}

fn bits(ch: char) -> [u8; 7] {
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
        'A' | 'a' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' | 'b' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' | 'c' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' | 'd' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' | 'e' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' | 'f' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' | 'g' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
        'H' | 'h' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' | 'i' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' | 'j' => [0x01, 0x01, 0x01, 0x01, 0x11, 0x11, 0x0E],
        'K' | 'k' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' | 'l' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' | 'm' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' | 'n' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' | 'o' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' | 'p' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' | 'q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' | 'r' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' | 's' => [0x0E, 0x11, 0x10, 0x0E, 0x01, 0x11, 0x0E],
        'T' | 't' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' | 'u' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' | 'v' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' | 'w' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' | 'x' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' | 'y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' | 'z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        _ => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    }
}

fn pack(c: Vec3, a: f32) -> u32 {
    let r = (c.x.clamp(0.0, 1.0) * 255.0) as u8;
    let g = (c.y.clamp(0.0, 1.0) * 255.0) as u8;
    let b = (c.z.clamp(0.0, 1.0) * 255.0) as u8;
    let a = (a.clamp(0.0, 1.0) * 255.0) as u8;
    u32::from_le_bytes([r, g, b, a])
}

fn over(under: u32, colour: Vec3, alpha: f32) -> u32 {
    over_px(under, pack(colour, alpha))
}

fn over_px(under: u32, src: u32) -> u32 {
    let [sr, sg, sb, sa] = src.to_le_bytes();
    if sa == 0 {
        return under;
    }
    if sa == 255 {
        return src;
    }
    let [dr, dg, db, da] = under.to_le_bytes();
    let a = sa as f32 / 255.0;
    let mix = |s: u8, d: u8| (s as f32 * a + d as f32 * (1.0 - a)).clamp(0.0, 255.0) as u8;
    let out_a = (a + da as f32 / 255.0 * (1.0 - a)) * 255.0;
    u32::from_le_bytes([mix(sr, dr), mix(sg, dg), mix(sb, db), out_a as u8])
}

fn save_png(path: &Path, picture: &Picture) {
    let mut raw = Vec::with_capacity((picture.width * 4 + 1) * picture.height);
    for y in 0..picture.height {
        raw.push(0);
        for x in 0..picture.width {
            raw.extend(picture.pixels[y * picture.width + x].to_le_bytes());
        }
    }
    let mut out = Vec::new();
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    let mut ihdr = Vec::new();
    ihdr.extend((picture.width as u32).to_be_bytes());
    ihdr.extend((picture.height as u32).to_be_bytes());
    ihdr.extend([8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &zlib_store(&raw));
    chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out).expect("png written");
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    out.extend(kind);
    out.extend(data);
    let mut crc = 0xFFFF_FFFFu32;
    for b in kind.iter().chain(data) {
        crc ^= u32::from(*b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { 0xEDB8_8320 ^ (crc >> 1) } else { crc >> 1 };
        }
    }
    out.extend((!crc).to_be_bytes());
}

fn zlib_store(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut i = 0;
    while i < data.len() {
        let n = (data.len() - i).min(65535);
        let last = i + n == data.len();
        out.push(u8::from(last));
        out.extend((n as u16).to_le_bytes());
        out.extend((!(n as u16)).to_le_bytes());
        out.extend(&data[i..i + n]);
        i += n;
    }
    let mut a = 1u32;
    let mut b = 0u32;
    for byte in data {
        a = (a + u32::from(*byte)) % 65521;
        b = (b + a) % 65521;
    }
    out.extend(((b << 16) | a).to_be_bytes());
    out
}
