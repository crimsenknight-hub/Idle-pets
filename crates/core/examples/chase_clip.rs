use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Vec2, vec2};
use pitterpat_core::pet::{Input, Pet};
use pitterpat_core::raster::{Canvas, Outline};
use pitterpat_core::toys::{Body, Pane};
use pitterpat_core::wear::Accessory;
use pitterpat_core::yard::Layer;
use std::io::Write;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "chase-frames".into());
    std::fs::create_dir_all(&dir).unwrap();
    let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 3);
    let mut toy = Body::spawn(1, Vec2::new(250.0, 210.0));
    toy.rest();
    let room = [Pane { left: 8.0, top: 8.0, right: 352.0, bottom: 300.0 }];
    let cursor = vec2(2.4, 0.2);
    for frame in 0..36 {
        if frame == 8 {
            toy.throw(Vec2::new(180.0, -40.0));
        }
        if frame >= 8 {
            toy.step(1.0 / 20.0, &room, 2.2);
            let at = toy.centre();
            pet.go_for(Some(vec2((at.x - 180.0) / 70.0, (210.0 - at.y) / 70.0)));
        } else {
            pet.go_for(None);
        }
        pet.update(1.0 / 20.0, Input { pointer: Some(cursor), ..Input::default() });
        let mut canvas = Canvas::default();
        pet.draw(&mut canvas, 70.0, Outline::Sticker, false);
        let mut layer = Layer::new(360, 300);
        let origin = Vec2::new(180.0, 210.0) - canvas.anchor;
        for y in 0..canvas.height {
            for x in 0..canvas.width {
                let p = canvas.pixels[y * canvas.width + x];
                if p >> 24 == 0 {
                    continue;
                }
                let dx = origin.x as i32 + x as i32;
                let dy = origin.y as i32 + y as i32;
                if dx < 0 || dy < 0 || dx >= 360 || dy >= 300 {
                    continue;
                }
                layer.pixels[dy as usize * 360 + dx as usize] = p;
            }
        }
        toy.paint(&mut layer, 2.2);
        write_pam(&format!("{dir}/chase-{frame:02}.pam"), &layer);
    }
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
        let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
        bytes.extend([whole(r), whole(g), whole(b), a]);
    }
    out.write_all(&bytes).unwrap();
}
