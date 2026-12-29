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
    shade(layer, at, scale, 68.0, 16.0);
    ink_oval(layer, at + Vec2::new(0.0, 10.0) * scale, Vec2::new(72.0, 18.0) * scale, 0xD4A06E);
    fill_oval(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(68.0, 15.0) * scale, 0xE8BE90);
    ink_oval(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(70.0, 20.0) * scale, 0xE2B48A);
    fill_oval(layer, at + Vec2::new(0.0, 0.0) * scale, Vec2::new(66.0, 17.0) * scale, 0xF3CDA4);
    piping(layer, at + Vec2::new(0.0, 1.0) * scale, scale, 62.0, 15.0, 0xC9926A);
    fill_oval(layer, at + Vec2::new(0.0, -1.0) * scale, Vec2::new(50.0, 12.0) * scale, 0xFFF4E6);
    quilt(layer, at + Vec2::new(0.0, 0.0) * scale, scale, 44.0, 10.0, 0xE0B888);
    for (x, y) in [(-18.0, -2.0), (16.0, 2.0), (0.0, 4.0), (-8.0, 6.0), (10.0, -4.0)] {
        fill_disc(layer, at + Vec2::new(x, y) * scale, 2.0 * scale, 0xD4A06E);
    }
    fill_oval(layer, at + Vec2::new(-14.0, -6.0) * scale, Vec2::new(16.0, 4.4) * scale, 0xFFFBF4);
    stitch(layer, at + Vec2::new(0.0, 1.0) * scale, scale, 54.0, 13.0, 0xC9926A);
}

fn cushion(layer: &mut Layer, at: Vec2, scale: f32) {
    shade(layer, at, scale, 58.0, 18.0);
    ink_oval(layer, at + Vec2::new(0.0, 12.0) * scale, Vec2::new(58.0, 18.0) * scale, 0xC97A6C);
    fill_oval(layer, at + Vec2::new(0.0, 10.0) * scale, Vec2::new(54.0, 15.0) * scale, 0xD9897C);
    ink_oval(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(56.0, 26.0) * scale, 0xE0897C);
    fill_oval(layer, at + Vec2::new(0.0, 0.0) * scale, Vec2::new(52.0, 23.0) * scale, 0xF0B4A6);
    piping(layer, at + Vec2::new(0.0, 1.0) * scale, scale, 48.0, 20.0, 0xC97A6C);
    fill_oval(layer, at + Vec2::new(0.0, -2.0) * scale, Vec2::new(34.0, 14.0) * scale, 0xFFE6DC);
    seam(layer, at + Vec2::new(0.0, 0.0) * scale, scale, 0.0, 30.0, 0xD9897C);
    seam(layer, at + Vec2::new(0.0, 0.0) * scale, scale, 1.15, 26.0, 0xD9897C);
    seam(layer, at + Vec2::new(0.0, 0.0) * scale, scale, -1.15, 26.0, 0xD9897C);
    seam(layer, at + Vec2::new(0.0, 0.0) * scale, scale, 1.57, 16.0, 0xD9897C);
    fill_disc(layer, at + Vec2::new(0.0, 0.0) * scale, 4.2 * scale, 0xE39A8C);
    fill_disc(layer, at + Vec2::new(0.0, -0.6) * scale, 2.2 * scale, 0xC97A6C);
    fill_oval(layer, at + Vec2::new(-12.0, -8.0) * scale, Vec2::new(12.0, 4.4) * scale, 0xFFF1EA);
    fill_disc(layer, at + Vec2::new(20.0, -6.0) * scale, 3.8 * scale, 0xF4B6C2);
}

