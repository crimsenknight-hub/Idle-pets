use crate::yard::Layer;
use glam::Vec2;
use std::cell::RefCell;

thread_local! {
    static STAMP: RefCell<Layer> = RefCell::new(Layer::new(48, 48));
}

pub fn paint(layer: &mut Layer, at: Vec2, scale: f32, fade: f32, kind: u8, colour: u32) {
    paint_turned(layer, at, scale, fade, kind, colour, 0.0);
}

pub fn paint_turned(layer: &mut Layer, at: Vec2, scale: f32, fade: f32, kind: u8, colour: u32, turn: f32) {
    let ink = (0.62 * fade).clamp(0.0, 0.72);
    let side = ((56.0 * scale.max(1.0)).ceil() as usize).clamp(48, 512);
    let mid = Vec2::splat(side as f32 * 0.5);
    STAMP.with(|slot| {
        let mut stamp = slot.borrow_mut();
        stamp.fit(side, side);
        match kind {
            1 => hoof(&mut stamp, mid, scale, ink, tint(colour, 0xB08978)),
            2 => bird(&mut stamp, mid, scale, ink, tint(colour, 0xC4A090)),
            3 => padfoot(&mut stamp, mid, scale, ink, tint(colour, 0xB7A090)),
            4 => webbed(&mut stamp, mid, scale, ink, tint(colour, 0xC4A090)),
            5 => bunny(&mut stamp, mid, scale, ink, tint(colour, 0xC49A88)),
            6 => claw(&mut stamp, mid, scale, ink, tint(colour, 0xB7A090)),
            _ => paw(&mut stamp, mid, scale, ink, tint(colour, 0xC49A88)),
        }
        let (s, c) = turn.sin_cos();
        for y in 0..stamp.height {
            for x in 0..stamp.width {
                let pixel = stamp.pixels[y * stamp.width + x];
                if pixel >> 24 == 0 {
                    continue;
                }
                let local = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid;
                let spun = Vec2::new(local.x * c - local.y * s, local.x * s + local.y * c);
                let dest = at + spun;
                let dx = dest.x.floor() as i32;
                let dy = dest.y.floor() as i32;
                if dx < 0 || dy < 0 || dx >= layer.width as i32 || dy >= layer.height as i32 {
                    continue;
                }
                let i = dy as usize * layer.width + dx as usize;
                layer.pixels[i] = over_print(layer.pixels[i], pixel);
            }
        }
    });
}

fn over_print(under: u32, over: u32) -> u32 {
    let alpha = over >> 24;
    if alpha == 0 {
        return under;
    }
    if under >> 24 == 0 || alpha == 255 {
        return over;
    }
    let mix = |shift: u32| {
        let a = (over >> shift) & 255;
        let b = (under >> shift) & 255;
        (a * alpha + b * (255 - alpha)) / 255
    };
    mix(0) | mix(8) << 8 | mix(16) << 16 | alpha.max(under >> 24) << 24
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
    fn a_turned_print_points_along_the_step() {
        let mut flat = Layer::new(48, 48);
        let mut turned = Layer::new(48, 48);
        paint_turned(&mut flat, Vec2::new(24.0, 24.0), 1.4, 1.0, 0, 0, 0.0);
        paint_turned(&mut turned, Vec2::new(24.0, 24.0), 1.4, 1.0, 0, 0, std::f32::consts::FRAC_PI_2);
        let mass = |layer: &Layer| {
            let mut sx = 0.0;
            let mut sy = 0.0;
            let mut n = 0.0;
            for y in 0..layer.height {
                for x in 0..layer.width {
                    if layer.pixels[y * layer.width + x] >> 24 > 20 {
                        sx += x as f32;
                        sy += y as f32;
                        n += 1.0;
                    }
                }
            }
            (sx / n, sy / n)
        };
        let (fx, fy) = mass(&flat);
        let (tx, ty) = mass(&turned);
        assert!(fy < 24.0, "toes sit above the pad");
        assert!(tx > 24.0, "a quarter turn points the toes right");
        assert!((fx - 24.0).abs() < 3.0 && (ty - 24.0).abs() < 3.0);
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

    #[test]
    fn a_large_print_still_paints_past_the_old_stamp() {
        let mut layer = Layer::new(160, 160);
        paint(&mut layer, Vec2::new(80.0, 80.0), 4.0, 1.0, 0, 0);
        let far = layer.pixels.iter().enumerate().any(|(i, p)| {
            let x = (i % 160) as i32;
            let y = (i / 160) as i32;
            *p >> 24 > 20 && (x - 80).abs() + (y - 80).abs() > 28
        });
        assert!(far);
    }
}
