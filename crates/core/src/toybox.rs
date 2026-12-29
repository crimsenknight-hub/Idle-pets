use crate::anatomy::rgb;
use crate::yard::Layer;
use glam::Vec2;

pub const STYLES: u8 = 5;
pub const NAMES: [&str; 5] = ["Treasure", "Basket", "Toy bin", "Kitty", "Gift"];

const INK: u32 = 0x3A2742;
const CREAM: u32 = 0xFFF6EA;
const BLUSH: u32 = 0xF4B6C2;
const STAR: u32 = 0xF6E27A;

pub fn paint(layer: &mut Layer, at: Vec2, scale: f32, style: u8, colour: u32) {
    match style.min(STYLES - 1) {
        1 => basket(layer, at, scale, colour),
        2 => bin(layer, at, scale, colour),
        3 => kitty(layer, at, scale, colour),
        4 => gift(layer, at, scale, colour),
        _ => treasure(layer, at, scale, colour),
    }
}

pub fn default_colour(style: u8) -> u32 {
    match style.min(STYLES - 1) {
        1 => 0xE8C078,
        2 => 0xCDB4F0,
        3 => 0xF0B4A6,
        4 => 0xF2A0B0,
        _ => 0xE39A8C,
    }
}

fn treasure(layer: &mut Layer, at: Vec2, scale: f32, colour: u32) {
    let wood = dye(0xE39A8C, colour);
    let dark = dye(0xC97A6C, colour);
    let lid = dye(0xF0B4A6, colour);
    let metal = 0xF0D36A;
    shadow(layer, at, scale, 30.0, 8.0);
    ink_slab(layer, at + Vec2::new(0.0, -21.0) * scale, Vec2::new(26.0, 9.0) * scale, 6.5 * scale, lid);
    fill_slab(
        layer,
        at + Vec2::new(0.0, -19.4) * scale,
        Vec2::new(21.5, 5.6) * scale,
        4.2 * scale,
        dye(0xFFE6DC, colour),
    );
    fill_disc(layer, at + Vec2::new(-18.0, -21.0) * scale, 3.4 * scale, metal);
    fill_disc(layer, at + Vec2::new(18.0, -21.0) * scale, 3.4 * scale, metal);
    ink_slab(layer, at + Vec2::new(0.0, 5.5) * scale, Vec2::new(28.0, 16.0) * scale, 5.5 * scale, wood);
    fill_oval(layer, at + Vec2::new(0.0, -8.2) * scale, Vec2::new(22.5, 7.2) * scale, 0x5A3A48);
    fill_oval(layer, at + Vec2::new(0.0, -7.0) * scale, Vec2::new(18.0, 4.8) * scale, 0x7A5460);
    fill_disc(layer, at + Vec2::new(-23.0, -6.0) * scale, 3.6 * scale, metal);
    fill_disc(layer, at + Vec2::new(23.0, -6.0) * scale, 3.6 * scale, metal);
    fill_disc(layer, at + Vec2::new(-23.0, 16.0) * scale, 3.6 * scale, metal);
    fill_disc(layer, at + Vec2::new(23.0, 16.0) * scale, 3.6 * scale, metal);
    fill_slab(layer, at + Vec2::new(0.0, 1.0) * scale, Vec2::new(26.0, 2.2) * scale, 1.1 * scale, dark);
    skull(layer, at + Vec2::new(0.0, 10.0) * scale, scale);
    fill_disc(layer, at + Vec2::new(-16.0, 20.2) * scale, 3.0 * scale, dark);
    fill_disc(layer, at + Vec2::new(16.0, 20.2) * scale, 3.0 * scale, dark);
}