fn basket(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shade(layer, at, scale, 66.0, 18.0);
        handle(layer, at + Vec2::new(-58.0, -18.0) * scale, scale, -1.0);
        handle(layer, at + Vec2::new(58.0, -18.0) * scale, scale, 1.0);
        ink_oval(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(68.0, 26.0) * scale, 0xA87440);
        fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(64.0, 23.0) * scale, 0xC49258);
        weave(layer, at + Vec2::new(0.0, 8.0) * scale, scale, 58.0, 18.0);
        fill_oval(layer, at + Vec2::new(0.0, -4.0) * scale, Vec2::new(44.0, 14.0) * scale, 0xFFF1D8);
        fill_oval(layer, at + Vec2::new(-10.0, -8.0) * scale, Vec2::new(16.0, 5.0) * scale, 0xFFF8EC);
        ink_oval(layer, at + Vec2::new(0.0, -16.0) * scale, Vec2::new(66.0, 10.0) * scale, 0xB8884A);
        fill_oval(layer, at + Vec2::new(0.0, -17.0) * scale, Vec2::new(60.0, 7.0) * scale, 0xE8C078);
        fill_oval(layer, at + Vec2::new(0.0, -18.4) * scale, Vec2::new(50.0, 3.6) * scale, 0xF3D7A8);
        piping(layer, at + Vec2::new(0.0, -16.0) * scale, scale, 58.0, 7.0, 0xA87440);
    } else {
        ink_oval(layer, at + Vec2::new(0.0, 22.0) * scale, Vec2::new(54.0, 7.0) * scale, 0xC49258);
        fill_oval(layer, at + Vec2::new(0.0, 22.0) * scale, Vec2::new(50.0, 5.0) * scale, 0xE0B56A);
        fill_oval(layer, at + Vec2::new(0.0, 21.0) * scale, Vec2::new(40.0, 2.4) * scale, 0xF0D2A0);
    }
}

fn donut(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shade(layer, at, scale, 66.0, 16.0);
        ink_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(70.0, 24.0) * scale, 0xE08A68);
        fill_oval(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(66.0, 21.0) * scale, 0xF0A07A);
        fill_oval(layer, at + Vec2::new(0.0, 1.0) * scale, Vec2::new(60.0, 17.0) * scale, 0xF6B892);
        fill_oval(layer, at + Vec2::new(0.0, 3.0) * scale, Vec2::new(32.0, 11.0) * scale, 0xC97A58);
        fill_oval(layer, at + Vec2::new(0.0, 2.0) * scale, Vec2::new(24.0, 8.0) * scale, 0xFFF0E2);
        fill_oval(layer, at + Vec2::new(-10.0, -5.0) * scale, Vec2::new(16.0, 4.4) * scale, 0xFFE8D4);
        piping(layer, at + Vec2::new(0.0, 1.0) * scale, scale, 56.0, 16.0, 0xE08A68);
        sprinkle(layer, at + Vec2::new(28.0, -2.0) * scale, scale, 0xF4B6C2, 0.4);
        sprinkle(layer, at + Vec2::new(-30.0, 4.0) * scale, scale, 0xA9D4F5, -0.6);
        sprinkle(layer, at + Vec2::new(14.0, 12.0) * scale, scale, 0xF6E27A, 0.9);
        sprinkle(layer, at + Vec2::new(-16.0, -10.0) * scale, scale, 0xB7E4C7, 0.2);
        sprinkle(layer, at + Vec2::new(34.0, 8.0) * scale, scale, 0xCDB4F0, -0.3);
        sprinkle(layer, at + Vec2::new(-34.0, -4.0) * scale, scale, 0xF6C7A8, 1.1);
        sprinkle(layer, at + Vec2::new(6.0, -12.0) * scale, scale, 0xF2A0B8, 0.7);
    } else {
        ink_oval(layer, at + Vec2::new(0.0, 22.0) * scale, Vec2::new(46.0, 8.0) * scale, 0xE08A68);
        fill_oval(layer, at + Vec2::new(0.0, 22.0) * scale, Vec2::new(42.0, 6.0) * scale, 0xF0A888);
        fill_oval(layer, at + Vec2::new(-6.0, 20.0) * scale, Vec2::new(14.0, 2.2) * scale, 0xFFD8C4);
    }
}

