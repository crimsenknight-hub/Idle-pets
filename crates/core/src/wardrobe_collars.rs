use crate::anatomy::*;
use crate::model::field;
use crate::sdf::Shape;
use crate::wear::{AROUND, neck_lean, snug, trunk, turned, wrap};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

struct Neck {
    at: Vec3,
    lean: Quat,
    looped: [f32; AROUND],
    unit: f32,
    slim: f32,
}

impl Neck {
    fn of(b: &Blueprint) -> Neck {
        let (mut at, lean) = neck_lean(b);
        if b.swim.is_some() {
            at = at.lerp(b.spine.atlas, 0.22);
        }
        let bare = trunk(b);
        let short = (b.spine.atlas - b.spine.neck).length() < 0.09;
        let ring = if b.swim.is_some() { b.neck_ring * 0.94 } else { b.neck_ring };
        let mut looped = snug(&bare, at, lean, ring);
        let limit = if b.swim.is_some() {
            ring * 1.30
        } else if short {
            ring * 1.36
        } else {
            ring * 1.7
        };
        for (i, reach) in looped.iter_mut().enumerate() {
            let d = turned(i);
            while *reach < limit && field(&bare, at + lean * (d * *reach)) < 0.0 {
                *reach += 0.006;
            }
            *reach = reach.min(limit);
        }
        let unit = (b.neck_ring / 0.18).clamp(0.62, 1.55);
        let slim = if b.swim.is_some() { 0.92 } else { 1.0 };
        Neck { at, lean, looped, unit: unit * slim, slim }
    }

    fn out(&self, i: usize) -> Vec3 {
        self.lean * turned(i)
    }

    fn along(&self) -> Vec3 {
        self.lean * Vec3::Z
    }

    fn on(&self, i: usize, extra: f32) -> Vec3 {
        self.at + self.out(i) * (self.looped[i % AROUND] + extra)
    }

    fn front_gap(i: usize) -> bool {
        let i = i % AROUND;
        i == 0 || i == 1 || i == AROUND - 1
    }
}

fn part(shape: Shape, hex: u32) -> Part {
    Part { bone: NECK, shape, paint: Paint::Fixed(rgb(hex)), k: 0.018 }
}

fn ball(c: Vec3, r: Vec3, hex: u32) -> Part {
    part(Shape::Ball { c, r, q: Quat::IDENTITY }, hex)
}

fn ball_q(c: Vec3, r: Vec3, q: Quat, hex: u32) -> Part {
    part(Shape::Ball { c, r, q }, hex)
}

fn cone(a: Vec3, b: Vec3, ra: f32, rb: f32, hex: u32) -> Part {
    part(Shape::Cone { a, b, ra, rb, flat: Vec3::X, squash: 1.0 }, hex)
}

fn ring(c: Vec3, q: Quat, major: f32, minor: f32, hex: u32) -> Part {
    part(Shape::Ring { c, q, major, minor }, hex)
}

fn band(parts: &mut Vec<Part>, neck: &Neck, thick: f32, hex: u32) {
    band_shift(parts, neck, thick, 0.0, hex);
}

fn band_shift(parts: &mut Vec<Part>, neck: &Neck, thick: f32, shift: f32, hex: u32) {
    let along = neck.along() * shift;
    let thick = thick * neck.slim;
    let on = |i: usize| neck.on(i, thick * 0.25) + along;
    for i in 0..AROUND {
        parts.push(part(wrap(on(i), on(i + 1), thick), hex));
    }
}

fn gingham(parts: &mut Vec<Part>, neck: &Neck, s: f32, a: u32, b: u32) {
    for row in 0..2 {
        let shift = (row as f32 - 0.5) * 0.028 * s;
        let along = neck.along() * shift;
        let on = |i: usize| neck.on(i, 0.014) + along;
        for i in 0..AROUND {
            let hex = if (i + row).is_multiple_of(2) { a } else { b };
            parts.push(part(wrap(on(i), on(i + 1), 0.026), hex));
        }
    }
}

fn proud(b: &Blueprint, neck: &Neck) -> Vec3 {
    let bare = trunk(b);
    let mut at = neck.at;
    let mut r = 0.02;
    while r < 0.55 && field(&bare, at + Vec3::X * r) < 0.0 {
        r += 0.006;
    }
    at.x += r + 0.045;
    at.z += 0.012;
    at
}

fn bow(parts: &mut Vec<Part>, b: &Blueprint, neck: &Neck, hex: u32, knot: u32) {
    let s = neck.unit;
    let at = proud(b, neck);
    parts.push(ball(at + vec3(0.01, 0.11 * s, 0.02 * s), vec3(0.05 * s, 0.13 * s, 0.08 * s), hex));
    parts.push(ball(at + vec3(0.01, -0.11 * s, 0.02 * s), vec3(0.05 * s, 0.13 * s, 0.08 * s), hex));
    parts.push(cone(at, at + vec3(0.01, 0.05 * s, -0.12 * s), 0.028 * s, 0.048 * s, hex));
    parts.push(cone(at, at + vec3(0.01, -0.05 * s, -0.12 * s), 0.028 * s, 0.048 * s, hex));
    parts.push(ball(at + vec3(0.03, 0.0, 0.0), Vec3::splat(0.055 * s), knot));
}

