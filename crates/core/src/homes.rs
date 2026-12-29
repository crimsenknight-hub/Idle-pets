use crate::yard::Layer;
use glam::Vec2;
use std::f32::consts::TAU;

const INK: u32 = 0x3A2742;

pub fn scale_for(pet_px: f32) -> f32 {
    (pet_px / 96.0).clamp(0.5, 2.5)
}

pub fn sleep_ground(style: u8) -> Vec2 {
    match style {
        7 => Vec2::new(0.0, 0.04),
        8 => Vec2::new(0.0, 0.02),
        9 => Vec2::new(0.0, -0.08),
        _ => Vec2::ZERO,
    }
}

pub fn rest_lift(style: u8) -> f32 {
    match style {
        7 => 204.0,
        8 => 16.0,
        6 => 4.0,
        2 => 3.0,
        9 => 2.0,
        3 => 2.0,
        1 => 2.0,
        _ => 0.0,
    }
}

pub fn reach(style: u8, scale: f32) -> f32 {
    let tall = if style == 7 { 230.0 } else { 96.0 };
    tall * scale
}

pub fn half_wide(scale: f32) -> f32 {
    82.0 * scale
}

pub fn bed_near() -> f32 {
    1.15
}

pub fn paint(layer: &mut Layer, at: Vec2, scale: f32, style: u8) {
    match style {
        1 => cushion(layer, at, scale),
        2 => basket(layer, at, scale, false),
        3 => donut(layer, at, scale, false),
        4 => cloud(layer, at, scale),
        5 => leaf(layer, at, scale),
        6 => cardboard(layer, at, scale, false),
        7 => cat_tree(layer, at, scale, false),
        8 => hammock(layer, at, scale, false),
        9 => igloo(layer, at, scale, false),
        10 => flower(layer, at, scale),
        _ => pad(layer, at, scale),
    }
}

pub fn front(layer: &mut Layer, at: Vec2, scale: f32, style: u8) {
    match style {
        2 => basket(layer, at, scale, true),
        3 => donut(layer, at, scale, true),
        6 => cardboard(layer, at, scale, true),
        7 => cat_tree(layer, at, scale, true),
        8 => hammock(layer, at, scale, true),
        9 => igloo(layer, at, scale, true),
        _ => {}
    }
}

pub fn cover_pet(pixels: &mut [u32], width: usize, height: usize, at: Vec2, scale: f32, style: u8) {
    let mut lip = Layer::new(width, height);
    front(&mut lip, at, scale, style);
    for (dst, src) in pixels.iter_mut().zip(lip.pixels) {
        if src >> 24 == 0 {
            continue;
        }
        *dst = over_px(*dst, src);
    }
}

fn pad(layer: &mut Layer, at: Vec2, scale: f32) {
    shadow(layer, at, scale, 78.0, 22.0);
    ink_oval(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(76.0, 22.0) * scale, 0xE8B888);
    fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(70.0, 18.0) * scale, 0xF3D2B0);
    fill_oval(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(48.0, 11.0) * scale, 0xFFF4E6);
    stitch(layer, at + Vec2::new(0.0, 6.0) * scale, scale, 56.0, 14.0, 0xC9926A);
}

fn cushion(layer: &mut Layer, at: Vec2, scale: f32) {
    shadow(layer, at, scale, 70.0, 24.0);
    ink_oval(layer, at + Vec2::new(0.0, 10.0) * scale, Vec2::new(68.0, 26.0) * scale, 0xE39A8C);
    fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(60.0, 20.0) * scale, 0xF0B4A6);
    fill_oval(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(40.0, 12.0) * scale, 0xFFE6DC);
    fill_disc(layer, at + Vec2::new(-18.0, -2.0) * scale, 4.2 * scale, 0xF4B6C2);
    stitch(layer, at + Vec2::new(0.0, 6.0) * scale, scale, 48.0, 16.0, 0xC97A6C);
}

