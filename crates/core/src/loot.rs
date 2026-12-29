use crate::anatomy::rgb;
use crate::gacha::{self, Find, Item};
use crate::yard::Layer;
use glam::Vec2;

const INK: u32 = 0x41335A;
const WOOD: u32 = 0xE0B07A;
const WOOD_DARK: u32 = 0xC48A58;
const GOLD: u32 = 0xF0D36A;
const GOLD_DARK: u32 = 0xD4A84A;
const CREAM: u32 = 0xFFF6EA;

pub fn coin(layer: &mut Layer, at: Vec2, scale: f32, kind: Find, bob: f32) {
    let at = at + Vec2::new(0.0, bob);
    match kind {
        Find::Coin => one_coin(layer, at, scale, 1.0),
        Find::Pile => {
            one_coin(layer, at + Vec2::new(-8.0, 4.0) * scale, scale, 0.9);
            one_coin(layer, at + Vec2::new(8.0, 3.0) * scale, scale, 0.9);
            one_coin(layer, at + Vec2::new(0.0, -4.0) * scale, scale, 1.0);
        }
        Find::Gem => gem(layer, at, scale),
    }
}

fn one_coin(layer: &mut Layer, at: Vec2, scale: f32, size: f32) {
    let r = 7.4 * scale * size;
    layer.disc(at, r + 1.6 * scale, INK, 1.0);
    layer.disc(at, r, GOLD, 1.0);
    layer.disc(at, r * 0.62, GOLD_DARK, 1.0);
    layer.disc(at, r * 0.42, GOLD, 1.0);
    layer.disc(at + Vec2::new(-1.8, -1.8) * scale * size, 1.8 * scale * size, 0xFFF6C4, 0.95);
}

fn gem(layer: &mut Layer, at: Vec2, scale: f32) {
    diamond(layer, at, 9.5 * scale, INK, 1.0);
    diamond(layer, at, 7.6 * scale, 0xCDB4F0, 1.0);
    diamond(layer, at + Vec2::new(-1.2, -1.6) * scale, 2.6 * scale, CREAM, 0.9);
    spark(layer, at + Vec2::new(8.0, -8.0) * scale, 2.2 * scale);
}

pub fn pile(layer: &mut Layer, at: Vec2, scale: f32, coins: u32) {
    if coins == 0 {
        return;
    }
    let n = coins.min(8);
    for i in 0..n {
        let x = (i % 3) as f32 * 7.0 - 7.0;
        let y = -((i / 3) as f32) * 5.0 - 7.0;
        one_coin(layer, at + Vec2::new(x, y) * scale, scale * 0.78, 0.88);
    }
}

pub fn chest(layer: &mut Layer, at: Vec2, scale: f32, open: f32) {
    let lid = open.clamp(0.0, 1.0);
    layer.oval(at + Vec2::new(0.0, 16.0) * scale, Vec2::new(24.0, 6.0) * scale, 0xC4A090, 0.45);
    boxy(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(22.0, 12.0) * scale, 4.0 * scale, INK);
    boxy(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(20.0, 10.2) * scale, 3.2 * scale, WOOD);
    boxy(layer, at + Vec2::new(0.0, 8.5) * scale, Vec2::new(18.0, 6.5) * scale, 2.4 * scale, WOOD_DARK);
    boxy(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(20.0, 2.2) * scale, 1.0 * scale, GOLD);
    boxy(layer, at + Vec2::new(-16.0, 6.0) * scale, Vec2::new(3.0, 10.0) * scale, 1.2 * scale, GOLD);
    boxy(layer, at + Vec2::new(16.0, 6.0) * scale, Vec2::new(3.0, 10.0) * scale, 1.2 * scale, GOLD);
    let hinge = at + Vec2::new(0.0, -5.0) * scale;
    let lid_at = hinge + Vec2::new(0.0, -6.0 - 5.0 * lid) * scale;
    boxy(layer, lid_at, Vec2::new(22.0, 7.0 - 1.4 * lid) * scale, 4.4 * scale, INK);
    boxy(layer, lid_at, Vec2::new(20.0, 5.4 - 1.0 * lid) * scale, 3.6 * scale, GOLD);
    boxy(layer, lid_at + Vec2::new(0.0, 0.6) * scale, Vec2::new(17.5, 3.4) * scale, 2.6 * scale, WOOD);
    boxy(layer, hinge, Vec2::new(18.0, 2.4) * scale, 1.2 * scale, INK);
    boxy(layer, hinge, Vec2::new(16.4, 1.5) * scale, 1.0 * scale, GOLD_DARK);
    if lid < 0.35 {
        layer.disc(at + Vec2::new(0.0, 2.0) * scale, 4.4 * scale, INK, 1.0);
        layer.disc(at + Vec2::new(0.0, 2.0) * scale, 3.2 * scale, GOLD, 1.0);
        layer.disc(at + Vec2::new(0.0, 2.6) * scale, 1.2 * scale, INK, 1.0);
    } else {
        boxy(layer, at + Vec2::new(0.0, 0.0) * scale, Vec2::new(16.0, 6.0) * scale, 2.0 * scale, 0xF6E27A);
        one_coin(layer, at + Vec2::new(-5.0, 1.0) * scale, scale * 0.55, 0.7);
        one_coin(layer, at + Vec2::new(5.0, 0.0) * scale, scale * 0.55, 0.7);
        spark(layer, at + Vec2::new(-12.0, -18.0) * scale, 3.4 * scale);
        spark(layer, at + Vec2::new(13.0, -20.0) * scale, 3.0 * scale);
        spark(layer, at + Vec2::new(1.0, -26.0) * scale, 2.6 * scale);
    }
}