fn cloud(layer: &mut Layer, at: Vec2, scale: f32) {
    shade(layer, at, scale, 70.0, 14.0);
    puff(layer, at + Vec2::new(-34.0, 8.0) * scale, scale, 26.0, 15.0, 0xC5D4F0, 0xDCE8FA);
    puff(layer, at + Vec2::new(36.0, 8.0) * scale, scale, 28.0, 15.0, 0xC5D4F0, 0xDCE8FA);
    puff(layer, at + Vec2::new(-16.0, -6.0) * scale, scale, 24.0, 16.0, 0xD0DCF4, 0xEAF1FC);
    puff(layer, at + Vec2::new(18.0, -8.0) * scale, scale, 26.0, 17.0, 0xD0DCF4, 0xEAF1FC);
    puff(layer, at + Vec2::new(0.0, 2.0) * scale, scale, 32.0, 16.0, 0xD5E2F8, 0xF4F8FF);
    fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(38.0, 11.0) * scale, 0xFFFCFA);
    fill_oval(layer, at + Vec2::new(-8.0, 0.0) * scale, Vec2::new(14.0, 5.0) * scale, 0xFFFFFF);
}

fn leaf(layer: &mut Layer, at: Vec2, scale: f32) {
    shade(layer, at, scale, 64.0, 16.0);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU - 0.2;
        let p = at + Vec2::new(a.cos() * 34.0, a.sin() * 16.0 - 1.0) * scale;
        leaflet(layer, p, scale, a, 0x5E9A5C, 0x7CBC78);
    }
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + 0.3;
        let p = at + Vec2::new(a.cos() * 22.0, a.sin() * 10.0) * scale;
        leaflet(layer, p, scale, a, 0x6AAA68, 0x8FCB86);
    }
    ink_oval(layer, at + Vec2::new(0.0, 1.0) * scale, Vec2::new(40.0, 16.0) * scale, 0x7CBC78);
    fill_oval(layer, at, Vec2::new(34.0, 13.0) * scale, 0xB7E4A8);
    fill_oval(layer, at + Vec2::new(0.0, -2.0) * scale, Vec2::new(24.0, 8.0) * scale, 0xD8F0C8);
    fill_oval(layer, at + Vec2::new(-8.0, -4.0) * scale, Vec2::new(10.0, 3.2) * scale, 0xEEF8E4);
}

