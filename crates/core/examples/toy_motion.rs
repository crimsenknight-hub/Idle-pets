use pitterpat_core::glam::Vec2;
use pitterpat_core::toys::{Body, COUNT};
use pitterpat_core::yard::Layer;
use std::io::Write;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "toy-frames".into());
    std::fs::create_dir_all(&dir).unwrap();
    for kind in 1..=COUNT as u8 {
        let mut body = Body::spawn(kind, Vec2::new(70.0, 36.0));
        body.shove(body.centre(), Vec2::new(220.0, -160.0), 1.0);
        for frame in 0..24 {
            body.step(1.0 / 30.0, 110.0, 1.0);
            body.keep_in(8.0, 8.0, 180.0, 120.0, 1.0);
            let mut layer = Layer::new(180, 120);
            body.paint(&mut layer, 1.0);
            let path = format!("{dir}/toy-{kind}-{frame:02}.pam");
            write_pam(&path, &layer);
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