fn basket(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shadow(layer, at, scale, 72.0, 28.0);
        ink_oval(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(70.0, 30.0) * scale, 0xC49258);
        fill_oval(layer, at, Vec2::new(62.0, 25.0) * scale, 0xE0B56A);
        fill_oval(layer, at + Vec2::new(0.0, -3.0) * scale, Vec2::new(44.0, 16.0) * scale, 0xFFF1D8);
        for i in 0..9 {
            let x = (i as f32 - 4.0) * 12.0;
            fill_oval(layer, at + Vec2::new(x, 1.0) * scale, Vec2::new(2.0, 18.0) * scale, 0xA87440);
        }
        ink_oval(layer, at + Vec2::new(0.0, -18.0) * scale, Vec2::new(64.0, 8.0) * scale, 0xD4A45C);
    } else {
        ink_oval(layer, at + Vec2::new(0.0, 22.0) * scale, Vec2::new(56.0, 7.0) * scale, 0xC49258);
        fill_oval(layer, at + Vec2::new(0.0, 22.0) * scale, Vec2::new(52.0, 5.0) * scale, 0xE8C078);
    }
}

fn donut(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shadow(layer, at, scale, 72.0, 24.0);
        ink_oval(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(70.0, 26.0) * scale, 0xE8A07A);
        fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(64.0, 22.0) * scale, 0xF6B892);
        fill_oval(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(30.0, 10.0) * scale, 0xFFF0E2);
        fill_disc(layer, at + Vec2::new(24.0, 2.0) * scale, 3.2 * scale, 0xF4B6C2);
        fill_disc(layer, at + Vec2::new(-26.0, 8.0) * scale, 2.8 * scale, 0xA9D4F5);
        fill_disc(layer, at + Vec2::new(10.0, 14.0) * scale, 2.6 * scale, 0xF6E27A);
    } else {
        ink_oval(layer, at + Vec2::new(0.0, 24.0) * scale, Vec2::new(48.0, 8.0) * scale, 0xE8A07A);
        fill_oval(layer, at + Vec2::new(0.0, 24.0) * scale, Vec2::new(44.0, 6.0) * scale, 0xF0A888);
    }
}

fn cloud(layer: &mut Layer, at: Vec2, scale: f32) {
    shadow(layer, at, scale, 78.0, 22.0);
    ink_oval(layer, at + Vec2::new(-30.0, 8.0) * scale, Vec2::new(28.0, 16.0) * scale, 0xC5D4F0);
    ink_oval(layer, at + Vec2::new(32.0, 8.0) * scale, Vec2::new(30.0, 16.0) * scale, 0xC5D4F0);
    ink_oval(layer, at + Vec2::new(0.0, -2.0) * scale, Vec2::new(34.0, 18.0) * scale, 0xD5E2F8);
    fill_oval(layer, at + Vec2::new(-28.0, 8.0) * scale, Vec2::new(24.0, 13.0) * scale, 0xE4EEFC);
    fill_oval(layer, at + Vec2::new(30.0, 8.0) * scale, Vec2::new(26.0, 13.0) * scale, 0xE4EEFC);
    fill_oval(layer, at + Vec2::new(0.0, -1.0) * scale, Vec2::new(30.0, 15.0) * scale, 0xF4F8FF);
    fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(40.0, 12.0) * scale, 0xFFFCFA);
}

fn leaf(layer: &mut Layer, at: Vec2, scale: f32) {
    shadow(layer, at, scale, 70.0, 26.0);
    for i in 0..7 {
        let a = i as f32 / 7.0 * TAU;
        let p = at + Vec2::new(a.cos() * 32.0, a.sin() * 16.0 - 2.0) * scale;
        ink_oval(layer, p, Vec2::new(22.0, 12.0) * scale, 0x6AAA68);
        fill_oval(layer, p, Vec2::new(18.0, 9.0) * scale, 0x8FCB86);
    }
    ink_oval(layer, at, Vec2::new(46.0, 20.0) * scale, 0x7CBC78);
    fill_oval(layer, at + Vec2::new(0.0, -2.0) * scale, Vec2::new(32.0, 13.0) * scale, 0xD8F0C8);
}

