use crate::yard::Layer;
use glam::Vec2;

pub fn paint(layer: &mut Layer, at: Vec2, scale: f32, fade: f32, kind: u8) {
    let ink = (0.62 * fade).clamp(0.0, 0.72);
    match kind {
        1 => hoof(layer, at, scale, ink),
        2 => bird(layer, at, scale, ink),
        3 => padfoot(layer, at, scale, ink),
        _ => paw(layer, at, scale, ink),
    }
}

fn paw(layer: &mut Layer, at: Vec2, scale: f32, ink: f32) {
    let hex = 0xC49A88;
    layer.oval(at + Vec2::new(0.0, 1.2) * scale, Vec2::new(5.4, 4.2) * scale, hex, ink);
    layer.disc(at + Vec2::new(-4.0, -3.6) * scale, 1.7 * scale, hex, ink);
    layer.disc(at + Vec2::new(-1.4, -5.4) * scale, 1.8 * scale, hex, ink);
    layer.disc(at + Vec2::new(1.5, -5.4) * scale, 1.8 * scale, hex, ink);
    layer.disc(at + Vec2::new(4.1, -3.5) * scale, 1.7 * scale, hex, ink);
}

fn hoof(layer: &mut Layer, at: Vec2, scale: f32, ink: f32) {
    let hex = 0xB08978;
    layer.oval(at + Vec2::new(-2.3, 0.0) * scale, Vec2::new(2.6, 5.2) * scale, hex, ink);
    layer.oval(at + Vec2::new(2.3, 0.0) * scale, Vec2::new(2.6, 5.2) * scale, hex, ink);
    layer.oval(at + Vec2::new(0.0, 3.4) * scale, Vec2::new(3.4, 1.6) * scale, hex, ink * 0.7);
}

fn bird(layer: &mut Layer, at: Vec2, scale: f32, ink: f32) {
    let hex = 0xC4A090;
    layer.oval(at, Vec2::new(2.2, 2.6) * scale, hex, ink);
    toe(layer, at, Vec2::new(-4.4, -5.2) * scale, scale, hex, ink);
    toe(layer, at, Vec2::new(0.0, -6.4) * scale, scale, hex, ink);
    toe(layer, at, Vec2::new(4.4, -5.2) * scale, scale, hex, ink);
    toe(layer, at, Vec2::new(0.0, 4.2) * scale, scale * 0.8, hex, ink);
}

fn padfoot(layer: &mut Layer, at: Vec2, scale: f32, ink: f32) {
    let hex = 0xB7A090;
    layer.oval(at, Vec2::new(4.8, 3.8) * scale, hex, ink);
    layer.disc(at + Vec2::new(-3.6, -3.4) * scale, 1.5 * scale, hex, ink);
    layer.disc(at + Vec2::new(-1.2, -4.8) * scale, 1.5 * scale, hex, ink);
    layer.disc(at + Vec2::new(1.3, -4.8) * scale, 1.5 * scale, hex, ink);
    layer.disc(at + Vec2::new(3.7, -3.3) * scale, 1.5 * scale, hex, ink);
    layer.oval(at + Vec2::new(0.0, 3.6) * scale, Vec2::new(2.2, 2.8) * scale, hex, ink * 0.85);
}

fn toe(layer: &mut Layer, from: Vec2, tip: Vec2, scale: f32, hex: u32, ink: f32) {
    let mid = from + tip * 0.55;
    layer.oval(mid, Vec2::new(1.3, 3.2) * scale, hex, ink);
    layer.disc(from + tip, 1.2 * scale, hex, ink);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_track_kind_paints_a_print() {
        for kind in 0..4 {
            let mut layer = Layer::new(40, 40);
            paint(&mut layer, Vec2::new(20.0, 22.0), 1.4, 1.0, kind);
            assert!(layer.pixels.iter().any(|p| *p >> 24 > 20), "track {kind}");
        }
    }
}
