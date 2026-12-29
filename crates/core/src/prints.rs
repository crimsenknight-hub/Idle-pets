use crate::yard::Layer;
use glam::Vec2;

pub fn paint(layer: &mut Layer, at: Vec2, scale: f32, fade: f32, kind: u8, colour: u32) {
    let ink = (0.62 * fade).clamp(0.0, 0.72);
    match kind {
        1 => hoof(layer, at, scale, ink, tint(colour, 0xB08978)),
        2 => bird(layer, at, scale, ink, tint(colour, 0xC4A090)),
        3 => padfoot(layer, at, scale, ink, tint(colour, 0xB7A090)),
        4 => webbed(layer, at, scale, ink, tint(colour, 0xC4A090)),
        5 => bunny(layer, at, scale, ink, tint(colour, 0xC49A88)),
        6 => claw(layer, at, scale, ink, tint(colour, 0xB7A090)),
        _ => paw(layer, at, scale, ink, tint(colour, 0xC49A88)),
    }
}

fn tint(colour: u32, fallback: u32) -> u32 {
    if colour == 0 { fallback } else { colour & 0x00FF_FFFF }
}

fn paw(layer: &mut Layer, at: Vec2, scale: f32, ink: f32, hex: u32) {
    layer.oval(at + Vec2::new(0.0, 1.2) * scale, Vec2::new(5.4, 4.2) * scale, hex, ink);
    layer.disc(at + Vec2::new(-4.0, -3.6) * scale, 1.7 * scale, hex, ink);
    layer.disc(at + Vec2::new(-1.4, -5.4) * scale, 1.8 * scale, hex, ink);
    layer.disc(at + Vec2::new(1.5, -5.4) * scale, 1.8 * scale, hex, ink);
    layer.disc(at + Vec2::new(4.1, -3.5) * scale, 1.7 * scale, hex, ink);
}

fn hoof(layer: &mut Layer, at: Vec2, scale: f32, ink: f32, hex: u32) {
    layer.oval(at + Vec2::new(-2.3, 0.0) * scale, Vec2::new(2.6, 5.2) * scale, hex, ink);
    layer.oval(at + Vec2::new(2.3, 0.0) * scale, Vec2::new(2.6, 5.2) * scale, hex, ink);
    layer.oval(at + Vec2::new(0.0, 3.4) * scale, Vec2::new(3.4, 1.6) * scale, hex, ink * 0.7);
}

fn bird(layer: &mut Layer, at: Vec2, scale: f32, ink: f32, hex: u32) {
    layer.oval(at, Vec2::new(2.2, 2.6) * scale, hex, ink);
    toe(layer, at, Vec2::new(-4.4, -5.2) * scale, scale, hex, ink);
    toe(layer, at, Vec2::new(0.0, -6.4) * scale, scale, hex, ink);
    toe(layer, at, Vec2::new(4.4, -5.2) * scale, scale, hex, ink);
    toe(layer, at, Vec2::new(0.0, 4.2) * scale, scale * 0.8, hex, ink);
}

fn padfoot(layer: &mut Layer, at: Vec2, scale: f32, ink: f32, hex: u32) {
    layer.oval(at, Vec2::new(4.8, 3.8) * scale, hex, ink);
    layer.disc(at + Vec2::new(-3.6, -3.4) * scale, 1.5 * scale, hex, ink);
    layer.disc(at + Vec2::new(-1.2, -4.8) * scale, 1.5 * scale, hex, ink);
    layer.disc(at + Vec2::new(1.3, -4.8) * scale, 1.5 * scale, hex, ink);
    layer.disc(at + Vec2::new(3.7, -3.3) * scale, 1.5 * scale, hex, ink);
    layer.oval(at + Vec2::new(0.0, 3.6) * scale, Vec2::new(2.2, 2.8) * scale, hex, ink * 0.85);
}

fn webbed(layer: &mut Layer, at: Vec2, scale: f32, ink: f32, hex: u32) {
    layer.oval(at + Vec2::new(0.0, 0.6) * scale, Vec2::new(6.4, 4.6) * scale, hex, ink * 0.55);
    bird(layer, at, scale, ink, hex);
}

fn bunny(layer: &mut Layer, at: Vec2, scale: f32, ink: f32, hex: u32) {
    layer.oval(at + Vec2::new(0.0, 1.6) * scale, Vec2::new(3.4, 6.4) * scale, hex, ink);
    layer.disc(at + Vec2::new(-2.2, -5.2) * scale, 1.5 * scale, hex, ink);
    layer.disc(at + Vec2::new(0.0, -6.2) * scale, 1.6 * scale, hex, ink);
    layer.disc(at + Vec2::new(2.2, -5.2) * scale, 1.5 * scale, hex, ink);
}

fn claw(layer: &mut Layer, at: Vec2, scale: f32, ink: f32, hex: u32) {
    padfoot(layer, at, scale, ink, hex);
    layer.disc(at + Vec2::new(-3.6, -5.4) * scale, 0.9 * scale, hex, ink);
    layer.disc(at + Vec2::new(-1.2, -6.8) * scale, 0.9 * scale, hex, ink);
    layer.disc(at + Vec2::new(1.3, -6.8) * scale, 0.9 * scale, hex, ink);
    layer.disc(at + Vec2::new(3.7, -5.3) * scale, 0.9 * scale, hex, ink);
}

fn toe(layer: &mut Layer, from: Vec2, tip: Vec2, scale: f32, hex: u32, ink: f32) {
    let mid = from + tip * 0.55;
    layer.oval(mid, Vec2::new(1.3, 3.2) * scale, hex, ink);
    layer.disc(from + tip, 1.2 * scale, hex, ink);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;

    #[test]
    fn every_track_kind_paints_a_print() {
        for kind in 0..7 {
            let mut layer = Layer::new(40, 40);
            paint(&mut layer, Vec2::new(20.0, 22.0), 1.4, 1.0, kind, 0);
            assert!(layer.pixels.iter().any(|p| *p >> 24 > 20), "track {kind}");
        }
    }

    #[test]
    fn a_chosen_print_colour_replaces_the_default_ink() {
        let mut plain = Layer::new(40, 40);
        let mut dyed = Layer::new(40, 40);
        paint(&mut plain, Vec2::new(20.0, 22.0), 1.4, 1.0, 0, 0);
        paint(&mut dyed, Vec2::new(20.0, 22.0), 1.4, 1.0, 0, 0x3366AA);
        assert_ne!(plain.pixels, dyed.pixels);
    }

    #[test]
    fn walking_animals_leave_the_print_their_feet_make() {
        let kind = |s: Species| s.tracks().expect("walks");
        assert_eq!(kind(Species::MaineCoon), 0);
        assert_eq!(kind(Species::Cat), 0);
        assert_eq!(kind(Species::Horse), 1);
        assert_eq!(kind(Species::Cow), 1);
        assert_eq!(kind(Species::Chicken), 2);
        assert_eq!(kind(Species::Duck), 4);
        assert_eq!(kind(Species::Penguin), 4);
        assert_eq!(kind(Species::Frog), 4);
        assert_eq!(kind(Species::Capybara), 4);
        assert_eq!(kind(Species::Bunny), 5);
        assert_eq!(kind(Species::Dragon), 6);
        assert_eq!(kind(Species::Tortoise), 3);
        assert!(Species::Goldfish.tracks().is_none());
    }
}