fn cardboard(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shadow(layer, at, scale, 74.0, 28.0);
        ink_slab(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(62.0, 28.0) * scale, 0xD2A56A);
        fill_slab(layer, at, Vec2::new(54.0, 22.0) * scale, 0xE8C48A);
        fill_slab(layer, at + Vec2::new(-48.0, -16.0) * scale, Vec2::new(12.0, 20.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(48.0, -16.0) * scale, Vec2::new(12.0, 20.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(0.0, -30.0) * scale, Vec2::new(36.0, 10.0) * scale, 0xDEB87A);
        fill_oval(layer, at + Vec2::new(0.0, 1.0) * scale, Vec2::new(34.0, 12.0) * scale, 0xFFF4E4);
    } else {
        ink_slab(layer, at + Vec2::new(0.0, 24.0) * scale, Vec2::new(54.0, 7.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(0.0, 24.0) * scale, Vec2::new(50.0, 5.0) * scale, 0xE0B878);
    }
}

fn cat_tree(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shadow(layer, at, scale, 78.0, 26.0);
        ink_oval(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(76.0, 22.0) * scale, 0xC49258);
        fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(70.0, 18.0) * scale, 0xE8C48A);
        ink_slab(layer, at + Vec2::new(-28.0, -18.0) * scale, Vec2::new(26.0, 22.0) * scale, 0xD2A56A);
        fill_slab(layer, at + Vec2::new(-28.0, -16.0) * scale, Vec2::new(22.0, 18.0) * scale, 0xF0D2A0);
        fill_oval(layer, at + Vec2::new(-28.0, -8.0) * scale, Vec2::new(12.0, 10.0) * scale, 0x8A6238);
        post(layer, at + Vec2::new(8.0, 0.0) * scale, scale, 210.0);
        post(layer, at + Vec2::new(36.0, 0.0) * scale, scale, 128.0);
        perch(layer, at + Vec2::new(8.0, -78.0) * scale, scale, 52.0);
        perch(layer, at + Vec2::new(22.0, -138.0) * scale, scale, 48.0);
        perch(layer, at + Vec2::new(8.0, -204.0) * scale, scale, 68.0);
        fill_disc(layer, at + Vec2::new(48.0, -150.0) * scale, 6.0 * scale, 0xF2A0B8);
        fill_oval(layer, at + Vec2::new(42.0, -164.0) * scale, Vec2::new(1.6, 14.0) * scale, 0xC4A574);
        fill_disc(layer, at + Vec2::new(-8.0, -70.0) * scale, 5.0 * scale, 0xF4B6C2);
    } else {
        ink_oval(layer, at + Vec2::new(8.0, -194.0) * scale, Vec2::new(60.0, 6.0) * scale, 0xE0B878);
        fill_oval(layer, at + Vec2::new(8.0, -194.0) * scale, Vec2::new(56.0, 4.5) * scale, 0xF3D7A8);
    }
}

fn hammock(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shadow(layer, at, scale, 78.0, 22.0);
        ink_oval(layer, at + Vec2::new(-58.0, -10.0) * scale, Vec2::new(6.0, 42.0) * scale, 0xC4A574);
        ink_oval(layer, at + Vec2::new(58.0, -10.0) * scale, Vec2::new(6.0, 42.0) * scale, 0xC4A574);
        fill_disc(layer, at + Vec2::new(-58.0, -50.0) * scale, 7.0 * scale, 0xE8C98A);
        fill_disc(layer, at + Vec2::new(58.0, -50.0) * scale, 7.0 * scale, 0xE8C98A);
        ink_oval(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(62.0, 18.0) * scale, 0xB89AE0);
        fill_oval(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(54.0, 14.0) * scale, 0xD4C0F4);
        fill_oval(layer, at, Vec2::new(38.0, 9.0) * scale, 0xF7F1EA);
    } else {
        ink_oval(layer, at + Vec2::new(0.0, 20.0) * scale, Vec2::new(48.0, 6.0) * scale, 0xB89AE0);
        fill_oval(layer, at + Vec2::new(0.0, 20.0) * scale, Vec2::new(44.0, 4.5) * scale, 0xCDB4F0);
    }
}