fn cardboard(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shade(layer, at, scale, 64.0, 16.0);
        ink_slab(layer, at + Vec2::new(-28.0, -28.0) * scale, Vec2::new(22.0, 12.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(-28.0, -28.0) * scale, Vec2::new(18.0, 9.0) * scale, 0xDEB87A);
        corrugate(layer, at + Vec2::new(-28.0, -28.0) * scale, scale, 16.0, 8.0);
        ink_slab(layer, at + Vec2::new(28.0, -28.0) * scale, Vec2::new(22.0, 12.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(28.0, -28.0) * scale, Vec2::new(18.0, 9.0) * scale, 0xDEB87A);
        corrugate(layer, at + Vec2::new(28.0, -28.0) * scale, scale, 16.0, 8.0);
        ink_slab(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(58.0, 24.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(0.0, 4.0) * scale, Vec2::new(54.0, 21.0) * scale, 0xE0B878);
        fill_slab(layer, at + Vec2::new(-50.0, 4.0) * scale, Vec2::new(4.0, 18.0) * scale, 0xD2A56A);
        fill_slab(layer, at + Vec2::new(50.0, 4.0) * scale, Vec2::new(4.0, 18.0) * scale, 0xD2A56A);
        fill_oval(layer, at + Vec2::new(0.0, -2.0) * scale, Vec2::new(36.0, 12.0) * scale, 0xFFF4E4);
        fill_slab(layer, at + Vec2::new(0.0, -16.0) * scale, Vec2::new(40.0, 3.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(0.0, 10.0) * scale, Vec2::new(22.0, 2.0) * scale, 0xF3D7A8);
        fill_slab(layer, at + Vec2::new(-16.0, 8.0) * scale, Vec2::new(1.3, 10.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(16.0, 8.0) * scale, Vec2::new(1.3, 10.0) * scale, 0xC99658);
    } else {
        ink_slab(layer, at + Vec2::new(0.0, 24.0) * scale, Vec2::new(54.0, 7.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(0.0, 24.0) * scale, Vec2::new(50.0, 5.0) * scale, 0xE0B878);
        fill_slab(layer, at + Vec2::new(0.0, 23.0) * scale, Vec2::new(40.0, 1.6) * scale, 0xF0D2A0);
    }
}

fn cat_tree(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shade(layer, at + Vec2::new(-28.0, 4.0) * scale, scale, 22.0, 8.0);
        shade(layer, at + Vec2::new(10.0, 6.0) * scale, scale, 18.0, 7.0);
        shade(layer, at + Vec2::new(36.0, 6.0) * scale, scale, 16.0, 7.0);
        foot(layer, at + Vec2::new(-28.0, 10.0) * scale, scale, 20.0);
        foot(layer, at + Vec2::new(8.0, 12.0) * scale, scale, 16.0);
        foot(layer, at + Vec2::new(36.0, 12.0) * scale, scale, 14.0);
        ink_slab(layer, at + Vec2::new(-28.0, -16.0) * scale, Vec2::new(26.0, 22.0) * scale, 0xC99658);
        fill_slab(layer, at + Vec2::new(-28.0, -16.0) * scale, Vec2::new(22.0, 18.0) * scale, 0xF0D2A0);
        fill_slab(layer, at + Vec2::new(-28.0, -28.0) * scale, Vec2::new(18.0, 4.0) * scale, 0xE8C48A);
        fill_oval(layer, at + Vec2::new(-28.0, -8.0) * scale, Vec2::new(11.0, 10.0) * scale, 0x6A4A30);
        fill_oval(layer, at + Vec2::new(-28.0, -8.0) * scale, Vec2::new(8.0, 7.5) * scale, 0x8A6238);
        fill_disc(layer, at + Vec2::new(-34.0, -30.0) * scale, 2.2 * scale, 0xF4B6C2);
        post(layer, at + Vec2::new(8.0, 8.0) * scale, scale, 214.0);
        post(layer, at + Vec2::new(36.0, 8.0) * scale, scale, 132.0);
        perch(layer, at + Vec2::new(8.0, -78.0) * scale, scale, 50.0, 0xF6C7D4);
        perch(layer, at + Vec2::new(22.0, -138.0) * scale, scale, 46.0, 0xA9D4F5);
        perch(layer, at + Vec2::new(8.0, -204.0) * scale, scale, 66.0, 0xFFF4E4);
        fill_oval(layer, at + Vec2::new(42.0, -164.0) * scale, Vec2::new(1.4, 16.0) * scale, 0xC4A574);
        fill_disc(layer, at + Vec2::new(48.0, -150.0) * scale, 6.2 * scale, 0xF2A0B8);
        fill_disc(layer, at + Vec2::new(46.4, -152.0) * scale, 2.0 * scale, 0xFFD6E4);
        fill_disc(layer, at + Vec2::new(-8.0, -70.0) * scale, 4.6 * scale, 0xF4B6C2);
    } else {
        ink_oval(layer, at + Vec2::new(8.0, -194.0) * scale, Vec2::new(58.0, 6.0) * scale, 0xE0B878);
        fill_oval(layer, at + Vec2::new(8.0, -194.0) * scale, Vec2::new(54.0, 4.4) * scale, 0xF3D7A8);
        fill_oval(layer, at + Vec2::new(8.0, -195.0) * scale, Vec2::new(40.0, 2.0) * scale, 0xFFF4E4);
    }
}

fn hammock(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shade(layer, at + Vec2::new(-58.0, 18.0) * scale, scale, 12.0, 6.0);
        shade(layer, at + Vec2::new(58.0, 18.0) * scale, scale, 12.0, 6.0);
        shade(layer, at, scale, 50.0, 10.0);
        post_plain(layer, at + Vec2::new(-58.0, 22.0) * scale, scale, 70.0);
        post_plain(layer, at + Vec2::new(58.0, 22.0) * scale, scale, 70.0);
        fill_disc(layer, at + Vec2::new(-58.0, -50.0) * scale, 7.4 * scale, INK);
        fill_disc(layer, at + Vec2::new(58.0, -50.0) * scale, 7.4 * scale, INK);
        fill_disc(layer, at + Vec2::new(-58.0, -50.0) * scale, 5.4 * scale, 0xE8C98A);
        fill_disc(layer, at + Vec2::new(58.0, -50.0) * scale, 5.4 * scale, 0xE8C98A);
        rope(layer, at + Vec2::new(-56.0, -44.0) * scale, at + Vec2::new(-46.0, 0.0) * scale, scale);
        rope(layer, at + Vec2::new(-56.0, -44.0) * scale, at + Vec2::new(-28.0, 4.0) * scale, scale);
        rope(layer, at + Vec2::new(56.0, -44.0) * scale, at + Vec2::new(46.0, 0.0) * scale, scale);
        rope(layer, at + Vec2::new(56.0, -44.0) * scale, at + Vec2::new(28.0, 4.0) * scale, scale);
        ink_oval(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(60.0, 18.0) * scale, 0xA888D4);
        fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(56.0, 15.0) * scale, 0xC4A8EC);
        fill_oval(layer, at + Vec2::new(0.0, 3.0) * scale, Vec2::new(50.0, 12.0) * scale, 0xD4C0F4);
        stripe(layer, at + Vec2::new(0.0, 4.0) * scale, scale, 0xB89AE0);
        fill_oval(layer, at + Vec2::new(0.0, 1.0) * scale, Vec2::new(34.0, 8.0) * scale, 0xF7F1EA);
        fill_oval(layer, at + Vec2::new(-8.0, -2.0) * scale, Vec2::new(12.0, 3.0) * scale, 0xFFFCFA);
        tassel(layer, at + Vec2::new(-46.0, 16.0) * scale, scale);
        tassel(layer, at + Vec2::new(46.0, 16.0) * scale, scale);
    } else {
        ink_oval(layer, at + Vec2::new(0.0, 20.0) * scale, Vec2::new(46.0, 6.0) * scale, 0xA888D4);
        fill_oval(layer, at + Vec2::new(0.0, 20.0) * scale, Vec2::new(42.0, 4.4) * scale, 0xCDB4F0);
    }
}

fn igloo(layer: &mut Layer, at: Vec2, scale: f32, lip: bool) {
    if !lip {
        shade(layer, at, scale, 62.0, 14.0);
        ink_oval(layer, at + Vec2::new(0.0, -16.0) * scale, Vec2::new(64.0, 42.0) * scale, 0xB7C6E4);
        fill_oval(layer, at + Vec2::new(0.0, -18.0) * scale, Vec2::new(58.0, 38.0) * scale, 0xD5E2F6);
        fill_oval(layer, at + Vec2::new(0.0, -22.0) * scale, Vec2::new(50.0, 32.0) * scale, 0xE4EEFC);
        ice_blocks(layer, at, scale);
        fill_oval(layer, at + Vec2::new(0.0, -28.0) * scale, Vec2::new(28.0, 16.0) * scale, 0xF7FBFF);
        fill_oval(layer, at + Vec2::new(-10.0, -36.0) * scale, Vec2::new(12.0, 5.0) * scale, 0xFFFFFF);
        fill_oval(layer, at + Vec2::new(0.0, 8.0) * scale, Vec2::new(34.0, 11.0) * scale, 0xFFF9F4);
        fill_disc(layer, at + Vec2::new(-24.0, -34.0) * scale, 2.6 * scale, 0xFFFFFF);
        fill_disc(layer, at + Vec2::new(18.0, -40.0) * scale, 1.8 * scale, 0xFFFFFF);
    } else {
        ink_oval(layer, at + Vec2::new(0.0, 16.0) * scale, Vec2::new(22.0, 9.0) * scale, 0xB7C6E4);
        fill_oval(layer, at + Vec2::new(0.0, 16.0) * scale, Vec2::new(17.0, 6.5) * scale, 0x8A96B4);
        fill_oval(layer, at + Vec2::new(0.0, 18.0) * scale, Vec2::new(12.0, 3.2) * scale, 0x6E7A98);
    }
}

fn flower(layer: &mut Layer, at: Vec2, scale: f32) {
    shade(layer, at, scale, 68.0, 16.0);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let p = at + Vec2::new(a.cos() * 40.0, a.sin() * 20.0) * scale;
        ink_disc(layer, p, 16.0 * scale, 0xE09AB8);
        fill_disc(layer, p, 13.2 * scale, 0xF0B8D0);
        fill_disc(layer, p + Vec2::new(-2.0, -2.0) * scale, 6.0 * scale, 0xF7D0E0);
    }
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU + 0.4;
        let p = at + Vec2::new(a.cos() * 28.0, a.sin() * 12.0 + 6.0) * scale;
        leaflet(layer, p, scale * 0.85, a, 0x6AAA68, 0x8FCB86);
    }
    ink_oval(layer, at, Vec2::new(42.0, 18.0) * scale, 0x7CBC78);
    fill_oval(layer, at, Vec2::new(36.0, 14.0) * scale, 0xB7E4C7);
    fill_oval(layer, at + Vec2::new(0.0, -1.0) * scale, Vec2::new(26.0, 10.0) * scale, 0xD8F0C8);
    fill_disc(layer, at + Vec2::new(0.0, -1.0) * scale, 11.0 * scale, 0xF6E27A);
    fill_disc(layer, at + Vec2::new(0.0, -1.0) * scale, 6.0 * scale, 0xFFF6EA);
    fill_disc(layer, at + Vec2::new(-3.0, -3.0) * scale, 2.2 * scale, 0xFFFFFF);
}