pub fn chest_ready(layer: &mut Layer, at: Vec2, scale: f32, open: f32, pulls: u32) {
    chest(layer, at, scale, open);
    if pulls > 1 {
        badge(layer, at + Vec2::new(26.0, -10.0) * scale, scale, pulls);
    }
}

fn badge(layer: &mut Layer, at: Vec2, scale: f32, pulls: u32) {
    let text = format!("X{}", pulls.min(99));
    boxy(layer, at, Vec2::new(12.0, 8.0) * scale, 5.0 * scale, INK);
    boxy(layer, at, Vec2::new(10.4, 6.4) * scale, 4.2 * scale, 0xF4B6C2);
    letters(layer, at + Vec2::new(0.0, -3.2) * scale, scale * 0.78, &text, true);
}

pub fn gift(layer: &mut Layer, at: Vec2, scale: f32, item: Item, fresh: bool) {
    let hex = item.rarity().hex();
    boxy(layer, at, Vec2::new(28.0, 24.0) * scale, 8.0 * scale, INK);
    boxy(layer, at, Vec2::new(26.0, 22.0) * scale, 7.0 * scale, hex);
    boxy(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(22.0, 14.0) * scale, 4.0 * scale, CREAM);
    let name = item.name();
    let (top, bottom) = split_name(name);
    letters(layer, at + Vec2::new(0.0, -1.0) * scale, scale * 0.72, top, true);
    if !bottom.is_empty() {
        letters(layer, at + Vec2::new(0.0, 7.0) * scale, scale * 0.72, bottom, true);
    }
    if !fresh {
        let refund = format!("+{}", gacha::refund_for(1));
        letters(layer, at + Vec2::new(0.0, 16.0) * scale, scale * 0.7, &refund, true);
    }
}

pub fn counter(layer: &mut Layer, at: Vec2, scale: f32, coins: u32) {
    let text = coins.to_string();
    let wide = 18.0 + text.len() as f32 * 7.4;
    boxy(layer, at, Vec2::new(wide, 11.0) * scale, 8.0 * scale, INK);
    boxy(layer, at, Vec2::new(wide - 1.6, 9.4) * scale, 7.0 * scale, CREAM);
    one_coin(layer, at + Vec2::new(-wide + 11.0, 0.0) * scale, scale * 0.72, 0.78);
    digits(layer, at + Vec2::new(-wide + 20.0, -5.2) * scale, scale * 1.05, &text);
}

fn digits(layer: &mut Layer, at: Vec2, scale: f32, text: &str) {
    let mut x = at.x;
    for ch in text.chars().take(6) {
        glyph(layer, Vec2::new(x, at.y), scale, ch, true);
        x += 7.0 * scale;
    }
}

fn letters(layer: &mut Layer, at: Vec2, scale: f32, text: &str, centre: bool) {
    let width = text.chars().count() as f32 * 5.4 * scale;
    let mut x = if centre { at.x - width * 0.5 } else { at.x };
    for ch in text.chars().take(12) {
        glyph(layer, Vec2::new(x, at.y), scale, ch, false);
        x += 5.4 * scale;
    }
}