fn igloo(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shadow(layer, at, scale, 70.0, 22.0);
        ink_oval(layer, at + Vec2::new(0.0, -18.0) * scale, Vec2::new(64.0, 42.0) * scale, 0xC5D4EE);
        fill_oval(layer, at + Vec2::new(0.0, -20.0) * scale, Vec2::new(58.0, 38.0) * scale, 0xE4EEFC);
        fill_oval(layer, at + Vec2::new(0.0, -24.0) * scale, Vec2::new(40.0, 26.0) * scale, 0xF7FBFF);
        fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(36.0, 12.0) * scale, 0xFFF9F4);
        fill_disc(layer, at + Vec2::new(-22.0, -36.0) * scale, 3.0 * scale, 0xFFFFFF);
    } else {
        ink_oval(layer, at + Vec2::new(0.0, 18.0) * scale, Vec2::new(22.0, 8.0) * scale, 0xB7C6E4);
        fill_oval(layer, at + Vec2::new(0.0, 18.0) * scale, Vec2::new(16.0, 6.0) * scale, 0x8A96B4);
    }
}

fn flower(layer: &mut Layer, at: Vec2, scale: f32) {
    shadow(layer, at, scale, 74.0, 26.0);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let p = at + Vec2::new(a.cos() * 40.0, a.sin() * 20.0) * scale;
        ink_disc(layer, p, 16.0 * scale, 0xE8A8C4);
        fill_disc(layer, p, 13.0 * scale, 0xF7D0E0);
    }
    ink_oval(layer, at, Vec2::new(44.0, 20.0) * scale, 0x7CBC78);
    fill_oval(layer, at, Vec2::new(38.0, 16.0) * scale, 0xB7E4C7);
    fill_disc(layer, at + Vec2::new(0.0, -1.0) * scale, 14.0 * scale, 0xF6E27A);
    fill_disc(layer, at + Vec2::new(0.0, -1.0) * scale, 7.0 * scale, 0xFFF6EA);
}

fn post(layer: &mut Layer, at: Vec2, scale: f32, tall: f32) {
    ink_oval(layer, at + Vec2::new(0.0, -tall * 0.5) * scale, Vec2::new(9.0, tall * 0.5) * scale, 0xC4A574);
    fill_oval(
        layer,
        at + Vec2::new(0.0, -tall * 0.5) * scale,
        Vec2::new(7.0, tall * 0.5 - 2.0) * scale,
        0xD8B888,
    );
    let bands = (tall / 14.0) as i32;
    for i in 0..bands {
        let y = -8.0 - i as f32 * 14.0;
        fill_oval(layer, at + Vec2::new(0.0, y) * scale, Vec2::new(7.4, 1.6) * scale, 0xB08958);
    }
}

fn perch(layer: &mut Layer, at: Vec2, scale: f32, wide: f32) {
    ink_oval(layer, at, Vec2::new(wide, 11.0) * scale, 0xE0B878);
    fill_oval(layer, at + Vec2::new(0.0, -2.0) * scale, Vec2::new(wide - 6.0, 7.0) * scale, 0xFFF4E4);
}

fn shadow(layer: &mut Layer, at: Vec2, scale: f32, rx: f32, ry: f32) {
    layer.oval(at + Vec2::new(0.0, 10.0) * scale, Vec2::new(rx, ry * 0.45) * scale, 0xC4A888, 0.35);
}

