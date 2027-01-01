use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Vec2, vec2};
use pitterpat_core::homes;
use pitterpat_core::pet::{House, Input, Pet};
use pitterpat_core::raster::{Canvas, Outline};
use pitterpat_core::wear::Accessory;
use pitterpat_core::yard::Layer;
use std::io::Write;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "bed-nap".into());
    std::fs::create_dir_all(&dir).unwrap();
    for (style, name) in [(1u8, "cloud"), (2, "cave"), (4, "teacup"), (10, "sofa")] {
        for (size, px) in [("medium", 96.0f32), ("large", 176.0)] {
            for (tone, bg) in [("light", 0xF4EFE8u32), ("dark", 0x1A1A1Au32)] {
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
                assert!(settled);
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
                let side = (px * 3.2) as usize;
                let mut layer = Layer::new(side, side);
                fill(&mut layer, bg);
                let bed = vec2(side as f32 * 0.5, side as f32 * 0.72);
                homes::paint(&mut layer, bed, home_scale, style);
                let mut canvas = Canvas::default();
                pet.draw(&mut canvas, pet_scale, Outline::Sticker, pet_scale < 280.0);
                let lift = homes::rest_lift(style) * home_scale;
                blit(&mut layer, &canvas, bed - vec2(0.0, lift));
                let mut lip = Layer::new(side, side);
                homes::cover_pet(
                    &mut layer.pixels,
                    layer.width,
                    layer.height,
                    bed,
                    home_scale,
                    style,
                    &mut lip,
                );
                write_pam(&format!("{dir}/{name}-{size}-{tone}.pam"), &layer);
            }
        }
    }
}

fn fill(layer: &mut Layer, hex: u32) {
    let [r, g, b, _] = hex.to_le_bytes();
    let pixel = u32::from_le_bytes([r, g, b, 255]);
    layer.pixels.fill(pixel);
}

fn blit(layer: &mut Layer, canvas: &Canvas, at: Vec2) {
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

fn write_pam(path: &str, layer: &Layer) {
    let mut out = std::fs::File::create(path).unwrap();
    write!(
        out,
        "P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
        layer.width, layer.height
    )
    .unwrap();
    let mut bytes = Vec::with_capacity(layer.pixels.len() * 4);
    for pixel in &layer.pixels {
        let [r, g, b, a] = pixel.to_le_bytes();
        bytes.extend([r, g, b, a]);
    }
    out.write_all(&bytes).unwrap();
}
