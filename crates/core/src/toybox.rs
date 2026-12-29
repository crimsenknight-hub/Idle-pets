use crate::yard::Layer;
use glam::Vec2;

pub const STYLES: usize = 5;
pub const NAMES: [&str; STYLES] = ["Treasure", "Basket", "Toy bin", "Kitty", "Gift"];

const INK: u32 = 0x3A2742;
const CREAM: u32 = 0xFFF6EA;
const GOLD: u32 = 0xF0D36A;
const BLUSH: u32 = 0xF4B6C2;
const STAR: u32 = 0xF6E27A;

pub fn clamp_style(style: u8) -> u8 {
    style.min(STYLES as u8 - 1)
}

pub fn default_colour(style: u8) -> u32 {
    match clamp_style(style) {
        1 => 0xE8C48A,
        2 => 0xA9D4F5,
        3 => 0xF0C4A8,
        4 => 0xCDB4F0,
        _ => 0xE8A0B4,
    }
}

pub fn paint(layer: &mut Layer, at: Vec2, scale: f32, style: u8, colour: u32) {
    let style = clamp_style(style);
    let dye = Dye::new(style, colour);
    match style {
        1 => basket(layer, at, scale, dye),
        2 => toy_bin(layer, at, scale, dye),
        3 => kitty(layer, at, scale, dye),
        4 => gift(layer, at, scale, dye),
        _ => treasure(layer, at, scale, dye),
    }
}

#[derive(Clone, Copy)]
struct Dye {
    body: u32,
    dark: u32,
    light: u32,
    trim: u32,
    lining: u32,
}

impl Dye {
    fn new(style: u8, colour: u32) -> Dye {
        let picked = colour & 0x00FF_FFFF;
        let plain = picked == 0 || picked == default_colour(style);
        let body = if plain { default_colour(style) } else { picked };
        Dye {
            body,
            dark: shade(body, 0.72),
            light: mix(body, CREAM, 0.42),
            trim: if plain { GOLD } else { mix(body, CREAM, 0.55) },
            lining: CREAM,
        }
    }
}

fn treasure(layer: &mut Layer, at: Vec2, scale: f32, dye: Dye) {
    shadow(layer, at, scale, 30.0, 8.0);
    ink_slab(layer, at + Vec2::new(0.0, -18.4) * scale, Vec2::new(23.0, 10.4) * scale, 6.0 * scale, dye.body);
    fill_slab(
        layer,
        at + Vec2::new(0.0, -18.0) * scale,
        Vec2::new(20.2, 8.2) * scale,
        5.0 * scale,
        dye.light,
    );
    fill_slab(
        layer,
        at + Vec2::new(0.0, -17.4) * scale,
        Vec2::new(15.4, 5.2) * scale,
        3.2 * scale,
        dye.lining,
    );
    fill_slab(layer, at + Vec2::new(0.0, -11.6) * scale, Vec2::new(21.6, 1.8) * scale, 1.0 * scale, dye.trim);
    fill_disc(layer, at + Vec2::new(-17.4, -22.4) * scale, 2.2 * scale, dye.trim);
    fill_disc(layer, at + Vec2::new(17.4, -22.4) * scale, 2.2 * scale, dye.trim);
    ink_slab(layer, at + Vec2::new(0.0, 5.4) * scale, Vec2::new(27.0, 15.2) * scale, 5.4 * scale, dye.body);
    fill_slab(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(23.6, 11.4) * scale, 4.0 * scale, dye.dark);
    fill_slab(layer, at + Vec2::new(0.0, 3.6) * scale, Vec2::new(23.6, 10.6) * scale, 3.8 * scale, dye.body);
    fill_slab(layer, at + Vec2::new(-8.0, 1.4) * scale, Vec2::new(6.0, 7.0) * scale, 2.6 * scale, dye.light);
    fill_slab(layer, at + Vec2::new(0.0, -8.0) * scale, Vec2::new(25.4, 3.0) * scale, 2.0 * scale, dye.light);
    fill_slab(layer, at + Vec2::new(0.0, 1.6) * scale, Vec2::new(24.4, 1.8) * scale, 1.0 * scale, dye.trim);
    fill_slab(layer, at + Vec2::new(-21.2, 5.4) * scale, Vec2::new(2.6, 12.4) * scale, 1.4 * scale, dye.trim);
    fill_slab(layer, at + Vec2::new(21.2, 5.4) * scale, Vec2::new(2.6, 12.4) * scale, 1.4 * scale, dye.trim);
    fill_disc(layer, at + Vec2::new(-21.2, -6.2) * scale, 3.1 * scale, dye.trim);
    fill_disc(layer, at + Vec2::new(21.2, -6.2) * scale, 3.1 * scale, dye.trim);
    fill_disc(layer, at + Vec2::new(-21.2, 16.4) * scale, 3.1 * scale, dye.trim);
    fill_disc(layer, at + Vec2::new(21.2, 16.4) * scale, 3.1 * scale, dye.trim);
    paw(layer, at + Vec2::new(0.0, 8.0) * scale, scale, dye.trim, shade(dye.trim, 0.78));
}