fn post(layer: &mut Layer, at: Vec2, scale: f32, tall: f32) {
    ink_oval(layer, at + Vec2::new(0.0, -tall * 0.5) * scale, Vec2::new(9.0, tall * 0.5) * scale, 0xC4A574);
    fill_oval(
        layer,
        at + Vec2::new(0.0, -tall * 0.5) * scale,
        Vec2::new(7.0, tall * 0.5 - 2.0) * scale,
        0xE0C49A,
    );
    let bands = (tall / 11.0) as i32;
    for i in 0..bands {
        let y = -6.0 - i as f32 * 11.0;
        fill_oval(layer, at + Vec2::new(0.0, y) * scale, Vec2::new(7.2, 1.5) * scale, 0xC4A06A);
        fill_oval(layer, at + Vec2::new(-2.2, y) * scale, Vec2::new(1.4, 1.2) * scale, 0xD8B888);
    }
}

fn post_plain(layer: &mut Layer, at: Vec2, scale: f32, tall: f32) {
    ink_oval(layer, at + Vec2::new(0.0, -tall * 0.5) * scale, Vec2::new(6.2, tall * 0.5) * scale, 0xC4A574);
    fill_oval(
        layer,
        at + Vec2::new(0.0, -tall * 0.5) * scale,
        Vec2::new(4.4, tall * 0.5 - 2.0) * scale,
        0xE0C49A,
    );
}

