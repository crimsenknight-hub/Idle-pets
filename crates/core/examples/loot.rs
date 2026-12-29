use pitterpat_core::gacha::{self, Find};
use pitterpat_core::glam::Vec2;
use pitterpat_core::loot;
use pitterpat_core::yard::{self, Layer};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let folder = args.get(1).map(String::as_str).unwrap_or(".");
    save(&scene_coins(), &format!("{folder}/coins.pam"));
    save(&scene_bowl(), &format!("{folder}/bowl.pam"));
    save(&scene_chest(), &format!("{folder}/chest.pam"));
    save(&scene_reveal(), &format!("{folder}/reveal.pam"));
}

fn scene_coins() -> Layer {
    let mut layer = Layer::new(320, 160);
    yard::home(&mut layer, Vec2::new(90.0, 100.0), 1.0, 0);
    loot::coin(&mut layer, Vec2::new(170.0, 70.0), 1.0, Find::Coin, 0.0);
    loot::coin(&mut layer, Vec2::new(220.0, 88.0), 1.0, Find::Pile, -1.0);
    loot::coin(&mut layer, Vec2::new(270.0, 64.0), 1.0, Find::Gem, 1.0);
    loot::counter(&mut layer, Vec2::new(160.0, 118.0), 1.0, 42);
    layer
}

fn scene_bowl() -> Layer {
    let mut layer = Layer::new(280, 150);
    yard::home(&mut layer, Vec2::new(80.0, 90.0), 1.0, 0);
    yard::bowl(&mut layer, Vec2::new(170.0, 100.0), 1.0, 0.8, false);
    loot::pile(&mut layer, Vec2::new(170.0, 100.0), 1.0, 6);
    loot::counter(&mut layer, Vec2::new(150.0, 40.0), 1.0, 18);
    layer
}

fn scene_chest() -> Layer {
    let mut layer = Layer::new(300, 180);
    yard::home(&mut layer, Vec2::new(80.0, 110.0), 1.0, 0);
    loot::chest(&mut layer, Vec2::new(190.0, 108.0), 1.0, 0.0);
    loot::chest(&mut layer, Vec2::new(250.0, 108.0), 1.0, 1.0);
    loot::counter(&mut layer, Vec2::new(150.0, 36.0), 1.0, 50);
    layer
}

fn scene_reveal() -> Layer {
    let mut layer = Layer::new(360, 200);
    yard::home(&mut layer, Vec2::new(70.0, 140.0), 1.0, 0);
    loot::chest(&mut layer, Vec2::new(180.0, 140.0), 1.0, 1.0);
    let items = gacha::catalog();
    for (i, item) in items.iter().take(3).enumerate() {
        loot::gift(&mut layer, Vec2::new(80.0 + i as f32 * 90.0, 58.0), 1.0, *item, i != 1);
    }
    loot::counter(&mut layer, Vec2::new(180.0, 22.0), 1.0, 12);
    layer
}

fn save(layer: &Layer, file: &str) {
    let mut out = std::fs::File::create(file).expect("a writable file");
    write!(
        out,
        "P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
        layer.width, layer.height
    )
    .expect("written");
    let mut bytes = Vec::with_capacity(layer.pixels.len() * 4);
    for p in &layer.pixels {
        let [r, g, b, a] = p.to_le_bytes();
        let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
        bytes.extend([whole(r), whole(g), whole(b), a]);
    }
    out.write_all(&bytes).expect("written");
}
