use pitterpat_core::glam::Vec2;
use pitterpat_core::toys::{Body, Pane};
use pitterpat_core::yard::Layer;
use std::io::Write;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "throw-frames".into());
    std::fs::create_dir_all(&dir).unwrap();
    let scale = 6.0;
    let side = 360;
    let room = [Pane { left: 8.0, top: 8.0, right: 352.0, bottom: 340.0 }];
    for (name, kind, vel) in [
        ("ball", 1u8, Vec2::new(280.0, -420.0)),
        ("feather", 4, Vec2::new(160.0, -180.0)),
        ("fish", 6, Vec2::new(240.0, -360.0)),
        ("bone", 7, Vec2::new(260.0, -380.0)),
        ("wall", 1, Vec2::new(520.0, -460.0)),
        ("rest", 2, Vec2::ZERO),
    ] {
        let mut body = Body::spawn(kind, Vec2::new(150.0, 200.0));
        if name == "rest" {
            body.rest();
        } else {
            body.throw(vel);
        }
        for frame in 0..28 {
            body.step(1.0 / 30.0, &room, scale);
            body.keep_in(&room);
            let mut layer = Layer::new(side, side);
            body.paint(&mut layer, scale);
            write_pam(&format!("{dir}/{name}-{frame:02}.pam"), &layer);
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