fn perch(layer: &mut Layer, at: Vec2, scale: f32, wide: f32, cushion: u32) {
    ink_oval(layer, at, Vec2::new(wide, 11.0) * scale, 0xD2A56A);
    fill_oval(layer, at + Vec2::new(0.0, -1.0) * scale, Vec2::new(wide - 5.0, 8.0) * scale, 0xE8C48A);
    fill_oval(layer, at + Vec2::new(0.0, -3.0) * scale, Vec2::new(wide - 12.0, 5.5) * scale, cushion);
    fill_oval(layer, at + Vec2::new(-8.0, -5.0) * scale, Vec2::new(10.0, 2.2) * scale, 0xFFF8F0);
}

fn foot(layer: &mut Layer, at: Vec2, scale: f32, wide: f32) {
    ink_oval(layer, at, Vec2::new(wide, 6.0) * scale, 0xC4A574);
    fill_oval(layer, at + Vec2::new(0.0, -1.0) * scale, Vec2::new(wide - 3.0, 4.0) * scale, 0xE0C49A);
}

fn shade(layer: &mut Layer, at: Vec2, scale: f32, rx: f32, ry: f32) {
    layer.oval(at + Vec2::new(0.0, 12.0) * scale, Vec2::new(rx, ry * 0.42) * scale, 0x8A7A92, 0.16);
}

