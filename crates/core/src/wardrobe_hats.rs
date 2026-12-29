use crate::anatomy::*;
use crate::model::field;
use crate::sdf::Shape;
use crate::wear::trunk;
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

fn part(shape: Shape, hex: u32) -> Part {
    part_k(shape, hex, 0.022)
}

fn part_k(shape: Shape, hex: u32, k: f32) -> Part {
    Part { bone: HEAD, shape, paint: Paint::Fixed(rgb(hex)), k }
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

fn ring(c: Vec3, major: f32, minor: f32, hex: u32) -> Part {
    part(Shape::Ring { c, q: Quat::IDENTITY, major, minor }, hex)
}

fn ring_q(c: Vec3, q: Quat, major: f32, minor: f32, hex: u32) -> Part {
    part(Shape::Ring { c, q, major, minor }, hex)
}

fn sit(bare: &[Part], from: Vec3, dir: Vec3, extra: f32) -> Vec3 {
    let dir = dir.normalize_or_zero();
    let mut r = 0.01;
    while r < 0.7 && field(bare, from + dir * r) < 0.0 {
        r += 0.006;
    }
    from + dir * (r + extra)
}

fn daisy(parts: &mut Vec<Part>, at: Vec3, size: f32, petal: u32, heart: u32) {
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU;
        let out = vec3(a.cos(), a.sin(), 0.18);
        parts.push(ball(at + out * size * 0.62, vec3(size * 0.34, size * 0.34, size * 0.18), petal));
    }
    parts.push(ball(at + Vec3::Z * size * 0.12, Vec3::splat(size * 0.28), heart));
}

fn leaf(parts: &mut Vec<Part>, at: Vec3, dir: Vec3, size: f32, hex: u32) {
    let dir = dir.normalize_or_zero();
    let q = Quat::from_rotation_arc(Vec3::X, dir);
    parts.push(ball_q(at, vec3(size * 0.72, size * 0.28, size * 0.12), q, hex));
}

fn heart(parts: &mut Vec<Part>, at: Vec3, size: f32, hex: u32) {
    let k = 0.010;
    parts.push(part_k(
        Shape::Ball {
            c: at + vec3(size * 0.10, size * 0.34, size * 0.28),
            r: Vec3::splat(size * 0.42),
            q: Quat::IDENTITY,
        },
        hex,
        k,
    ));
    parts.push(part_k(
        Shape::Ball {
            c: at + vec3(size * 0.10, -size * 0.34, size * 0.28),
            r: Vec3::splat(size * 0.42),
            q: Quat::IDENTITY,
        },
        hex,
        k,
    ));
    parts.push(part_k(
        Shape::Cone {
            a: at + vec3(size * 0.08, 0.0, size * 0.10),
            b: at + vec3(size * 0.02, 0.0, -size * 0.78),
            ra: size * 0.50,
            rb: size * 0.04,
            flat: Vec3::X,
            squash: 1.0,
        },
        hex,
        k,
    ));
}

