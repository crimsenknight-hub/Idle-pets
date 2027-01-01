use pitterpat_core::glam::Vec2;
use pitterpat_core::toys::{Body, COUNT};
use pitterpat_core::yard::Layer;
use std::io::Write;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "toy-frames".into());
    std::fs::create_dir_all(&dir).unwrap();
    let scale = 9.0;
    let side = 360;
    for kind in 1..=COUNT as u8 {
        let mut still = Body::spawn(kind, Vec2::new(side as f32 * 0.5, side as f32 * 0.52));
        still.asleep = true;
        let mut layer = Layer::new(side, side);
        still.paint(&mut layer, scale);
        write_pam(&format!("{dir}/toy-{kind}.pam"), &layer);
        let mut body = Body::spawn(kind, Vec2::new(90.0, 70.0));
        body.shove(body.centre(), Vec2::new(280.0, -220.0), scale);
        for frame in 0..18 {
            let room = [pitterpat_core::toys::Pane { left: 24.0, top: 24.0, right: 336.0, bottom: 330.0 }];
            body.step(1.0 / 30.0, &room, scale);
            body.keep_in(&room);
            let mut frame_layer = Layer::new(side, side);
            body.paint(&mut frame_layer, scale);
            write_pam(&format!("{dir}/toy-{kind}-{frame:02}.pam"), &frame_layer);
        }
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