fn piping(layer: &mut Layer, at: Vec2, scale: f32, rx: f32, ry: f32, hex: u32) {
    for i in 0..28 {
        let a = i as f32 / 28.0 * TAU;
        layer.disc(at + Vec2::new(a.cos() * rx, a.sin() * ry) * scale, 1.7 * scale, hex, 0.95);
    }
}

fn quilt(layer: &mut Layer, at: Vec2, scale: f32, rx: f32, ry: f32, hex: u32) {
    for i in 0..5 {
        let x = (i as f32 - 2.0) * rx * 0.38;
        seam(layer, at + Vec2::new(x, 0.0) * scale, scale, 1.57, ry * 0.85, hex);
    }
    seam(layer, at, scale, 0.0, rx * 0.9, hex);
}

fn seam(layer: &mut Layer, at: Vec2, scale: f32, angle: f32, len: f32, hex: u32) {
    let dir = Vec2::new(angle.cos(), angle.sin() * 0.38);
    let n = (len / 3.2).max(4.0) as i32;
    for i in 0..=n {
        let t = i as f32 / n as f32 * 2.0 - 1.0;
        layer.disc(at + dir * t * len * scale, 0.9 * scale, hex, 0.7);
    }
}

fn weave(layer: &mut Layer, at: Vec2, scale: f32, rx: f32, ry: f32) {
    for i in 0..13 {
        let x = (i as f32 - 6.0) * 9.0;
        fill_oval(layer, at + Vec2::new(x, 1.0) * scale, Vec2::new(1.8, ry * 0.9) * scale, 0x8A5A30);
    }
    for row in 0..6 {
        let y = (row as f32 - 2.5) * 6.2;
        let shift = if row % 2 == 0 { 0.0 } else { 4.5 };
        for i in 0..12 {
            let x = (i as f32 - 5.5) * 9.5 + shift;
            if (x / rx).abs() > 0.9 || (y / ry).abs() > 0.9 {
                continue;
            }
            fill_oval(layer, at + Vec2::new(x, y) * scale, Vec2::new(4.0, 1.7) * scale, 0xE0B56A);
        }
    }
}

fn handle(layer: &mut Layer, at: Vec2, scale: f32, side: f32) {
    ink_oval(layer, at, Vec2::new(7.0, 12.0) * scale, 0xC49258);
    fill_oval(layer, at, Vec2::new(4.6, 9.2) * scale, 0xE8C078);
    fill_oval(layer, at + Vec2::new(side * 0.6, -1.0) * scale, Vec2::new(2.0, 5.4) * scale, 0xF3D7A8);
}

fn sprinkle(layer: &mut Layer, at: Vec2, scale: f32, hex: u32, angle: f32) {
    let dir = Vec2::new(angle.cos(), angle.sin() * 0.5);
    fill_oval(layer, at, Vec2::new(3.4, 1.3) * scale, hex);
    layer.disc(at + dir * 2.2 * scale, 1.2 * scale, hex, 1.0);
    layer.disc(at - dir * 2.2 * scale, 1.2 * scale, hex, 1.0);
}