fn daisy(parts: &mut Vec<Part>, at: Vec3, out: Vec3, s: f32, petal: u32, heart: u32) {
    let q = Quat::from_rotation_arc(Vec3::Z, out.normalize_or_zero());
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU;
        let petal_at = at + q * vec3(a.cos() * 0.048 * s, a.sin() * 0.048 * s, 0.008 * s);
        parts.push(ball_q(petal_at, vec3(0.030 * s, 0.030 * s, 0.014 * s), q, petal));
    }
    parts.push(ball(at + out * 0.014 * s, Vec3::splat(0.022 * s), heart));
}

fn star(parts: &mut Vec<Part>, at: Vec3, out: Vec3, s: f32, hex: u32) {
    parts.push(ball(at, Vec3::splat(0.016 * s), hex));
    let q = Quat::from_rotation_arc(Vec3::Z, out.normalize_or_zero());
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU - 0.3;
        let tip = at + q * vec3(a.cos() * 0.052 * s, a.sin() * 0.052 * s, 0.008 * s);
        parts.push(cone(at, tip, 0.018 * s, 0.006 * s, hex));
    }
}

fn buckle_at(parts: &mut Vec<Part>, b: &Blueprint, neck: &Neck, hex: u32) {
    let s = neck.unit;
    let at = proud(b, neck) + vec3(0.01, 0.04 * s, 0.0);
    let q = Quat::from_rotation_arc(Vec3::Z, Vec3::X);
    parts.push(ring(at, q, 0.10 * s, 0.026 * s, hex));
    parts.push(cone(
        at + vec3(0.0, -0.08 * s, 0.0),
        at + vec3(0.0, 0.08 * s, 0.0),
        0.022 * s,
        0.022 * s,
        hex,
    ));
    parts.push(ball(at + vec3(0.03, 0.0, 0.0), Vec3::splat(0.030 * s), 0xF7E7A8));
}