fn basket(layer: &mut Layer, at: Vec2, scale: f32, colour: u32) {
    let wicker = dye(0xE8C078, colour);
    let dark = dye(0xC49258, colour);
    let light = dye(0xF3D9A0, colour);
    shadow(layer, at, scale, 30.0, 8.0);
    handle(layer, at + Vec2::new(0.0, -10.0) * scale, scale, dark);
    ink_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(28.0, 16.0) * scale, wicker);
    fill_oval(layer, at + Vec2::new(0.0, -6.5) * scale, Vec2::new(22.0, 7.5) * scale, CREAM);
    fill_oval(layer, at + Vec2::new(0.0, -5.0) * scale, Vec2::new(16.0, 4.6) * scale, 0xFFF1D8);
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 7.2;
        fill_oval(layer, at + Vec2::new(x, 6.0) * scale, Vec2::new(1.5, 12.0) * scale, dark);
    }
    for y in [0.0, 6.5, 13.0] {
        fill_oval(layer, at + Vec2::new(0.0, y) * scale, Vec2::new(24.0, 1.5) * scale, light);
    }
    ink_oval(layer, at + Vec2::new(0.0, -8.0) * scale, Vec2::new(26.0, 6.0) * scale, light);
    fill_oval(layer, at + Vec2::new(0.0, -8.0) * scale, Vec2::new(20.0, 3.6) * scale, CREAM);
}

fn bin(layer: &mut Layer, at: Vec2, scale: f32, colour: u32) {
    let body = dye(0xCDB4F0, colour);
    let dark = dye(0xB094DC, colour);
    let light = dye(0xE6D8FA, colour);
    shadow(layer, at, scale, 30.0, 8.0);
    ink_slab(layer, at + Vec2::new(0.0, 5.0) * scale, Vec2::new(28.0, 16.5) * scale, 8.0 * scale, body);
    fill_slab(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(24.0, 11.0) * scale, 6.0 * scale, light);
    fill_oval(layer, at + Vec2::new(0.0, -8.0) * scale, Vec2::new(22.0, 7.0) * scale, CREAM);
    ink_slab(layer, at + Vec2::new(0.0, -9.0) * scale, Vec2::new(27.0, 4.4) * scale, 3.4 * scale, dark);
    fill_slab(layer, at + Vec2::new(0.0, -9.4) * scale, Vec2::new(23.0, 2.4) * scale, 2.0 * scale, light);
    star(layer, at + Vec2::new(-12.0, 6.0) * scale, 5.2 * scale, STAR);
    star(layer, at + Vec2::new(12.0, 8.0) * scale, 4.4 * scale, STAR);
    star(layer, at + Vec2::new(0.0, 12.0) * scale, 3.6 * scale, 0xFFE9A0);
    fill_disc(layer, at + Vec2::new(-18.0, 20.0) * scale, 3.0 * scale, dark);
    fill_disc(layer, at + Vec2::new(18.0, 20.0) * scale, 3.0 * scale, dark);
}

fn kitty(layer: &mut Layer, at: Vec2, scale: f32, colour: u32) {
    let fur = dye(0xF0B4A6, colour);
    let dark = dye(0xD4897C, colour);
    let light = dye(0xFFE6DC, colour);
    shadow(layer, at, scale, 30.0, 8.0);
    ear(layer, at + Vec2::new(-16.0, -16.0) * scale, scale, -1.0, fur);
    ear(layer, at + Vec2::new(16.0, -16.0) * scale, scale, 1.0, fur);
    ink_oval(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(28.0, 17.0) * scale, fur);
    fill_oval(layer, at + Vec2::new(0.0, -6.0) * scale, Vec2::new(21.0, 8.0) * scale, CREAM);
    fill_oval(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(18.0, 10.0) * scale, light);
    fill_disc(layer, at + Vec2::new(-8.0, 5.0) * scale, 2.1 * scale, INK);
    fill_disc(layer, at + Vec2::new(8.0, 5.0) * scale, 2.1 * scale, INK);
    fill_oval(layer, at + Vec2::new(0.0, 9.2) * scale, Vec2::new(2.4, 1.8) * scale, BLUSH);
    fill_oval(layer, at + Vec2::new(-13.0, 9.0) * scale, Vec2::new(3.4, 2.0) * scale, BLUSH);
    fill_oval(layer, at + Vec2::new(13.0, 9.0) * scale, Vec2::new(3.4, 2.0) * scale, BLUSH);
    whisker(layer, at + Vec2::new(-18.0, 8.2) * scale, scale, -1.0);
    whisker(layer, at + Vec2::new(18.0, 8.2) * scale, scale, 1.0);
    ink_oval(layer, at + Vec2::new(0.0, -8.5) * scale, Vec2::new(24.0, 5.2) * scale, dark);
    fill_oval(layer, at + Vec2::new(0.0, -8.5) * scale, Vec2::new(18.0, 3.0) * scale, CREAM);
}