fn basket(layer: &mut Layer, at: Vec2, scale: f32, dye: Dye) {
    shadow(layer, at, scale, 30.0, 8.0);
    handle(layer, at + Vec2::new(-22.0, -8.0) * scale, scale, dye);
    handle(layer, at + Vec2::new(22.0, -8.0) * scale, scale, dye);
    ink_oval(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(28.0, 16.5) * scale, dye.body);
    fill_oval(layer, at + Vec2::new(0.0, 5.4) * scale, Vec2::new(24.5, 13.4) * scale, dye.dark);
    fill_oval(layer, at + Vec2::new(0.0, 3.2) * scale, Vec2::new(24.5, 13.0) * scale, dye.body);
    weave(layer, at + Vec2::new(0.0, 4.0) * scale, scale, dye);
    ink_oval(layer, at + Vec2::new(0.0, -8.4) * scale, Vec2::new(27.0, 6.4) * scale, dye.light);
    fill_oval(layer, at + Vec2::new(0.0, -8.0) * scale, Vec2::new(22.0, 4.2) * scale, dye.lining);
    fill_oval(layer, at + Vec2::new(0.0, -6.6) * scale, Vec2::new(18.0, 2.4) * scale, dye.dark);
    fill_disc(layer, at + Vec2::new(-9.0, 11.2) * scale, 2.1 * scale, BLUSH);
    fill_disc(layer, at + Vec2::new(9.0, 11.2) * scale, 2.1 * scale, BLUSH);
    fill_oval(layer, at + Vec2::new(0.0, 12.4) * scale, Vec2::new(3.4, 2.0) * scale, BLUSH);
}

fn toy_bin(layer: &mut Layer, at: Vec2, scale: f32, dye: Dye) {
    shadow(layer, at, scale, 30.0, 8.0);
    ink_slab(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(27.0, 17.0) * scale, 8.0 * scale, dye.body);
    fill_slab(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(23.5, 13.0) * scale, 6.4 * scale, dye.dark);
    fill_slab(layer, at + Vec2::new(0.0, 3.0) * scale, Vec2::new(23.5, 12.4) * scale, 6.2 * scale, dye.body);
    fill_slab(layer, at + Vec2::new(-8.0, 1.0) * scale, Vec2::new(6.0, 8.0) * scale, 3.0 * scale, dye.light);
    ink_slab(layer, at + Vec2::new(0.0, -9.2) * scale, Vec2::new(28.0, 5.4) * scale, 4.4 * scale, dye.light);
    fill_slab(
        layer,
        at + Vec2::new(0.0, -8.6) * scale,
        Vec2::new(22.0, 3.0) * scale,
        2.2 * scale,
        dye.lining,
    );
    star(layer, at + Vec2::new(-12.0, 6.2) * scale, 4.6 * scale, STAR);
    star(layer, at + Vec2::new(12.0, 8.0) * scale, 3.8 * scale, BLUSH);
    star(layer, at + Vec2::new(0.0, 12.4) * scale, 3.2 * scale, STAR);
    star(layer, at + Vec2::new(-18.4, -9.0) * scale, 2.4 * scale, BLUSH);
    star(layer, at + Vec2::new(18.4, -9.0) * scale, 2.4 * scale, STAR);
}

