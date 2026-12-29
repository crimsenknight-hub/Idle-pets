use crate::yard::Layer;
use glam::Vec2;

const INK: u32 = 0x3A2742;

pub const BOWL_SKINS: usize = 6;
pub const BOWLS: [&str; BOWL_SKINS] = ["Classic", "Ceramic", "Paw Print", "Heart", "Wooden", "Gold"];

pub fn paint(layer: &mut Layer, at: Vec2, scale: f32, fill: f32, water: bool, skin: u8, colour: u32) {
    let skin = skin.min(BOWL_SKINS as u8 - 1);
    let (body, rim, well, shine) = palette(skin);
    let body = tint(body, colour);
    let rim = tint(rim, colour);
    let well = if colour == 0 { well } else { tint(well, colour) };
    layer.oval(at + Vec2::new(0.0, 5.0) * scale, Vec2::new(17.0, 5.0) * scale, 0x8A7A92, 0.18);
    match skin {
        1 => ceramic(layer, at, scale, body, rim, well, shine),
        4 => wooden(layer, at, scale, body, rim, well),
        5 => gold(layer, at, scale, body, rim, well, shine),
        _ => classic(layer, at, scale, body, rim, well, shine),
    }
    if fill > 0.05 {
        let hex = if water { 0x9ED4EA } else { 0xE0A36A };
        let deep = if water { 0x7EC4DE } else { 0xD49258 };
        let amount = fill.clamp(0.35, 1.0);
        layer.oval(at + Vec2::new(0.0, -0.4) * scale, Vec2::new(11.0, 4.4) * scale * amount, deep, 1.0);
        layer.oval(at + Vec2::new(0.0, -1.0) * scale, Vec2::new(9.4, 3.4) * scale * amount, hex, 1.0);
        if water {
            layer.oval(
                at + Vec2::new(-2.4, -1.8) * scale,
                Vec2::new(3.2, 1.2) * scale * amount,
                0xE8F6FC,
                0.85,
            );
        } else {
            for (x, y) in [(-3.0, -0.6), (1.4, -1.4), (3.2, 0.4), (-0.6, 0.8)] {
                layer.disc(at + Vec2::new(x, y) * scale, 1.3 * scale * amount, 0xC4844A, 1.0);
            }
        }
    }
    match skin {
        2 => paw(layer, at + Vec2::new(0.0, 3.4) * scale, scale, tint(0xC4846A, colour)),
        3 => heart(layer, at + Vec2::new(0.0, 3.2) * scale, scale, tint(0xE4577A, colour)),
        _ => {}
    }
}

fn palette(skin: u8) -> (u32, u32, u32, u32) {
    match skin {
        1 => (0xF4F7FB, 0x7EB6D9, 0xE4EEF6, 0xFFFFFF),
        2 => (0xF7E6D4, 0xE0B48A, 0xFFF4E6, 0xFFF8F0),
        3 => (0xF7D6E4, 0xE7A0C0, 0xFFEAF2, 0xFFF6FA),
        4 => (0xD2A56A, 0xA87440, 0xE8C48A, 0xF0D2A0),
        5 => (0xF0D36A, 0xC9A24A, 0xF6E27A, 0xFFF4C4),
        _ => (0xF4E6D8, 0xE0C8B0, 0xFFF6EA, 0xFFFBF6),
    }
}

fn classic(layer: &mut Layer, at: Vec2, scale: f32, body: u32, rim: u32, well: u32, shine: u32) {
    ink_oval(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(16.5, 8.2) * scale, rim);
    fill_oval(layer, at + Vec2::new(0.0, 1.2) * scale, Vec2::new(15.2, 7.2) * scale, body);
    fill_oval(layer, at + Vec2::new(0.0, -1.4) * scale, Vec2::new(13.4, 5.2) * scale, rim);
    fill_oval(layer, at + Vec2::new(0.0, -1.8) * scale, Vec2::new(11.6, 4.2) * scale, well);
    fill_oval(layer, at + Vec2::new(-4.0, -2.6) * scale, Vec2::new(4.0, 1.4) * scale, shine);
}

fn ceramic(layer: &mut Layer, at: Vec2, scale: f32, body: u32, rim: u32, well: u32, shine: u32) {
    ink_oval(layer, at + Vec2::new(0.0, 2.4) * scale, Vec2::new(17.2, 8.8) * scale, rim);
    fill_oval(layer, at + Vec2::new(0.0, 1.4) * scale, Vec2::new(15.6, 7.6) * scale, body);
    fill_oval(layer, at + Vec2::new(0.0, -1.6) * scale, Vec2::new(14.2, 5.6) * scale, rim);
    fill_oval(layer, at + Vec2::new(0.0, -1.8) * scale, Vec2::new(12.4, 4.6) * scale, 0xF7FBFE);
    fill_oval(layer, at + Vec2::new(0.0, -2.0) * scale, Vec2::new(11.2, 4.0) * scale, well);
    fill_oval(layer, at + Vec2::new(-4.4, -3.0) * scale, Vec2::new(4.6, 1.6) * scale, shine);
    fill_oval(layer, at + Vec2::new(0.0, 4.6) * scale, Vec2::new(10.0, 1.6) * scale, rim);
}