fn gift(layer: &mut Layer, at: Vec2, scale: f32, colour: u32) {
    let wrap = dye(0xF2A0B0, colour);
    let dark = dye(0xD4788C, colour);
    let ribbon = 0xF6E27A;
    shadow(layer, at, scale, 30.0, 8.0);
    bow(layer, at + Vec2::new(0.0, -18.0) * scale, scale, ribbon);
    ink_slab(layer, at + Vec2::new(0.0, 5.0) * scale, Vec2::new(27.0, 16.0) * scale, 5.0 * scale, wrap);
    fill_slab(
        layer,
        at + Vec2::new(0.0, 8.0) * scale,
        Vec2::new(23.0, 11.0) * scale,
        3.6 * scale,
        dye(0xFFD0DA, colour),
    );
    fill_slab(layer, at + Vec2::new(0.0, 5.0) * scale, Vec2::new(3.2, 16.0) * scale, 1.4 * scale, ribbon);
    fill_slab(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(27.0, 3.0) * scale, 1.4 * scale, ribbon);
    ink_slab(layer, at + Vec2::new(0.0, -9.0) * scale, Vec2::new(28.0, 5.0) * scale, 3.4 * scale, dark);
    fill_slab(
        layer,
        at + Vec2::new(0.0, -9.4) * scale,
        Vec2::new(24.0, 2.8) * scale,
        2.2 * scale,
        dye(0xFFD0DA, colour),
    );
    fill_slab(layer, at + Vec2::new(0.0, -9.0) * scale, Vec2::new(3.2, 5.0) * scale, 1.2 * scale, ribbon);
}

fn handle(layer: &mut Layer, at: Vec2, scale: f32, hex: u32) {
    for i in 0..18 {
        let t = i as f32 / 17.0;
        let a = std::f32::consts::PI * (1.0 - t);
        let p = at + Vec2::new(a.cos() * 17.0, -a.sin() * 18.0) * scale;
        layer.disc(p, 3.1 * scale, INK, 1.0);
    }
    for i in 0..18 {
        let t = i as f32 / 17.0;
        let a = std::f32::consts::PI * (1.0 - t);
        let p = at + Vec2::new(a.cos() * 17.0, -a.sin() * 18.0) * scale;
        layer.disc(p, 1.8 * scale, hex, 1.0);
    }
}

fn ear(layer: &mut Layer, at: Vec2, scale: f32, side: f32, hex: u32) {
    let tip = at + Vec2::new(side * 2.0, -10.0) * scale;
    let left = at + Vec2::new(-7.0, 6.0) * scale;
    let right = at + Vec2::new(7.0, 6.0) * scale;
    ink_tri(layer, tip, left, right, hex);
    fill_tri(
        layer,
        tip + Vec2::new(0.0, 4.0) * scale,
        left + Vec2::new(2.4, -1.0) * scale,
        right + Vec2::new(-2.4, -1.0) * scale,
        BLUSH,
    );
}

