use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Vec2, vec2};
use pitterpat_core::homes;
use pitterpat_core::pet::{House, Input, Pet};
use pitterpat_core::raster::{Canvas, Outline};
use pitterpat_core::wardrobe::HOMES;
use pitterpat_core::wear::Accessory;
use pitterpat_core::yard::Layer;
use std::path::{Path, PathBuf};

const LIGHT: u32 = 0xF3EEE6;
const DARK: u32 = 0x2A2433;

fn main() {
    let out =
        std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/opt/cursor/artifacts"));
    std::fs::create_dir_all(&out).expect("artifacts");
    let mut light = sheet(LIGHT);
    let mut dark = sheet(DARK);
    save_png(&out.join("beds-sheet-light.png"), &light);
    save_png(&out.join("beds-sheet-dark.png"), &dark);
    let _ = (&mut light, &mut dark);
    for style in [0u8, 1, 2, 4, 10, 16] {
        save_png(
            &out.join(format!("nap-{}-medium.png", slug(HOMES[style as usize]))),
            &nap(style, 96.0, LIGHT),
        );
    }
    save_png(&out.join("nap-eats-the-taskbar-capped.png"), &fit(&nap(1, 680.0, LIGHT), 720));
    save_png(&out.join("beds-side-light.png"), &side_sheet(LIGHT));
    save_png(&out.join("beds-side-dark.png"), &side_sheet(DARK));
}

fn slug(name: &str) -> String {
    name.to_ascii_lowercase().replace(' ', "-")
}

fn sheet(bg: u32) -> Picture {
    let cell_w = 240;
    let cell_h = 250;
    let mut picture = fill(cell_w * 5, cell_h * 4, bg);
    for style in 0..20u8 {
        let mut layer = Layer::new(220, 220);
        paint_bg(&mut layer, bg);
        homes::paint(&mut layer, Vec2::new(110.0, 168.0), 1.15, style);
        homes::front(&mut layer, Vec2::new(110.0, 168.0), 1.15, style);
        let ox = (style as usize % 5) * cell_w;
        let oy = (style as usize / 5) * cell_h;
        blit_layer(&mut picture, ox + 10, oy + 4, &layer);
    }
    picture
}

fn side_sheet(bg: u32) -> Picture {
    sheet(bg)
}

fn nap(style: u8, px: f32, bg: u32) -> Picture {
    let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 3);
    pet.host(House {
        live: true,
        home: Some(Vec2::ZERO),
        home_style: style,
        bowls: false,
        ..House::default()
    });
    pet.temper.nap_after = 1.5;
    let mut settled = false;
    for _ in 0..900 {
        pet.update(1.0 / 20.0, Input { pointer: Some(vec2(3.2, 0.0)), ..Input::default() });
        if pet.settled_on_bed() {
            settled = true;
            break;
        }
    }
    assert!(settled && pet.mood() == Some(pitterpat_core::moves::Mood::Nap));
    let mut shown = false;
    for held in 0..90 {
        pet.update(1.0 / 20.0, Input { pointer: Some(vec2(3.2, 0.0)), ..Input::default() });
        if held >= 40 && pet.settled_on_bed() && pet.has_puffs() {
            shown = true;
            break;
        }
    }
    assert!(shown);
    let home_scale = homes::bed_scale_for(px);
    let pet_scale = px * homes::sleep_fit(style);
    let side = ((px * 3.4).max(280.0)) as usize;
    let mut layer = Layer::new(side, side);
    paint_bg(&mut layer, bg);
    let bed = vec2(side as f32 * 0.5, side as f32 * 0.72);
    homes::paint(&mut layer, bed, home_scale, style);
    let mut canvas = Canvas::default();
    pet.draw(&mut canvas, pet_scale, Outline::Sticker, pet_scale < 280.0);
    let lift = homes::rest_lift(style) * home_scale;
    blit_canvas(&mut layer, &canvas, bed - vec2(0.0, lift));
    let mut lip = Layer::new(side, side);
    homes::cover_pet(&mut layer.pixels, layer.width, layer.height, bed, home_scale, style, &mut lip);
    Picture { width: layer.width, height: layer.height, pixels: layer.pixels }
}

struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
}

fn fit(src: &Picture, side: usize) -> Picture {
    let mut picture = fill(side, side, LIGHT);
    let scale = (side as f32 / src.width.max(src.height) as f32).min(1.0);
    let width = (src.width as f32 * scale).round() as usize;
    let height = (src.height as f32 * scale).round() as usize;
    let ox = (side - width) / 2;
    let oy = (side - height) / 2;
    for y in 0..height {
        for x in 0..width {
            let sx = x * src.width / width.max(1);
            let sy = y * src.height / height.max(1);
            picture.pixels[(oy + y) * side + ox + x] = src.pixels[sy * src.width + sx];
        }
    }
    picture
}

fn fill(width: usize, height: usize, bg: u32) -> Picture {
    let [r, g, b, _] = bg.to_le_bytes();
    let pixel = u32::from_le_bytes([r, g, b, 255]);
    Picture { width, height, pixels: vec![pixel; width * height] }
}

fn paint_bg(layer: &mut Layer, bg: u32) {
    let [r, g, b, _] = bg.to_le_bytes();
    let pixel = u32::from_le_bytes([r, g, b, 255]);
    layer.pixels.fill(pixel);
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

fn blit_canvas(layer: &mut Layer, canvas: &Canvas, at: Vec2) {
    let origin = at - canvas.anchor;
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            let p = canvas.pixels[y * canvas.width + x];
            if p >> 24 == 0 {
                continue;
            }
            let dx = origin.x as i32 + x as i32;
            let dy = origin.y as i32 + y as i32;
            if dx < 0 || dy < 0 || dx >= layer.width as i32 || dy >= layer.height as i32 {
                continue;
            }
            let i = dy as usize * layer.width + dx as usize;
            layer.pixels[i] = over(layer.pixels[i], p);
        }
    }
}

fn over(under: u32, src: u32) -> u32 {
    let [sr, sg, sb, sa] = src.to_le_bytes();
    if sa == 0 {
        return under;
    }
    if sa == 255 {
        return src;
    }
    let [br, bg, bb, _] = under.to_le_bytes();
    let a = sa as f32 / 255.0;
    let mix = |s: u8, d: u8| ((s as f32 * a) + (d as f32 * (1.0 - a))) as u8;
    u32::from_le_bytes([mix(sr, br), mix(sg, bg), mix(sb, bb), 255])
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
    std::fs::write(path, out).expect("png");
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