pub(crate) fn dress(parts: &mut Vec<Part>, b: &Blueprint, design: u8, hex: u32) {
    let neck = Neck::of(b);
    let s = neck.unit;
    match design {
        1 => {
            band(parts, &neck, 0.028, hex);
            bow(parts, b, &neck, hex, 0xF7F1EA);
        }
        2 => {
            gingham(parts, &neck, s, hex, 0xF7FBFE);
        }
        3 => {
            for i in 0..AROUND {
                let twist = if i.is_multiple_of(2) { 0.024 * s } else { -0.024 * s };
                let a = neck.on(i, 0.016) + neck.along() * twist;
                let b = neck.on(i + 1, 0.016) - neck.along() * twist;
                let colour = if i.is_multiple_of(2) { 0xD97858 } else { 0xFFF6EA };
                parts.push(part(wrap(a, b, 0.038), colour));
            }
        }
        4 => {
            band(parts, &neck, 0.070, hex);
            band_shift(parts, &neck, 0.026, 0.0, 0xB79AD8);
        }
        5 => {
            band(parts, &neck, 0.034, hex);
            for i in [3, 5, 11, 13] {
                daisy(parts, neck.on(i, 0.046 * s), neck.out(i), s, 0xFFF6EA, 0xF0C84A);
            }
        }
        6 => {
            band(parts, &neck, 0.050, 0xE0896A);
            for i in 0..AROUND {
                if Neck::front_gap(i) {
                    continue;
                }
                parts.push(ball(neck.on(i, 0.058 * s), Vec3::splat(0.034 * s), 0xFFFDF8));
            }
        }
        7 => {
            band(parts, &neck, 0.032, hex);
            for i in 0..AROUND {
                let drop = neck.on(i, 0.034 * s) - neck.along() * 0.038 * s;
                parts.push(ball(drop, vec3(0.022 * s, 0.022 * s, 0.016 * s), 0xF7D6E4));
                if i.is_multiple_of(2) {
                    parts.push(ball(
                        neck.on(i, 0.030 * s) + neck.along() * 0.030 * s,
                        Vec3::splat(0.016 * s),
                        0xF7F1EA,
                    ));
                }
            }
        }
        8 => {
            for strand in 0..3 {
                let shift = (strand as f32 - 1.0) * 0.028 * s;
                let colour = if strand == 1 { 0xFFF4D8 } else { 0xA86B28 };
                let on = |i: usize| {
                    let wobble = if (i + strand).is_multiple_of(2) { 0.012 * s } else { -0.012 * s };
                    neck.on(i, 0.018 + wobble) + neck.along() * shift
                };
                for i in 0..AROUND {
                    parts.push(part(wrap(on(i), on(i + 1), 0.022), colour));
                }
            }
        }
        9 => {
            band(parts, &neck, 0.044, hex);
            for i in [3, 5, 11, 13] {
                star(parts, neck.on(i, 0.050 * s), neck.out(i), s, 0xF6E27A);
            }
        }
        10 => {
            band(parts, &neck, 0.052, hex);
            band_shift(parts, &neck, 0.018, 0.030 * s, 0xF7E7A8);
            for i in [3, 5, 11, 13] {
                parts.push(ball(neck.on(i, 0.050 * s), Vec3::splat(0.018 * s), 0xF2A0B8));
            }
        }
        11 => {
            band(parts, &neck, 0.016, 0xE8D2B0);
            for i in 0..AROUND {
                parts.push(ball(neck.on(i, 0.058 * s), Vec3::splat(0.038 * s), 0xFFFCF6));
                parts.push(ball(neck.on(i, 0.062 * s), Vec3::splat(0.012 * s), 0xF7F1EA));
            }
        }
        12 => {
            band(parts, &neck, 0.014, 0xC4A574);
            const BEAD: [u32; 4] = [0xF4B6C2, 0xA9D4F5, 0xB7E4C7, 0xF6E27A];
            for i in 0..AROUND {
                parts.push(ball(neck.on(i, 0.060 * s), Vec3::splat(0.040 * s), BEAD[i % 4]));
            }
        }
        13 => {
            band(parts, &neck, 0.058, hex);
            band_shift(parts, &neck, 0.016, 0.0, 0x8E6A4A);
            buckle_at(parts, b, &neck, 0xF0D36A);
        }
        14 => {
            band(parts, &neck, 0.046, hex);
            for i in 0..AROUND {
                if i.is_multiple_of(2) {
                    continue;
                }
                let base = neck.on(i, 0.034 * s);
                let tip = neck.on(i, 0.165 * s);
                parts.push(cone(base, tip, 0.034 * s, 0.012 * s, 0xF7F1EA));
                parts.push(ball(tip, Vec3::splat(0.018 * s), 0xF4B6C2));
            }
        }
        15 => {
            band(parts, &neck, 0.014, 0x6E7A88);
            for i in 0..AROUND {
                let at = neck.on(i, 0.054 * s);
                let tangent = neck.lean * vec3(-turned(i).y, turned(i).x, 0.0);
                let q = Quat::from_rotation_arc(Vec3::Z, tangent.normalize_or_zero());
                parts.push(ring(at, q, 0.048 * s, 0.016 * s, 0xE8EEF4));
            }
        }
        16 => {
            band(parts, &neck, 0.028, hex);
            for i in 0..AROUND {
                let low = neck.on(i, 0.070 * s) - neck.along() * 0.064 * s;
                parts.push(ball(low, vec3(0.046 * s, 0.046 * s, 0.032 * s), 0xFFF6EA));
                parts.push(ball(
                    neck.on(i, 0.048 * s) + neck.along() * 0.030 * s,
                    Vec3::splat(0.024 * s),
                    hex,
                ));
            }
        }
        17 => {
            band(parts, &neck, 0.012, 0xE8C98A);
            const BEAD: [u32; 3] = [0xF7F1EA, 0xF4B6C2, 0xE6C35C];
            for i in 0..AROUND {
                parts.push(ball(neck.on(i, 0.040 * s), Vec3::splat(0.028 * s), BEAD[i % 3]));
            }
        }
        18 => {
            band(parts, &neck, 0.046, hex);
            bow(parts, b, &neck, 0xF2A0B8, 0xFFF6EA);
        }
        19 => {
            for i in 0..AROUND {
                parts.push(ball(neck.on(i, 0.040 * s), Vec3::splat(0.050 * s), hex));
                parts.push(ball(
                    neck.on(i, 0.062 * s) + neck.along() * 0.016 * s,
                    Vec3::splat(0.028 * s),
                    0xF7F1EA,
                ));
            }
        }
        20 => {
            band(parts, &neck, 0.046, hex);
            let at = proud(b, &neck);
            parts.push(ball(at, vec3(0.05 * s, 0.12 * s, 0.13 * s), 0xF7E7C8));
            parts.push(ball(at + vec3(0.03, 0.0, 0.0), vec3(0.04 * s, 0.09 * s, 0.10 * s), 0xF4B6C2));
            parts.push(ball(at + vec3(0.05, 0.0, 0.01 * s), Vec3::splat(0.045 * s), 0xFFF6EA));
        }
        _ => {
            band(parts, &neck, 0.056, hex);
            band_shift(parts, &neck, 0.018, 0.032 * s, 0x5A0A14);
            for i in [3, 5, 11, 13] {
                parts.push(ball(neck.on(i, 0.062 * s), Vec3::splat(0.022 * s), 0xF7E7A8));
            }
        }
    }
}