fn kitty(layer: &mut Layer, at: Vec2, scale: f32, dye: Dye) {
    shadow(layer, at, scale, 30.0, 8.0);
    ear(layer, at + Vec2::new(-16.0, -16.0) * scale, scale, dye, -1.0);
    ear(layer, at + Vec2::new(16.0, -16.0) * scale, scale, dye, 1.0);
    ink_oval(layer, at + Vec2::new(0.0, 3.0) * scale, Vec2::new(27.0, 17.5) * scale, dye.body);
    fill_oval(layer, at + Vec2::new(0.0, 4.6) * scale, Vec2::new(23.6, 14.4) * scale, dye.dark);
    fill_oval(layer, at + Vec2::new(0.0, 2.2) * scale, Vec2::new(23.6, 14.0) * scale, dye.body);
    fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(14.0, 8.0) * scale, dye.light);
    ink_oval(layer, at + Vec2::new(0.0, -8.2) * scale, Vec2::new(24.0, 5.6) * scale, dye.light);
    fill_oval(layer, at + Vec2::new(0.0, -7.8) * scale, Vec2::new(18.5, 3.4) * scale, dye.lining);
    fill_disc(layer, at + Vec2::new(-7.2, 4.4) * scale, 2.1 * scale, INK);
    fill_disc(layer, at + Vec2::new(7.2, 4.4) * scale, 2.1 * scale, INK);
    fill_oval(layer, at + Vec2::new(0.0, 8.2) * scale, Vec2::new(2.2, 1.6) * scale, BLUSH);
    fill_disc(layer, at + Vec2::new(-11.0, 8.0) * scale, 2.4 * scale, BLUSH);
    fill_disc(layer, at + Vec2::new(11.0, 8.0) * scale, 2.4 * scale, BLUSH);
    whisker(layer, at + Vec2::new(-16.5, 7.4) * scale, scale, -1.0);
    whisker(layer, at + Vec2::new(16.5, 7.4) * scale, scale, 1.0);
}

fn gift(layer: &mut Layer, at: Vec2, scale: f32, dye: Dye) {
    shadow(layer, at, scale, 30.0, 8.0);
    bow(layer, at + Vec2::new(0.0, -16.4) * scale, scale, dye);
    ink_slab(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(26.0, 16.5) * scale, 5.0 * scale, dye.body);
    fill_slab(layer, at + Vec2::new(0.0, 5.6) * scale, Vec2::new(22.6, 13.2) * scale, 3.6 * scale, dye.dark);
    fill_slab(layer, at + Vec2::new(0.0, 3.0) * scale, Vec2::new(22.6, 12.6) * scale, 3.4 * scale, dye.body);
    fill_slab(layer, at + Vec2::new(-7.0, 1.0) * scale, Vec2::new(5.4, 8.0) * scale, 2.4 * scale, dye.light);
    fill_slab(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(3.2, 15.4) * scale, 1.2 * scale, dye.trim);
    fill_slab(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(24.4, 3.0) * scale, 1.2 * scale, dye.trim);
    ink_slab(layer, at + Vec2::new(0.0, -8.8) * scale, Vec2::new(27.0, 4.4) * scale, 3.0 * scale, dye.light);
    fill_slab(layer, at + Vec2::new(0.0, -8.4) * scale, Vec2::new(24.4, 2.6) * scale, 2.0 * scale, dye.body);
    fill_slab(layer, at + Vec2::new(0.0, -8.4) * scale, Vec2::new(3.2, 3.2) * scale, 1.2 * scale, dye.trim);
}

fn handle(layer: &mut Layer, at: Vec2, scale: f32, dye: Dye) {
    ink_oval(layer, at, Vec2::new(5.4, 8.0) * scale, dye.dark);
    fill_oval(layer, at, Vec2::new(3.0, 5.2) * scale, dye.lining);
}

fn weave(layer: &mut Layer, at: Vec2, scale: f32, dye: Dye) {
    for i in 0..5 {
        let y = (i as f32 - 1.6) * 4.4;
        fill_oval(layer, at + Vec2::new(0.0, y) * scale, Vec2::new(22.0, 1.35) * scale, dye.dark);
    }
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 6.2;
        fill_slab(
            layer,
            at + Vec2::new(x, 1.0) * scale,
            Vec2::new(1.25, 10.5) * scale,
            0.8 * scale,
            dye.light,
        );
        fill_disc(layer, at + Vec2::new(x, -2.4) * scale, 1.15 * scale, dye.dark);
        fill_disc(layer, at + Vec2::new(x, 4.6) * scale, 1.15 * scale, dye.dark);
    }
}

fn ear(layer: &mut Layer, at: Vec2, scale: f32, dye: Dye, side: f32) {
    ink_oval(layer, at + Vec2::new(side * 0.6, -1.0) * scale, Vec2::new(6.6, 8.8) * scale, dye.body);
    fill_oval(layer, at + Vec2::new(side * 0.8, 0.6) * scale, Vec2::new(3.6, 5.0) * scale, BLUSH);
}