fn whisker(layer: &mut Layer, at: Vec2, scale: f32, side: f32) {
    for (i, dy) in [-2.4, 0.0, 2.4].into_iter().enumerate() {
        let reach = 8.0 + i as f32;
        fill_oval(
            layer,
            at + Vec2::new(side * reach * 0.5, dy) * scale,
            Vec2::new(reach * 0.5, 0.55) * scale,
            INK,
        );
    }
}

fn bow(layer: &mut Layer, at: Vec2, scale: f32, hex: u32) {
    ink_oval(layer, at + Vec2::new(-8.0, 0.0) * scale, Vec2::new(8.0, 5.4) * scale, hex);
    ink_oval(layer, at + Vec2::new(8.0, 0.0) * scale, Vec2::new(8.0, 5.4) * scale, hex);
    ink_disc(layer, at, 3.4 * scale, dye(0xE8C85A, hex));
}

fn skull(layer: &mut Layer, at: Vec2, scale: f32) {
    ink_disc(layer, at + Vec2::new(0.0, -1.2) * scale, 6.2 * scale, 0xFFF6EA);
    fill_oval(layer, at + Vec2::new(0.0, 4.4) * scale, Vec2::new(3.6, 2.6) * scale, 0xFFF6EA);
    fill_disc(layer, at + Vec2::new(-2.3, -1.6) * scale, 1.7 * scale, INK);
    fill_disc(layer, at + Vec2::new(2.3, -1.6) * scale, 1.7 * scale, INK);
    fill_oval(layer, at + Vec2::new(0.0, 1.2) * scale, Vec2::new(1.3, 1.6) * scale, INK);
    fill_slab(layer, at + Vec2::new(0.0, 4.6) * scale, Vec2::new(2.4, 0.7) * scale, 0.5 * scale, INK);
}

fn star(layer: &mut Layer, at: Vec2, radius: f32, hex: u32) {
    fill_oval(layer, at, Vec2::new(radius, radius * 0.34), hex);
    fill_oval(layer, at, Vec2::new(radius * 0.34, radius), hex);
    fill_disc(layer, at, radius * 0.28, hex);
}

fn shadow(layer: &mut Layer, at: Vec2, scale: f32, rx: f32, ry: f32) {
    layer.oval(at + Vec2::new(0.0, 18.0) * scale, Vec2::new(rx, ry) * scale, 0xC4A888, 0.38);
}

fn dye(base: u32, colour: u32) -> u32 {
    if colour == 0 {
        return base;
    }
    let src = rgb(base);
    let dst = rgb(colour);
    let lift = (src.x + src.y + src.z) / 3.0;
    let mixed = dst * (0.55 + 0.45 * lift) + src * 0.12;
    pack(mixed)
}

fn pack(c: glam::Vec3) -> u32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (b(c.x) << 16) | (b(c.y) << 8) | b(c.z)
}

fn ink_disc(layer: &mut Layer, at: Vec2, radius: f32, hex: u32) {
    layer.disc(at, radius + 2.2, INK, 1.0);
    layer.disc(at, radius, hex, 1.0);
}

fn fill_disc(layer: &mut Layer, at: Vec2, radius: f32, hex: u32) {
    layer.disc(at, radius, hex, 1.0);
}

fn ink_oval(layer: &mut Layer, at: Vec2, radius: Vec2, hex: u32) {
    layer.oval(at, radius + Vec2::splat(2.2), INK, 1.0);
    layer.oval(at, radius, hex, 1.0);
}

fn fill_oval(layer: &mut Layer, at: Vec2, radius: Vec2, hex: u32) {
    layer.oval(at, radius, hex, 1.0);
}

fn ink_slab(layer: &mut Layer, at: Vec2, half: Vec2, radius: f32, hex: u32) {
    layer.slab(at, half + Vec2::splat(2.2), radius + 2.2, INK, 1.0);
    layer.slab(at, half, radius, hex, 1.0);
}