fn split_name(name: &str) -> (&str, &str) {
    if name.len() <= 10 {
        return (name, "");
    }
    name.rsplit_once(' ').map_or((name, ""), |(a, b)| (a, b))
}

fn glyph(layer: &mut Layer, at: Vec2, scale: f32, ch: char, outlined: bool) {
    let bits = bits(ch);
    let paint = |layer: &mut Layer, colour: u32, grow: f32| {
        for (row, bits) in bits.iter().enumerate() {
            for col in 0..3 {
                if bits & (1 << (2 - col)) != 0 {
                    layer.disc(
                        at + Vec2::new(col as f32 * 1.7, row as f32 * 1.7) * scale,
                        (0.85 + grow) * scale,
                        colour,
                        1.0,
                    );
                }
            }
        }
    };
    if outlined {
        paint(layer, INK, 0.45);
    }
    paint(layer, INK, 0.0);
}

fn bits(ch: char) -> [u8; 5] {
    match ch.to_ascii_uppercase() {
        '0' => [2, 5, 5, 5, 2],
        '1' => [2, 6, 2, 2, 7],
        '2' => [6, 1, 2, 4, 7],
        '3' => [6, 1, 2, 1, 6],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 6, 1, 6],
        '6' => [3, 4, 6, 5, 2],
        '7' => [7, 1, 2, 2, 2],
        '8' => [2, 5, 2, 5, 2],
        '9' => [2, 5, 3, 1, 6],
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [5, 7, 7, 7, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 7, 3],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '+' => [0, 2, 7, 2, 0],
        ' ' => [0, 0, 0, 0, 0],
        _ => [2, 0, 2, 0, 2],
    }
}

fn spark(layer: &mut Layer, at: Vec2, size: f32) {
    layer.disc(at, size * 0.45, CREAM, 1.0);
    layer.oval(at, Vec2::new(size, size * 0.28), GOLD, 1.0);
    layer.oval(at, Vec2::new(size * 0.28, size), GOLD, 1.0);
}

fn diamond(layer: &mut Layer, at: Vec2, radius: f32, hex: u32, alpha: f32) {
    let colour = rgb(hex);
    let r = radius.max(1.0);
    let x0 = (at.x - r - 1.0).floor().max(0.0) as usize;
    let y0 = (at.y - r - 1.0).floor().max(0.0) as usize;
    let x1 = ((at.x + r + 1.0).ceil() as usize).min(layer.width);
    let y1 = ((at.y + r + 1.0).ceil() as usize).min(layer.height);
    for y in y0..y1 {
        for x in x0..x1 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - at;
            let d = p.x.abs() / r + p.y.abs() / (r * 1.15);
            let cover = ((1.0 - d) * r * 0.7 + 0.4).clamp(0.0, 1.0) * alpha;
            if cover <= 0.0 {
                continue;
            }
            let i = y * layer.width + x;
            layer.pixels[i] = over(layer.pixels[i], colour, cover);
        }
    }
}

fn boxy(layer: &mut Layer, at: Vec2, half: Vec2, radius: f32, hex: u32) {
    let colour = rgb(hex);
    let r = radius.min(half.x).min(half.y).max(0.8);
    let x0 = (at.x - half.x - 1.0).floor().max(0.0) as usize;
    let y0 = (at.y - half.y - 1.0).floor().max(0.0) as usize;
    let x1 = ((at.x + half.x + 1.0).ceil() as usize).min(layer.width);
    let y1 = ((at.y + half.y + 1.0).ceil() as usize).min(layer.height);
    for y in y0..y1 {
        for x in x0..x1 {
            let p = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - at).abs();
            let q = p - half + Vec2::splat(r);
            let outside = Vec2::new(q.x.max(0.0), q.y.max(0.0)).length();
            let inside = q.x.max(q.y).min(0.0);
            let d = outside + inside - r;
            let cover = (0.6 - d).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let i = y * layer.width + x;
            layer.pixels[i] = over(layer.pixels[i], colour, cover);
        }
    }
}