fn whisker(layer: &mut Layer, at: Vec2, scale: f32, side: f32) {
    fill_oval(layer, at, Vec2::new(6.4, 0.7) * scale, INK);
    fill_oval(layer, at + Vec2::new(side * 0.4, 2.4) * scale, Vec2::new(5.6, 0.7) * scale, INK);
}

fn bow(layer: &mut Layer, at: Vec2, scale: f32, dye: Dye) {
    ink_oval(layer, at + Vec2::new(-8.2, 0.2) * scale, Vec2::new(8.0, 5.4) * scale, dye.trim);
    ink_oval(layer, at + Vec2::new(8.2, 0.2) * scale, Vec2::new(8.0, 5.4) * scale, dye.trim);
    fill_oval(
        layer,
        at + Vec2::new(-7.6, 0.2) * scale,
        Vec2::new(5.0, 3.0) * scale,
        mix(dye.trim, CREAM, 0.35),
    );
    fill_oval(
        layer,
        at + Vec2::new(7.6, 0.2) * scale,
        Vec2::new(5.0, 3.0) * scale,
        mix(dye.trim, CREAM, 0.35),
    );
    ink_disc(layer, at, 3.6 * scale, dye.trim);
}

fn paw(layer: &mut Layer, at: Vec2, scale: f32, pad: u32, toe: u32) {
    ink_oval(layer, at + Vec2::new(0.0, 1.8) * scale, Vec2::new(5.8, 4.4) * scale, pad);
    ink_disc(layer, at + Vec2::new(-5.0, -3.4) * scale, 2.15 * scale, pad);
    ink_disc(layer, at + Vec2::new(0.0, -4.8) * scale, 2.25 * scale, pad);
    ink_disc(layer, at + Vec2::new(5.0, -3.4) * scale, 2.15 * scale, pad);
    fill_oval(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(3.0, 2.2) * scale, toe);
}

fn star(layer: &mut Layer, at: Vec2, size: f32, hex: u32) {
    layer.disc(at, size * 0.42 + 1.5, INK, 1.0);
    fill_oval(layer, at, Vec2::new(size, size * 0.32), hex);
    fill_oval(layer, at, Vec2::new(size * 0.32, size), hex);
    fill_disc(layer, at, size * 0.36, mix(hex, CREAM, 0.4));
}

fn shadow(layer: &mut Layer, at: Vec2, scale: f32, rx: f32, ry: f32) {
    layer.oval(at + Vec2::new(0.0, 16.0) * scale, Vec2::new(rx, ry) * scale, 0xC4A888, 0.38);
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
    layer.slab(at, half + Vec2::splat(2.2), radius + 1.4, INK, 1.0);
    layer.slab(at, half, radius, hex, 1.0);
}

fn fill_slab(layer: &mut Layer, at: Vec2, half: Vec2, radius: f32, hex: u32) {
    layer.slab(at, half, radius, hex, 1.0);
}

fn shade(hex: u32, amount: f32) -> u32 {
    mix(hex, 0x3A2742, 1.0 - amount)
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| {
        let left = ((a >> shift) & 255) as f32;
        let right = ((b >> shift) & 255) as f32;
        (left + (right - left) * t).round() as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn painted(style: u8, colour: u32) -> Vec<u32> {
        let mut layer = Layer::new(120, 90);
        paint(&mut layer, Vec2::new(60.0, 48.0), 1.0, style, colour);
        layer.pixels
    }

    fn visible(pixels: &[u32]) -> usize {
        pixels.iter().filter(|p| **p >> 24 > 20).count()
    }

    #[test]
    fn every_toy_box_style_paints_and_looks_different() {
        let mut seen = Vec::new();
        for style in 0..STYLES as u8 {
            let pixels = painted(style, 0);
            assert!(visible(&pixels) > 400, "style {style}");
            assert!(seen.iter().all(|other| other != &pixels), "style {style} matches another");
            seen.push(pixels);
            assert_eq!(NAMES.len(), STYLES);
        }
    }

    #[test]
    fn a_custom_colour_recolours_every_style_and_zero_keeps_the_default() {
        for style in 0..STYLES as u8 {
            let plain = painted(style, 0);
            let again = painted(style, 0);
            let dyed = painted(style, 0x7EC8E8);
            assert_eq!(plain, again);
            assert_ne!(plain, dyed, "style {style}");
            assert_eq!(painted(style, default_colour(style)), plain);
        }
    }

    #[test]
    fn unknown_styles_clamp_to_the_last_look() {
        assert_eq!(clamp_style(9), STYLES as u8 - 1);
        assert_eq!(painted(9, 0), painted(STYLES as u8 - 1, 0));
    }
}