fn wooden(layer: &mut Layer, at: Vec2, scale: f32, body: u32, rim: u32, well: u32) {
    ink_oval(layer, at + Vec2::new(0.0, 2.2) * scale, Vec2::new(16.8, 8.4) * scale, rim);
    fill_oval(layer, at + Vec2::new(0.0, 1.2) * scale, Vec2::new(15.4, 7.4) * scale, body);
    for i in 0..4 {
        let y = 0.4 + i as f32 * 1.6;
        fill_oval(layer, at + Vec2::new(0.0, y) * scale, Vec2::new(13.0 - i as f32, 0.7) * scale, rim);
    }
    fill_oval(layer, at + Vec2::new(0.0, -1.6) * scale, Vec2::new(13.2, 5.0) * scale, rim);
    fill_oval(layer, at + Vec2::new(0.0, -1.8) * scale, Vec2::new(11.4, 4.0) * scale, well);
}

fn gold(layer: &mut Layer, at: Vec2, scale: f32, body: u32, rim: u32, well: u32, shine: u32) {
    ink_oval(layer, at + Vec2::new(0.0, 2.2) * scale, Vec2::new(17.0, 8.6) * scale, rim);
    fill_oval(layer, at + Vec2::new(0.0, 1.2) * scale, Vec2::new(15.6, 7.6) * scale, body);
    fill_oval(layer, at + Vec2::new(0.0, -1.6) * scale, Vec2::new(14.0, 5.4) * scale, rim);
    fill_oval(layer, at + Vec2::new(0.0, -1.8) * scale, Vec2::new(11.6, 4.2) * scale, well);
    fill_oval(layer, at + Vec2::new(-4.2, -2.8) * scale, Vec2::new(4.4, 1.5) * scale, shine);
    fill_oval(layer, at + Vec2::new(5.0, 2.4) * scale, Vec2::new(2.2, 1.0) * scale, shine);
}

fn paw(layer: &mut Layer, at: Vec2, scale: f32, hex: u32) {
    layer.disc(at + Vec2::new(0.0, 0.6) * scale, 2.2 * scale, hex, 1.0);
    layer.disc(at + Vec2::new(-2.2, -1.4) * scale, 1.2 * scale, hex, 1.0);
    layer.disc(at + Vec2::new(2.2, -1.4) * scale, 1.2 * scale, hex, 1.0);
    layer.disc(at + Vec2::new(0.0, -2.4) * scale, 1.2 * scale, hex, 1.0);
}

fn heart(layer: &mut Layer, at: Vec2, scale: f32, hex: u32) {
    layer.disc(at + Vec2::new(-1.6, -0.6) * scale, 1.8 * scale, hex, 1.0);
    layer.disc(at + Vec2::new(1.6, -0.6) * scale, 1.8 * scale, hex, 1.0);
    layer.disc(at + Vec2::new(0.0, 1.0) * scale, 2.0 * scale, hex, 1.0);
}

fn tint(base: u32, colour: u32) -> u32 {
    if colour == 0 {
        return base;
    }
    mix(base, colour, 0.62)
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let x = ((a >> shift) & 255) as f32;
        let y = ((b >> shift) & 255) as f32;
        ((x + (y - x) * t).round() as u32) & 255
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

fn ink_oval(layer: &mut Layer, at: Vec2, radius: Vec2, hex: u32) {
    layer.oval(at, radius + Vec2::splat(1.8), INK, 1.0);
    layer.oval(at, radius, hex, 1.0);
}

fn fill_oval(layer: &mut Layer, at: Vec2, radius: Vec2, hex: u32) {
    layer.oval(at, radius, hex, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bowl_skin_paints_food_and_water() {
        for skin in 0..BOWL_SKINS as u8 {
            let mut food = Layer::new(80, 48);
            paint(&mut food, Vec2::new(40.0, 24.0), 1.4, 1.0, false, skin, 0);
            assert!(food.pixels.iter().any(|p| *p >> 24 > 20), "food {skin}");
            let mut water = Layer::new(80, 48);
            paint(&mut water, Vec2::new(40.0, 24.0), 1.4, 0.6, true, skin, 0x7EB6D9);
            assert!(water.pixels.iter().any(|p| *p >> 24 > 20), "water {skin}");
        }
        assert_eq!(BOWLS.len(), BOWL_SKINS);
    }
}