fn puff(layer: &mut Layer, at: Vec2, scale: f32, rx: f32, ry: f32, rim: u32, fill: u32) {
    ink_oval(layer, at, Vec2::new(rx, ry) * scale, rim);
    fill_oval(layer, at + Vec2::new(0.0, -1.0) * scale, Vec2::new(rx - 4.0, ry - 3.0) * scale, fill);
}

fn leaflet(layer: &mut Layer, at: Vec2, scale: f32, angle: f32, rim: u32, fill: u32) {
    let rx = 20.0;
    let ry = 10.0;
    ink_oval(layer, at, Vec2::new(rx, ry) * scale, rim);
    fill_oval(layer, at, Vec2::new(rx - 3.5, ry - 2.5) * scale, fill);
    let dir = Vec2::new(angle.cos(), angle.sin() * 0.5);
    seam(layer, at, scale, dir.y.atan2(dir.x), 12.0, 0x5E9A5C);
}

fn corrugate(layer: &mut Layer, at: Vec2, scale: f32, half_w: f32, half_h: f32) {
    let n = (half_h / 3.0) as i32;
    for i in 0..n {
        let y = -half_h + 3.0 + i as f32 * 3.2;
        fill_slab(layer, at + Vec2::new(0.0, y) * scale, Vec2::new(half_w - 2.0, 0.6) * scale, 0xC99658);
    }
}

fn rope(layer: &mut Layer, from: Vec2, to: Vec2, scale: f32) {
    let n = 16;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let p = from.lerp(to, t);
        layer.disc(p, 2.1 * scale, INK, 1.0);
        layer.disc(p, 1.3 * scale, 0xE8C98A, 1.0);
    }
}

fn stripe(layer: &mut Layer, at: Vec2, scale: f32, hex: u32) {
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 16.0;
        fill_oval(layer, at + Vec2::new(x, 0.0) * scale, Vec2::new(2.0, 8.0) * scale, hex);
    }
}

fn tassel(layer: &mut Layer, at: Vec2, scale: f32) {
    fill_disc(layer, at, 2.4 * scale, 0xE8C98A);
    fill_oval(layer, at + Vec2::new(0.0, 6.0) * scale, Vec2::new(1.6, 5.0) * scale, 0xC4A574);
}

fn ice_blocks(layer: &mut Layer, at: Vec2, scale: f32) {
    for row in 0..4 {
        let y = -4.0 - row as f32 * 11.0;
        let n = 5 - (row / 2);
        let span = 46.0 - row as f32 * 7.0;
        for i in 0..n {
            let x = (i as f32 - (n as f32 - 1.0) * 0.5) * (span * 2.0 / n.max(1) as f32);
            fill_slab(layer, at + Vec2::new(x, y) * scale, Vec2::new(8.4, 4.0) * scale, 0xC5D4EE);
            fill_slab(layer, at + Vec2::new(x, y - 0.6) * scale, Vec2::new(7.0, 2.8) * scale, 0xEEF4FC);
        }
    }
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
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        layer.disc(at + Vec2::new(a.cos() * rx, a.sin() * ry) * scale, 1.3 * scale, hex, 0.9);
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

    #[test]
    fn homes_cast_a_soft_shadow_instead_of_a_brown_base() {
        for style in 0..crate::wardrobe::HOME_STYLES as u8 {
            let mut layer = Layer::new(280, 280);
            paint(&mut layer, Vec2::new(140.0, 230.0), 1.0, style);
            assert!(
                layer.pixels.iter().any(|p| {
                    let [r, _, b, a] = p.to_le_bytes();
                    a > 8 && a < 80 && r < 160 && b > r
                }),
                "home {style} should keep a faint cool shadow"
            );
        }
    }
}