fn over(under: u32, colour: glam::Vec3, alpha: f32) -> u32 {
    let [br, bg, bb, ba] = under.to_le_bytes();
    let ua = ba as f32 / 255.0;
    let out_a = alpha + ua * (1.0 - alpha);
    if out_a <= 0.0 {
        return 0;
    }
    let mix = |src: f32, dst: u8| {
        let d = dst as f32 / 255.0;
        ((src * alpha + d * (1.0 - alpha)) * 255.0).clamp(0.0, 255.0) as u8
    };
    let r = mix(colour.x, br);
    let g = mix(colour.y, bg);
    let b = mix(colour.z, bb);
    let a = (out_a * 255.0) as u8;
    u32::from_le_bytes([r, g, b, a])
}

pub fn bob(age: f32) -> f32 {
    (age * 2.2).sin() * 2.4
}

pub fn near(a: (f64, f64), b: (f64, f64), reach: f32) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) < f64::from(reach)
}

pub fn counter_half(coins: u32) -> f32 {
    18.0 + coins.to_string().len() as f32 * 7.4
}

pub fn chest_spot(home: Option<(f64, f64)>, pet: (f64, f64), scale: f32) -> (f64, f64) {
    let gap = 10.0 * scale;
    let at = home.map_or((pet.0 + 70.0, pet.1 + 10.0), |h| {
        (h.0 + f64::from(crate::homes::half_wide(scale) + gap + 26.0), h.1 + 8.0)
    });
    (at.0.floor(), at.1.floor())
}

pub fn beside_home(home: Option<(f64, f64)>, pet: (f64, f64), scale: f32) -> (f64, f64) {
    let chest = chest_spot(home, pet, scale);
    (chest.0, (chest.1 + 36.0).floor())
}

pub fn bowl_spot(food: Option<(f64, f64)>, home: Option<(f64, f64)>, pet: (f64, f64)) -> (f64, f64) {
    food.or(home.map(|h| (h.0 - 48.0, h.1 + 22.0))).unwrap_or((pet.0 - 40.0, pet.1 + 24.0))
}

pub fn find_spot(pet: (f64, f64), seed: u32) -> (f64, f64) {
    let mut n = seed | 1;
    n = n.wrapping_mul(1664525).wrapping_add(1013904223);
    let ang = (n % 628) as f32 / 100.0;
    n = n.wrapping_mul(1664525).wrapping_add(1013904223);
    let dist = 48.0 + (n % 36) as f32;
    ((pet.0 + f64::from(ang.cos() * dist)).floor(), (pet.1 + f64::from(ang.sin() * dist * 0.55)).floor())
}

pub fn gift_reach() -> f32 {
    34.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gacha::{self, Find};

    #[test]
    fn coins_chest_and_counter_paint_visible_pixels() {
        let mut layer = Layer::new(280, 180);
        coin(&mut layer, Vec2::new(30.0, 40.0), 1.0, Find::Coin, 0.0);
        coin(&mut layer, Vec2::new(70.0, 40.0), 1.0, Find::Pile, 0.0);
        coin(&mut layer, Vec2::new(110.0, 40.0), 1.0, Find::Gem, 0.0);
        pile(&mut layer, Vec2::new(160.0, 50.0), 1.0, 5);
        chest(&mut layer, Vec2::new(50.0, 120.0), 1.0, 0.0);
        chest(&mut layer, Vec2::new(120.0, 120.0), 1.0, 1.0);
        counter(&mut layer, Vec2::new(220.0, 120.0), 1.0, 42);
        let item = gacha::catalog()[0];
        gift(&mut layer, Vec2::new(220.0, 50.0), 1.0, item, false);
        let home = (200.0, 200.0);
        let scale = 1.6;
        let chest_at = chest_spot(Some(home), (0.0, 0.0), scale);
        let counter_at = beside_home(Some(home), (0.0, 0.0), scale);
        let edge = home.0 + f64::from(crate::homes::half_wide(scale));
        assert!(chest_at.0 - 26.0 > edge);
        assert_eq!(counter_at.0, chest_at.0);
        assert!(counter_at.1 > chest_at.1 + 16.0);
        assert!(find_spot((10.0, 20.0), 3).0.is_finite());
        assert!(chest_spot(None, (10.0, 20.0), 1.0).0.is_finite());
        assert!(bowl_spot(None, None, (10.0, 20.0)).1.is_finite());
        assert!(layer.pixels.iter().filter(|p| **p >> 24 > 20).count() > 400);
        let ink = layer.pixels.iter().filter(|p| {
            let [r, g, b, a] = p.to_le_bytes();
            a > 200 && r < 90 && g < 80 && b < 110
        });
        assert!(ink.count() > 40);
    }
}