fn ink_disc(layer: &mut Layer, at: Vec2, radius: f32, hex: u32) {
    layer.disc(at, radius + 2.4, INK, 1.0);
    layer.disc(at, radius, hex, 1.0);
}

fn fill_disc(layer: &mut Layer, at: Vec2, radius: f32, hex: u32) {
    layer.disc(at, radius, hex, 1.0);
}

fn ink_oval(layer: &mut Layer, at: Vec2, radius: Vec2, hex: u32) {
    layer.oval(at, radius + Vec2::splat(2.4), INK, 1.0);
    layer.oval(at, radius, hex, 1.0);
}

fn fill_oval(layer: &mut Layer, at: Vec2, radius: Vec2, hex: u32) {
    layer.oval(at, radius, hex, 1.0);
}

fn stitch(layer: &mut Layer, at: Vec2, scale: f32, rx: f32, ry: f32, hex: u32) {
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        layer.disc(at + Vec2::new(a.cos() * rx, a.sin() * ry) * scale, 1.4 * scale, hex, 0.9);
    }
}

fn ink_slab(layer: &mut Layer, at: Vec2, half: Vec2, hex: u32) {
    slab(layer, at, half + Vec2::splat(2.4), INK, 1.0);
    slab(layer, at, half, hex, 1.0);
}

fn fill_slab(layer: &mut Layer, at: Vec2, half: Vec2, hex: u32) {
    slab(layer, at, half, hex, 1.0);
}

fn slab(layer: &mut Layer, at: Vec2, half: Vec2, hex: u32, alpha: f32) {
    let colour = crate::anatomy::rgb(hex);
    let x0 = (at.x - half.x - 1.0).floor().max(0.0) as usize;
    let y0 = (at.y - half.y - 1.0).floor().max(0.0) as usize;
    let x1 = ((at.x + half.x + 1.0).ceil() as usize).min(layer.width);
    let y1 = ((at.y + half.y + 1.0).ceil() as usize).min(layer.height);
    for y in y0..y1 {
        for x in x0..x1 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - at;
            let dx = (p.x.abs() - half.x).max(0.0);
            let dy = (p.y.abs() - half.y).max(0.0);
            let inside = p.x.abs() <= half.x && p.y.abs() <= half.y;
            let edge = if inside { 1.0 } else { (1.0 - dx.max(dy)).clamp(0.0, 1.0) };
            if edge <= 0.0 {
                continue;
            }
            let i = y * layer.width + x;
            layer.pixels[i] = over(layer.pixels[i], colour, edge * alpha);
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
    u32::from_le_bytes([mix(colour.x, br), mix(colour.y, bg), mix(colour.z, bb), (out_a * 255.0) as u8])
}

fn over_px(under: u32, src: u32) -> u32 {
    let [sr, sg, sb, sa] = src.to_le_bytes();
    if sa == 0 {
        return under;
    }
    if sa == 255 || under >> 24 == 0 {
        return src;
    }
    let alpha = sa as f32 / 255.0;
    over(under, glam::Vec3::new(sr as f32, sg as f32, sb as f32) / 255.0, alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_home_style_has_a_sleep_spot_and_paints() {
        for style in 0..crate::wardrobe::HOME_STYLES as u8 {
            let mut layer = Layer::new(280, 280);
            paint(&mut layer, Vec2::new(140.0, 230.0), 1.0, style);
            front(&mut layer, Vec2::new(140.0, 230.0), 1.0, style);
            assert!(layer.pixels.iter().any(|p| *p >> 24 > 20), "home {style}");
            let _ = sleep_ground(style);
            let _ = rest_lift(style);
            assert!(reach(style, 1.0) > 80.0);
        }
        assert!(rest_lift(7) > 150.0);
        assert!(reach(7, 1.0) > 200.0);
    }
}