pub(crate) fn dress(parts: &mut Vec<Part>, b: &Blueprint, design: u8, hex: u32) {
    let hr = b.head_radius;
    let span = hr.x.max(hr.y).max(hr.z);
    let grow = if b.swim.is_some() { 1.0 } else { (0.188 / span.max(0.04)).clamp(1.0, 1.30) };
    let wide = span * 1.22 * grow;
    let tall = hr.z.max(span * 0.82) * grow;
    let bare = trunk(b);
    let mut crown = sit(&bare, b.head_centre, Vec3::Z, span * 0.08) + vec3(-0.018 * hr.x, 0.0, 0.0);
    let skull = b.head_centre.z + hr.z + span * 0.06;
    if crown.z > skull {
        crown.z = skull;
    }
    let side = sit(&bare, b.head_centre, vec3(0.12, 0.92, 0.42), span * 0.05);
    match design {
        1 => {
            let tilt = Quat::from_rotation_y(0.42);
            let at = crown + vec3(-wide * 0.02, hr.y * 0.04, tall * 0.12);
            parts.push(ball_q(at, vec3(wide * 0.70, hr.y * 0.66, tall * 0.11), tilt, hex));
            parts.push(ring(at - Vec3::Z * tall * 0.02, wide * 0.50, wide * 0.07, 0xE7A0C0));
            parts.push(cone(
                at + Vec3::Z * tall * 0.08,
                at + vec3(-wide * 0.08, 0.0, tall * 0.30),
                wide * 0.06,
                wide * 0.035,
                hex,
            ));
            parts.push(ball(at + vec3(-wide * 0.08, 0.0, tall * 0.34), Vec3::splat(wide * 0.10), 0xE7A0C0));
        }
        2 => {
            parts.push(ring(crown, wide * 0.50, wide * 0.09, hex));
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU;
                let out = vec3(a.cos(), a.sin(), 0.0);
                let low = crown + out * wide * 0.50;
                let high = crown + out * wide * 0.58 + Vec3::Z * tall * 0.58;
                parts.push(cone(low, high, wide * 0.13, wide * 0.04, hex));
                parts.push(ball(high + Vec3::Z * tall * 0.05, Vec3::splat(wide * 0.09), 0xF2A0B8));
            }
        }
        3 => {
            parts.push(ring(crown, wide * 0.52, wide * 0.08, hex));
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU;
                let at = crown + vec3(a.cos() * wide * 0.52, a.sin() * wide * 0.52, tall * 0.10);
                daisy(parts, at, wide * 0.30, 0xFFF6EA, 0xF6E27A);
            }
        }
        4 => {
            parts.push(ball(crown - Vec3::Z * tall * 0.10, vec3(hr.x * 0.86, hr.y * 0.80, tall * 0.62), hex));
            parts.push(ring(crown - Vec3::Z * tall * 0.06, wide * 0.64, wide * 0.11, 0xF4E285));
            parts.push(ball(crown + Vec3::Z * tall * 0.52, Vec3::splat(wide * 0.20), 0xF4E285));
        }
        5 => {
            parts.push(ball(crown - Vec3::Z * tall * 0.02, vec3(wide * 0.98, hr.y * 0.94, tall * 0.07), hex));
            parts.push(ball(crown + Vec3::Z * tall * 0.20, vec3(wide * 0.50, hr.y * 0.48, tall * 0.28), hex));
            parts.push(ring(crown + Vec3::Z * tall * 0.06, wide * 0.52, wide * 0.08, 0xE8A0B0));
        }
        6 => {
            parts.push(ball(crown, vec3(wide * 0.82, hr.y * 0.78, tall * 0.08), hex));
            parts.push(cone(crown, crown + Vec3::Z * tall * 1.18, wide * 0.52, wide * 0.07, hex));
            parts.push(ball(
                crown + vec3(wide * 0.42, wide * 0.06, tall * 0.28),
                Vec3::splat(wide * 0.16),
                0xF6E27A,
            ));
            parts.push(ball(
                crown + vec3(wide * 0.30, -wide * 0.10, tall * 0.56),
                Vec3::splat(wide * 0.14),
                0xF6E27A,
            ));
            parts.push(ball(crown + Vec3::Z * tall * 1.22, Vec3::splat(wide * 0.16), 0xF6E27A));
        }
        7 => {
            parts.push(ball(crown - Vec3::Z * tall * 0.02, vec3(wide * 0.98, hr.y * 0.94, tall * 0.08), hex));
            parts.push(cone(
                crown - Vec3::Z * tall * 0.04,
                crown + Vec3::Z * tall * 0.36,
                wide * 0.66,
                wide * 0.58,
                hex,
            ));
            for s in [1.0, -1.0] {
                let eye = crown + vec3(wide * 0.50, hr.y * 0.24 * s, tall * 0.40);
                parts.push(ball(eye, Vec3::splat(wide * 0.24), 0xF7F4EE));
                parts.push(ball(
                    eye + vec3(wide * 0.12, 0.0, wide * 0.02),
                    Vec3::splat(wide * 0.10),
                    0x41335A,
                ));
            }
        }
        8 => {
            parts.push(ring(crown + Vec3::Z * tall * 0.04, wide * 0.46, wide * 0.08, 0xE8D39A));
            parts.push(cone(crown, crown + Vec3::Z * tall * 0.46, wide * 0.40, wide * 0.44, hex));
            parts.push(ball(crown + Vec3::Z * tall * 0.78, vec3(wide * 0.54, hr.y * 0.52, tall * 0.40), hex));
            parts.push(ball(
                crown + vec3(wide * 0.18, hr.y * 0.14, tall * 0.90),
                Vec3::splat(wide * 0.30),
                hex,
            ));
            parts.push(ball(
                crown + vec3(-wide * 0.14, -hr.y * 0.12, tall * 0.86),
                Vec3::splat(wide * 0.28),
                hex,
            ));
        }
        9 => {
            parts.push(cone(crown, crown + Vec3::Z * tall * 0.28, wide * 0.46, wide * 0.36, hex));
            parts.push(cone(
                crown + Vec3::Z * tall * 0.32,
                crown + Vec3::Z * tall * 0.58,
                wide * 0.34,
                wide * 0.26,
                0xFAC05E,
            ));
            parts.push(cone(
                crown + Vec3::Z * tall * 0.62,
                crown + Vec3::Z * tall * 1.08,
                wide * 0.24,
                wide * 0.07,
                0x3FA7D6,
            ));
            parts.push(ball(crown + Vec3::Z * tall * 1.16, Vec3::splat(wide * 0.15), 0xEE6352));
        }
        10 => {
            let c = side + vec3(0.0, wide * 0.04, tall * 0.08);
            parts.push(cone(c, c + vec3(0.0, wide * 0.50, tall * 0.16), wide * 0.12, wide * 0.28, hex));
            parts.push(cone(c, c + vec3(0.0, -wide * 0.50, tall * 0.18), wide * 0.12, wide * 0.28, hex));
            parts.push(ball(c + vec3(wide * 0.08, 0.0, tall * 0.04), Vec3::splat(wide * 0.18), 0xFFD1DE));
        }
        11 => {
            parts.push(cone(
                crown + vec3(wide * 0.10, 0.0, -tall * 0.10),
                crown + vec3(wide * 0.06, 0.0, tall * 0.24),
                wide * 0.30,
                wide * 0.34,
                0xF3E0C4,
            ));
            parts.push(ball(crown + Vec3::Z * tall * 0.30, vec3(wide * 0.84, hr.y * 0.80, tall * 0.38), hex));
            parts.push(ball(
                crown + vec3(wide * 0.56, hr.y * 0.14, tall * 0.40),
                Vec3::splat(wide * 0.18),
                0xFFF6EA,
            ));
            parts.push(ball(
                crown + vec3(-wide * 0.18, -hr.y * 0.20, tall * 0.46),
                Vec3::splat(wide * 0.11),
                0xFFF6EA,
            ));
            parts.push(ball(
                crown + vec3(wide * 0.04, -hr.y * 0.28, tall * 0.40),
                Vec3::splat(wide * 0.10),
                0xFFF6EA,
            ));
            parts.push(ball(
                crown + vec3(-wide * 0.08, hr.y * 0.26, tall * 0.42),
                Vec3::splat(wide * 0.09),
                0xFFF6EA,
            ));
        }
        12 => {
            parts.push(ball(crown, vec3(wide * 0.42, hr.y * 0.40, tall * 0.12), hex));
            for s in [1.0, -1.0] {
                let base = crown + vec3(-hr.x * 0.02, hr.y * 0.24 * s, tall * 0.08);
                parts.push(ball(
                    base + Vec3::Z * tall * 0.78,
                    vec3(wide * 0.15, wide * 0.12, tall * 0.78),
                    hex,
                ));
                parts.push(ball(
                    base + vec3(wide * 0.04, 0.0, tall * 0.74),
                    vec3(wide * 0.08, wide * 0.06, tall * 0.52),
                    0xF2A0B8,
                ));
            }
        }
        13 => {
            parts.push(ball(crown - Vec3::Z * tall * 0.04, vec3(hr.x * 0.78, hr.y * 0.74, tall * 0.40), hex));
            parts.push(ring(crown - Vec3::Z * tall * 0.02, wide * 0.58, wide * 0.08, 0xF7F1EA));
            parts.push(cone(
                crown + Vec3::Z * tall * 0.22,
                crown + vec3(-wide * 0.06, hr.y * 1.02, tall * 0.06),
                wide * 0.30,
                wide * 0.10,
                hex,
            ));
            parts.push(ball(
                crown + vec3(-wide * 0.08, hr.y * 1.14, tall * 0.00),
                Vec3::splat(wide * 0.24),
                0xFFF6EA,
            ));
        }
        14 => {
            parts.push(ball(crown, vec3(wide * 0.92, hr.y * 0.88, tall * 0.08), hex));
            parts.push(ball(crown + Vec3::Z * tall * 0.28, vec3(wide * 0.48, hr.y * 0.40, tall * 0.36), hex));
            parts.push(ball(
                crown + vec3(0.0, 0.0, tall * 0.50),
                vec3(wide * 0.22, hr.y * 0.18, tall * 0.12),
                hex,
            ));
            parts.push(ring(crown + Vec3::Z * tall * 0.10, wide * 0.50, wide * 0.07, 0x8E5A3A));
        }
        15 => {
            parts.push(ball(crown + Vec3::Z * tall * 0.16, vec3(wide * 0.62, hr.y * 0.58, tall * 0.42), hex));
            for i in 0..4 {
                let a = i as f32 / 4.0 * TAU + 0.4;
                let at = crown + vec3(a.cos() * wide * 0.28, a.sin() * wide * 0.28, tall * 0.16);
                parts.push(ball(at, vec3(wide * 0.28, wide * 0.26, tall * 0.34), hex));
            }
            parts.push(cone(
                crown + Vec3::Z * tall * 0.52,
                crown + vec3(wide * 0.04, 0.0, tall * 0.96),
                wide * 0.14,
                wide * 0.08,
                0x7A9A4A,
            ));
            leaf(
                parts,
                crown + vec3(wide * 0.22, 0.0, tall * 0.78),
                vec3(0.8, 0.2, 0.4),
                wide * 0.34,
                0x8FBF5A,
            );
        }
        16 => {
            let at = crown + Vec3::Z * (tall * 0.42);
            parts.push(ring_q(
                at,
                Quat::from_rotation_x(0.42),
                (wide * 0.36).max(0.105),
                (wide * 0.10).max(0.030),
                0xF6E27A,
            ));
        }
        17 => {
            parts.push(ball(crown + Vec3::Z * tall * 0.24, vec3(wide * 0.42, hr.y * 0.40, tall * 0.40), hex));
            parts.push(ball_q(
                crown + vec3(wide * 0.70, 0.0, tall * 0.30),
                vec3(wide * 0.52, hr.y * 0.34, tall * 0.07),
                Quat::from_rotation_y(-0.48),
                hex,
            ));
            parts.push(ball_q(
                crown + vec3(-wide * 0.58, 0.0, tall * 0.36),
                vec3(wide * 0.44, hr.y * 0.30, tall * 0.07),
                Quat::from_rotation_y(0.55),
                hex,
            ));
            for s in [1.0, -1.0] {
                parts.push(ball_q(
                    crown + vec3(wide * 0.06, hr.y * 0.78 * s, tall * 0.48),
                    vec3(wide * 0.46, wide * 0.30, tall * 0.07),
                    Quat::from_rotation_x(s * 0.72),
                    hex,
                ));
            }
            parts.push(ring(crown + Vec3::Z * tall * 0.12, wide * 0.50, wide * 0.08, 0xF0D36A));
            parts.push(ball(crown + vec3(wide * 0.40, 0.0, tall * 0.40), Vec3::splat(wide * 0.20), 0xF7F4EE));
            parts.push(ball(
                crown + vec3(wide * 0.52, wide * 0.06, tall * 0.46),
                Vec3::splat(wide * 0.055),
                0x41335A,
            ));
            parts.push(ball(
                crown + vec3(wide * 0.52, -wide * 0.06, tall * 0.46),
                Vec3::splat(wide * 0.055),
                0x41335A,
            ));
            parts.push(ball(
                crown + vec3(wide * 0.50, 0.0, tall * 0.30),
                vec3(wide * 0.07, wide * 0.10, wide * 0.05),
                0x41335A,
            ));
        }
        18 => {
            parts.push(cone(
                crown + Vec3::Z * tall * 0.06,
                crown + Vec3::Z * tall * 0.64,
                wide * 0.20,
                wide * 0.40,
                0xE8C98A,
            ));
            parts.push(ball(crown + Vec3::Z * tall * 0.80, vec3(wide * 0.44, hr.y * 0.42, tall * 0.34), hex));
            parts.push(ball(
                crown + Vec3::Z * tall * 1.16,
                vec3(wide * 0.36, hr.y * 0.34, tall * 0.28),
                0xF7F4EE,
            ));
            parts.push(ball(crown + Vec3::Z * tall * 1.42, Vec3::splat(wide * 0.15), 0xE4576A));
        }
        19 => {
            parts.push(ring(crown, wide * 0.50, wide * 0.08, hex));
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU;
                let out = vec3(a.cos(), a.sin(), 0.35);
                leaf(parts, crown + out * wide * 0.48, out, wide * 0.28, hex);
            }
        }
        20 => {
            parts.push(ball(crown + Vec3::Z * tall * 0.18, vec3(wide * 0.42, hr.y * 0.40, tall * 0.28), hex));
            parts.push(ball(
                crown + vec3(wide * 0.32, hr.y * 0.16, tall * 0.22),
                Vec3::splat(wide * 0.30),
                hex,
            ));
            parts.push(ball(
                crown + vec3(-wide * 0.28, -hr.y * 0.14, tall * 0.24),
                Vec3::splat(wide * 0.28),
                hex,
            ));
            parts.push(ball(
                crown + vec3(wide * 0.06, -hr.y * 0.26, tall * 0.38),
                Vec3::splat(wide * 0.26),
                0xF7F4EE,
            ));
            parts.push(ball(
                crown + vec3(-wide * 0.04, hr.y * 0.22, tall * 0.40),
                Vec3::splat(wide * 0.24),
                0xF7F4EE,
            ));
        }
        21 => {
            parts.push(ball(crown, vec3(wide * 0.86, hr.y * 0.82, tall * 0.08), hex));
            parts.push(cone(
                crown + Vec3::Z * tall * 0.04,
                crown + Vec3::Z * tall * 0.78,
                wide * 0.42,
                wide * 0.42,
                hex,
            ));
            parts.push(ring(crown + Vec3::Z * tall * 0.16, wide * 0.44, wide * 0.07, 0xC45A78));
        }
        22 => {
            parts.push(ball(crown + Vec3::Z * tall * 0.22, vec3(wide * 0.54, hr.y * 0.52, tall * 0.30), hex));
            parts.push(ball(
                crown + vec3(wide * 0.46, 0.0, -tall * 0.02),
                vec3(wide * 0.40, hr.y * 0.44, tall * 0.08),
                0xF7F1EA,
            ));
            parts.push(ring(crown + Vec3::Z * tall * 0.06, wide * 0.54, wide * 0.07, 0xF7F1EA));
            parts.push(cone(
                crown + vec3(-wide * 0.18, hr.y * 0.18, tall * 0.08),
                crown + vec3(-wide * 0.26, hr.y * 0.40, -tall * 0.22),
                wide * 0.06,
                wide * 0.04,
                hex,
            ));
        }
        23 => {
            parts.push(ball(crown - Vec3::Z * tall * 0.02, vec3(hr.x * 0.58, hr.y * 0.54, tall * 0.20), hex));
            let tilt = Quat::from_rotation_z(0.62);
            parts.push(ball_q(
                crown + Vec3::Z * tall * 0.34,
                vec3(wide * 1.02, wide * 1.02, tall * 0.055),
                tilt,
                hex,
            ));
            parts.push(ball(crown + Vec3::Z * tall * 0.40, Vec3::splat(wide * 0.10), 0xF0D36A));
            parts.push(cone(
                crown + vec3(wide * 0.62, wide * 0.18, tall * 0.34),
                crown + vec3(wide * 0.70, wide * 0.22, -tall * 0.18),
                wide * 0.045,
                wide * 0.035,
                0xF0D36A,
            ));
            parts.push(ball(
                crown + vec3(wide * 0.72, wide * 0.22, -tall * 0.28),
                Vec3::splat(wide * 0.14),
                0xF0D36A,
            ));
        }
        24 => {
            let at = side + Vec3::Z * tall * 0.12;
            daisy(parts, at, (wide * 0.50).max(0.118), hex, 0xF6E27A);
            leaf(
                parts,
                at + vec3(-wide * 0.06, wide * 0.24, -tall * 0.02),
                vec3(0.15, 0.95, 0.2),
                wide * 0.30,
                0x8FBF5A,
            );
            leaf(
                parts,
                at + vec3(-wide * 0.04, -wide * 0.20, -tall * 0.04),
                vec3(0.1, -0.95, 0.15),
                wide * 0.26,
                0x7A9A4A,
            );
        }
        25 => {
            parts.push(ring_q(
                crown + Vec3::Z * tall * 0.28,
                Quat::from_rotation_x(0.12),
                wide * 0.56,
                wide * 0.08,
                hex,
            ));
            for s in [1.0, -1.0] {
                let cup = sit(&bare, b.head_centre, vec3(0.02, s, 0.08), span * 0.06);
                parts.push(ball(cup, vec3(wide * 0.24, wide * 0.34, wide * 0.34), hex));
                parts.push(ball(
                    cup + vec3(wide * 0.04, s * wide * 0.08, 0.0),
                    vec3(wide * 0.10, wide * 0.12, wide * 0.16),
                    0xF7F1EA,
                ));
            }
        }
        26 => {
            parts.push(ring(crown + Vec3::Z * tall * 0.04, wide * 0.46, wide * 0.07, hex));
            for i in 0i32..5 {
                let a = (i as f32 - 2.0) * 0.40;
                let rise = tall * (0.22 + (2 - i.abs_diff(2)) as f32 * 0.16);
                let low = crown + vec3(wide * 0.10, a.sin() * wide * 0.40, tall * 0.08);
                let high = crown + vec3(wide * 0.12, a.sin() * wide * 0.42, rise);
                parts.push(cone(low, high, wide * 0.08, wide * 0.03, hex));
                parts.push(ball(high + Vec3::Z * tall * 0.04, Vec3::splat(wide * 0.09), 0xF2A0B8));
            }
        }
        27 => {
            parts.push(ring(crown + Vec3::Z * tall * 0.06, wide * 0.56, wide * 0.10, hex));
            parts.push(ball(
                crown + vec3(wide * 0.52, 0.0, -tall * 0.06),
                vec3(wide * 0.52, hr.y * 0.72, tall * 0.10),
                0xF0C85A,
            ));
        }
        28 => {
            parts.push(ball(
                crown + vec3(-hr.x * 0.22, 0.0, tall * 0.08),
                vec3(hr.x * 0.74, hr.y * 0.80, tall * 0.50),
                hex,
            ));
            parts.push(cone(
                crown + vec3(-hr.x * 0.22, 0.0, tall * 0.36),
                crown + vec3(-hr.x * 0.48, 0.0, tall * 0.82),
                wide * 0.26,
                wide * 0.08,
                hex,
            ));
            parts.push(ring_q(
                crown + vec3(hr.x * 0.18, 0.0, -tall * 0.10),
                Quat::from_rotation_y(1.05),
                wide * 0.48,
                wide * 0.09,
                0xF7F1EA,
            ));
            parts.push(cone(
                crown + vec3(hr.x * 0.22, hr.y * 0.30, -tall * 0.18),
                crown + vec3(hr.x * 0.26, hr.y * 0.32, -tall * 0.58),
                wide * 0.05,
                wide * 0.04,
                0xF7F1EA,
            ));
            parts.push(cone(
                crown + vec3(hr.x * 0.22, -hr.y * 0.30, -tall * 0.18),
                crown + vec3(hr.x * 0.26, -hr.y * 0.32, -tall * 0.58),
                wide * 0.05,
                wide * 0.04,
                0xF7F1EA,
            ));
        }
        29 => {
            parts.push(ball(
                crown + Vec3::Z * tall * 0.12,
                vec3(wide * 0.50, hr.y * 0.46, tall * 0.46),
                0x6FA86A,
            ));
            parts.push(ball(
                crown + vec3(wide * 0.22, 0.0, tall * 0.08),
                vec3(wide * 0.42, hr.y * 0.40, tall * 0.28),
                0x6FA86A,
            ));
            parts.push(ball(
                crown + vec3(wide * 0.36, 0.0, tall * 0.14),
                vec3(wide * 0.22, hr.y * 0.38, tall * 0.32),
                hex,
            ));
            parts.push(ball(crown + vec3(wide * 0.50, 0.0, tall * 0.14), Vec3::splat(wide * 0.20), 0x8E5A3A));
        }
        30 => {
            parts.push(cone(
                crown - Vec3::Z * tall * 0.08,
                crown + Vec3::Z * tall * 0.42,
                wide * 0.11,
                wide * 0.11,
                0xE8C98A,
            ));
            parts.push(ball(crown + Vec3::Z * tall * 0.86, vec3(wide * 0.46, hr.y * 0.34, tall * 0.62), hex));
            parts.push(ball(
                crown + Vec3::Z * tall * 1.36,
                vec3(wide * 0.40, hr.y * 0.30, tall * 0.22),
                0xF7F4EE,
            ));
        }
        31 => {
            parts.push(ring(crown - Vec3::Z * tall * 0.02, wide * 0.46, wide * 0.07, hex));
            for s in [1.0, -1.0] {
                let ear = sit(&bare, b.head_centre, vec3(0.04, s * 0.78, 0.68), span * 0.02);
                parts.push(ball(ear + Vec3::Z * tall * 0.22, Vec3::splat(wide * 0.42), hex));
                parts.push(ball(
                    ear + vec3(wide * 0.20, 0.0, tall * 0.20),
                    Vec3::splat(wide * 0.24),
                    0xF3D2B0,
                ));
            }
        }
        32 => {
            parts.push(ball(crown, vec3(wide * 0.34, hr.y * 0.32, tall * 0.12), 0xF7D6E4));
            parts.push(cone(crown, crown + Vec3::Z * tall * 0.52, wide * 0.20, wide * 0.14, hex));
            parts.push(cone(
                crown + Vec3::Z * tall * 0.52,
                crown + Vec3::Z * tall * 1.04,
                wide * 0.14,
                wide * 0.09,
                0xF0D36A,
            ));
            parts.push(cone(
                crown + Vec3::Z * tall * 1.04,
                crown + Vec3::Z * tall * 1.62,
                wide * 0.09,
                wide * 0.02,
                hex,
            ));
            daisy(
                parts,
                crown + vec3(wide * 0.18, hr.y * 0.12, tall * 0.08),
                wide * 0.22,
                0xF7D6E4,
                0xF6E27A,
            );
        }
        33 => {
            parts.push(ball(crown - Vec3::Z * tall * 0.06, vec3(hr.x * 0.78, hr.y * 0.74, tall * 0.42), hex));
            parts.push(ball(
                crown + vec3(wide * 0.18, 0.0, tall * 0.10),
                vec3(wide * 0.28, hr.y * 0.26, tall * 0.28),
                0xF6E27A,
            ));
            parts.push(ball(crown + Vec3::Z * tall * 0.42, Vec3::splat(wide * 0.10), 0xF0D36A));
            parts.push(ball(
                crown + Vec3::Z * tall * 0.50,
                vec3(wide * 0.62, wide * 0.10, tall * 0.05),
                0xEE6352,
            ));
            parts.push(ball(
                crown + Vec3::Z * tall * 0.50,
                vec3(wide * 0.10, wide * 0.62, tall * 0.05),
                0x3FA7D6,
            ));
        }
        34 => {
            parts.push(ring(crown, wide * 0.54, wide * 0.10, 0xF7F1EA));
            parts.push(cone(
                crown + Vec3::Z * tall * 0.04,
                crown + vec3(-hr.x * 0.42, 0.0, tall * 0.78),
                wide * 0.48,
                wide * 0.08,
                hex,
            ));
            parts.push(ball(
                crown + vec3(-hr.x * 0.50, 0.0, tall * 0.74),
                Vec3::splat(wide * 0.18),
                0xF7F1EA,
            ));
        }
        35 => {
            parts.push(ball(crown, vec3(wide * 0.88, hr.y * 0.84, tall * 0.08), hex));
            parts.push(cone(
                crown,
                crown + vec3(-hr.x * 0.18, 0.0, tall * 1.12),
                wide * 0.42,
                wide * 0.05,
                hex,
            ));
            parts.push(ring(crown + Vec3::Z * tall * 0.10, wide * 0.44, wide * 0.07, 0xF0D36A));
            parts.push(ball(
                crown + vec3(wide * 0.18, 0.0, tall * 0.12),
                vec3(wide * 0.12, wide * 0.10, wide * 0.08),
                0xF0D36A,
            ));
        }
        36 => {
            parts.push(ball(crown + Vec3::Z * tall * 0.08, vec3(wide * 0.74, hr.y * 0.70, tall * 0.13), hex));
            parts.push(ball(
                crown + Vec3::Z * tall * 0.28,
                vec3(wide * 0.70, hr.y * 0.66, tall * 0.13),
                0xF3E0C4,
            ));
            parts.push(ball(crown + Vec3::Z * tall * 0.48, vec3(wide * 0.66, hr.y * 0.62, tall * 0.13), hex));
            parts.push(ball(
                crown + vec3(wide * 0.12, 0.0, tall * 0.70),
                vec3(wide * 0.30, wide * 0.30, tall * 0.12),
                0xF6E27A,
            ));
            parts.push(cone(
                crown + vec3(wide * 0.30, 0.0, tall * 0.52),
                crown + vec3(wide * 0.38, 0.0, tall * 0.10),
                wide * 0.08,
                wide * 0.05,
                0xC47A3A,
            ));
        }
        37 => {
            parts.push(ball(crown, vec3(wide * 0.94, hr.y * 0.90, tall * 0.08), hex));
            parts.push(ball(crown + Vec3::Z * tall * 0.34, vec3(wide * 0.54, hr.y * 0.52, tall * 0.50), hex));
            parts.push(ring(crown + Vec3::Z * tall * 0.10, wide * 0.54, wide * 0.08, 0x8E5A3A));
        }
        38 => {
            parts.push(ball(crown - Vec3::Z * tall * 0.04, vec3(hr.x * 0.82, hr.y * 0.78, tall * 0.42), hex));
            parts.push(ball(
                crown + vec3(hr.x * 0.28, 0.0, -tall * 0.10),
                vec3(wide * 0.42, hr.y * 0.70, tall * 0.10),
                hex,
            ));
            daisy(parts, side + Vec3::Z * tall * 0.08, wide * 0.40, 0xFFF6EA, 0xF6E27A);
            parts.push(ball(
                crown + vec3(-wide * 0.10, hr.y * 0.42, -tall * 0.08),
                Vec3::splat(wide * 0.12),
                0xF2A0B8,
            ));
        }
        39 => {
            parts.push(ball(crown + Vec3::Z * tall * 0.06, vec3(wide * 0.78, hr.y * 0.74, tall * 0.28), hex));
            parts.push(ball(crown + Vec3::Z * tall * 0.32, vec3(wide * 0.62, hr.y * 0.58, tall * 0.30), hex));
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU;
                let at = crown + vec3(a.cos() * wide * 0.50, a.sin() * wide * 0.48, tall * 0.28);
                parts.push(cone(at, crown + Vec3::Z * tall * 0.70, wide * 0.13, wide * 0.05, 0xE8C98A));
            }
            parts.push(ball(crown + Vec3::Z * tall * 0.72, Vec3::splat(wide * 0.20), 0xE8C98A));
            parts.push(ball(crown + Vec3::Z * tall * 0.88, Vec3::splat(wide * 0.12), 0xF6E27A));
        }
        41 => {
            parts.push(ball(crown + Vec3::Z * tall * 0.04, vec3(wide * 0.72, hr.y * 0.68, tall * 0.22), hex));
            parts.push(ring(crown, wide * 0.62, wide * 0.08, 0x5A0A14));
            parts.push(ball(crown + Vec3::Z * tall * 0.28, Vec3::splat(wide * 0.12), 0xF7F1EA));
        }
        _ => {
            parts.push(ball(crown, vec3(wide * 0.34, hr.y * 0.32, tall * 0.12), hex));
            for s in [1.0, -1.0] {
                let tip = crown + vec3(wide * 0.04, hr.y * 0.38 * s, tall * 1.18);
                parts.push(cone(
                    crown + vec3(0.0, hr.y * 0.10 * s, tall * 0.08),
                    tip,
                    wide * 0.06,
                    wide * 0.045,
                    hex,
                ));
                heart(parts, tip, wide * 0.58, 0xF4B6C2);
            }
        }
    }
}