fn fill_slab(layer: &mut Layer, at: Vec2, half: Vec2, radius: f32, hex: u32) {
    layer.slab(at, half, radius, hex, 1.0);
}

fn ink_tri(layer: &mut Layer, a: Vec2, b: Vec2, c: Vec2, hex: u32) {
    let mid = (a + b + c) / 3.0;
    let grow = |p: Vec2| mid + (p - mid) * 1.12;
    fill_tri(layer, grow(a), grow(b), grow(c), INK);
    fill_tri(layer, a, b, c, hex);
}

fn fill_tri(layer: &mut Layer, a: Vec2, b: Vec2, c: Vec2, hex: u32) {
    let colour = rgb(hex);
    let min = a.min(b).min(c);
    let max = a.max(b).max(c);
    let x0 = (min.x - 1.0).floor().max(0.0) as usize;
    let y0 = (min.y - 1.0).floor().max(0.0) as usize;
    let x1 = ((max.x + 1.0).ceil() as usize).min(layer.width);
    let y1 = ((max.y + 1.0).ceil() as usize).min(layer.height);
    let area = edge(a, b, c);
    if area.abs() < 0.001 {
        return;
    }
    for y in y0..y1 {
        for x in x0..x1 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let w0 = edge(b, c, p);
            let w1 = edge(c, a, p);
            let w2 = edge(a, b, p);
            let inside = if area > 0.0 {
                w0 >= -0.4 && w1 >= -0.4 && w2 >= -0.4
            } else {
                w0 <= 0.4 && w1 <= 0.4 && w2 <= 0.4
            };
            if !inside {
                continue;
            }
            let i = y * layer.width + x;
            layer.pixels[i] = over(layer.pixels[i], colour, 1.0);
        }
    }
}

fn edge(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x)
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
    u32::from_le_bytes([mix(colour.x, br), mix(colour.y, bg), mix(colour.z, bb), (out_a * 255.0) as u8])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yard::Toy;

    fn blot(style: u8, colour: u32) -> Layer {
        let mut layer = Layer::new(120, 120);
        paint(&mut layer, Vec2::new(60.0, 64.0), 1.0, style, colour);
        crate::yard::toy(&mut layer, Vec2::new(60.0, 54.0), 1.0, Toy::Ball, 0.85);
        layer
    }

    fn inked(layer: &Layer) -> usize {
        layer.pixels.iter().filter(|p| **p >> 24 > 20).count()
    }

    fn bounds(layer: &Layer) -> (usize, usize, usize, usize) {
        let mut x0 = layer.width;
        let mut y0 = layer.height;
        let mut x1 = 0;
        let mut y1 = 0;
        for y in 0..layer.height {
            for x in 0..layer.width {
                if layer.pixels[y * layer.width + x] >> 24 > 20 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        (x0, y0, x1, y1)
    }

    #[test]
    fn every_toy_box_style_paints_and_keeps_the_old_size() {
        for style in 0..STYLES {
            let layer = blot(style, 0);
            assert!(inked(&layer) > 400, "style {style}");
            let (x0, y0, x1, y1) = bounds(&layer);
            assert!(x1 - x0 < 78, "style {style} width {}", x1 - x0);
            assert!(y1 - y0 < 78, "style {style} height {}", y1 - y0);
            assert!(NAMES[style as usize].len() > 2);
            assert_ne!(default_colour(style), 0);
        }
    }

    #[test]
    fn a_picked_colour_recolours_the_box() {
        let plain = blot(0, 0);
        let dyed = blot(0, 0x7EC8E8);
        assert_ne!(plain.pixels, dyed.pixels);
        let reset = blot(0, 0);
        assert_eq!(plain.pixels, reset.pixels);
    }

    #[test]
    fn styles_look_different_from_each_other() {
        let first = blot(0, 0);
        for style in 1..STYLES {
            assert_ne!(first.pixels, blot(style, 0).pixels, "style {style}");
        }
    }
}
