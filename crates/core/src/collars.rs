use crate::anatomy::*;
use crate::model::field;
use crate::sdf::Shape;
use crate::wardrobe::{charm_colour, tag_colour};
use crate::wear::{neck_lean, snug, trunk, turned};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

fn part(bone: usize, shape: Shape, hex: u32) -> Part {
    Part { bone, shape, paint: Paint::Fixed(rgb(hex)), k: 0.022 }
}

fn ball(bone: usize, c: Vec3, r: Vec3, hex: u32) -> Part {
    part(bone, Shape::Ball { c, r, q: Quat::IDENTITY }, hex)
}

fn cone(bone: usize, a: Vec3, b: Vec3, ra: f32, rb: f32, hex: u32) -> Part {
    part(bone, Shape::Cone { a, b, ra, rb, flat: Vec3::X, squash: 1.0 }, hex)
}

fn ring(bone: usize, c: Vec3, major: f32, minor: f32, hex: u32) -> Part {
    part(bone, Shape::Ring { c, q: Quat::IDENTITY, major, minor }, hex)
}

pub fn hang(b: &Blueprint) -> Vec3 {
    let (neck, lean) = neck_lean(b);
    let bare = trunk(b);
    let short = (b.spine.atlas - b.spine.neck).length() < 0.09;
    let ring = b.neck_ring;
    let mut reach = snug(&bare, neck, lean, ring)[0];
    let d = turned(0);
    let limit = if b.swim.is_some() {
        ring * 1.48
    } else if short {
        ring * 1.36
    } else {
        ring * 1.7
    };
    while reach < limit && field(&bare, neck + lean * (d * reach)) < 0.0 {
        reach += 0.006;
    }
    reach = reach.min(limit);
    neck + lean * vec3(reach + 0.048, 0.0, -0.034)
}

fn hook(parts: &mut Vec<Part>, at: Vec3, s: f32) {
    parts.push(ring(NECK, at + vec3(0.0, 0.0, s * 0.22), s * 0.10, s * 0.035, 0xE6C35C));
}

pub fn charm(parts: &mut Vec<Part>, b: &Blueprint, design: u8) {
    let at = hang(b);
    let hex = charm_colour(design);
    let s = (b.neck_ring * if b.swim.is_some() { 1.35 } else { 2.05 }).max(0.16);
    hook(parts, at, s);
    match design {
        1 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.06), vec3(s * 0.34, s * 0.34, s * 0.30), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.22),
                at + vec3(0.0, 0.0, -s * 0.40),
                s * 0.28,
                s * 0.16,
                hex,
            ));
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.46), Vec3::splat(s * 0.10), 0xC9A24A));
        }
        2 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.08), vec3(s * 0.28, s * 0.26, s * 0.34), hex));
            parts.push(ball(
                NECK,
                at + vec3(0.0, 0.0, s * 0.16),
                vec3(s * 0.18, s * 0.16, s * 0.08),
                0x7CB87A,
            ));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.10, 0.0, s * 0.22),
                vec3(s * 0.08, s * 0.06, s * 0.10),
                0x7CB87A,
            ));
        }
        3 => {
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, s * 0.10),
                at + vec3(0.0, 0.0, -s * 0.48),
                s * 0.16,
                s * 0.07,
                hex,
            ));
            parts.push(ball(
                NECK,
                at + vec3(0.0, 0.0, s * 0.20),
                vec3(s * 0.08, s * 0.08, s * 0.14),
                0x7CB87A,
            ));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.08, 0.0, s * 0.28),
                vec3(s * 0.05, s * 0.05, s * 0.12),
                0x9ED0A0,
            ));
        }
        4 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.04), Vec3::splat(s * 0.34), hex));
            parts.push(ring(NECK, at + vec3(0.0, 0.0, -s * 0.04), s * 0.22, s * 0.07, 0xF7F1EA));
            parts.push(ring(NECK, at + vec3(0.0, 0.0, -s * 0.04), s * 0.12, s * 0.05, 0xE8D2F0));
        }
        5 => {
            parts.push(ball(
                NECK,
                at + vec3(0.0, s * 0.28, -s * 0.04),
                vec3(s * 0.14, s * 0.30, s * 0.20),
                hex,
            ));
            parts.push(ball(
                NECK,
                at + vec3(0.0, -s * 0.28, -s * 0.04),
                vec3(s * 0.14, s * 0.30, s * 0.20),
                hex,
            ));
            parts.push(ball(
                NECK,
                at + vec3(0.0, s * 0.22, -s * 0.04),
                vec3(s * 0.08, s * 0.16, s * 0.10),
                0xF7D6E4,
            ));
            parts.push(ball(
                NECK,
                at + vec3(0.0, -s * 0.22, -s * 0.04),
                vec3(s * 0.08, s * 0.16, s * 0.10),
                0xF7D6E4,
            ));
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.04), Vec3::splat(s * 0.10), 0xF6E27A));
        }
        6 => {
            parts.push(cone(NECK, at, at + vec3(0.0, s * 0.38, s * 0.06), s * 0.08, s * 0.20, hex));
            parts.push(cone(NECK, at, at + vec3(0.0, -s * 0.38, s * 0.06), s * 0.08, s * 0.20, hex));
            parts.push(cone(NECK, at, at + vec3(0.0, s * 0.16, -s * 0.28), s * 0.07, s * 0.12, hex));
            parts.push(cone(NECK, at, at + vec3(0.0, -s * 0.16, -s * 0.28), s * 0.07, s * 0.12, hex));
            parts.push(ball(NECK, at, Vec3::splat(s * 0.12), 0xFFD1DE));
        }
        7 => {
            parts.push(ball(
                NECK,
                at + vec3(0.0, 0.0, s * 0.14),
                vec3(s * 0.10, s * 0.40, s * 0.10),
                0xF2A0B0,
            ));
            parts.push(ball(NECK, at, vec3(s * 0.10, s * 0.40, s * 0.10), 0xF6E27A));
            parts.push(ball(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.14),
                vec3(s * 0.10, s * 0.40, s * 0.10),
                0xA9D4F5,
            ));
        }
        8 => {
            parts.push(ring(NECK, at + vec3(0.0, 0.0, -s * 0.06), s * 0.26, s * 0.12, hex));
            parts.push(ball(NECK, at + vec3(s * 0.18, s * 0.08, s * 0.04), Vec3::splat(s * 0.07), 0xF7F1EA));
            parts.push(ball(
                NECK,
                at + vec3(-s * 0.10, -s * 0.16, s * 0.02),
                Vec3::splat(s * 0.06),
                0xF2A0B0,
            ));
        }
        9 => {
            parts.push(ball(NECK, at + vec3(0.0, s * 0.16, -s * 0.16), Vec3::splat(s * 0.20), hex));
            parts.push(ball(NECK, at + vec3(0.0, -s * 0.16, -s * 0.16), Vec3::splat(s * 0.20), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, s * 0.18),
                at + vec3(0.0, s * 0.16, -s * 0.02),
                s * 0.045,
                s * 0.045,
                0x7CB87A,
            ));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, s * 0.18),
                at + vec3(0.0, -s * 0.16, -s * 0.02),
                s * 0.045,
                s * 0.045,
                0x7CB87A,
            ));
        }
        10 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.04), Vec3::splat(s * 0.16), hex));
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU - 0.3;
                parts.push(cone(
                    NECK,
                    at + vec3(0.0, 0.0, -s * 0.04),
                    at + vec3(a.cos() * s * 0.08, a.sin() * s * 0.38, -s * 0.04 + a.cos() * s * 0.28),
                    s * 0.09,
                    s * 0.03,
                    hex,
                ));
            }
        }
        _ => {
            parts.push(ball(NECK, at + vec3(0.0, s * 0.12, -s * 0.02), Vec3::splat(s * 0.16), hex));
            parts.push(ball(NECK, at + vec3(0.0, -s * 0.12, -s * 0.02), Vec3::splat(s * 0.16), hex));
            parts.push(cone(NECK, at, at + vec3(0.0, 0.0, -s * 0.32), s * 0.24, s * 0.04, hex));
        }
    }
}

pub fn tag(parts: &mut Vec<Part>, b: &Blueprint, design: u8) {
    let at = hang(b) + vec3(0.012, b.neck_ring * 0.50, -0.018);
    let hex = tag_colour(design);
    let s = (b.neck_ring * if b.swim.is_some() { 1.70 } else { 2.55 }).max(0.20);
    hook(parts, at, s);
    match design {
        1 => {
            parts.push(ball(NECK, at + vec3(0.0, s * 0.14, s * 0.02), Vec3::splat(s * 0.18), hex));
            parts.push(ball(NECK, at + vec3(0.0, -s * 0.14, s * 0.02), Vec3::splat(s * 0.18), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, s * 0.02),
                at + vec3(0.0, 0.0, -s * 0.34),
                s * 0.26,
                s * 0.04,
                hex,
            ));
        }
        2 => {
            parts.push(ball(NECK, at, vec3(s * 0.34, s * 0.12, s * 0.12), hex));
            parts.push(ball(NECK, at + vec3(s * 0.28, s * 0.10, 0.0), Vec3::splat(s * 0.13), hex));
            parts.push(ball(NECK, at + vec3(s * 0.28, -s * 0.10, 0.0), Vec3::splat(s * 0.13), hex));
            parts.push(ball(NECK, at + vec3(-s * 0.28, s * 0.10, 0.0), Vec3::splat(s * 0.13), hex));
            parts.push(ball(NECK, at + vec3(-s * 0.28, -s * 0.10, 0.0), Vec3::splat(s * 0.13), hex));
        }
        3 => {
            parts.push(ball(NECK, at, vec3(s * 0.38, s * 0.14, s * 0.18), hex));
            parts.push(cone(
                NECK,
                at + vec3(-s * 0.28, 0.0, 0.0),
                at + vec3(-s * 0.54, 0.0, 0.0),
                s * 0.16,
                s * 0.04,
                hex,
            ));
            parts.push(ball(NECK, at + vec3(s * 0.18, 0.0, s * 0.04), Vec3::splat(s * 0.06), 0x41335A));
        }
        4 => {
            parts.push(ball(NECK, at, Vec3::splat(s * 0.14), hex));
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU - 0.3;
                parts.push(cone(
                    NECK,
                    at,
                    at + vec3(a.cos() * s * 0.06, a.sin() * s * 0.34, a.cos() * s * 0.26),
                    s * 0.08,
                    s * 0.03,
                    hex,
                ));
            }
        }
        5 => {
            parts.push(ball(NECK, at, vec3(s * 0.30, s * 0.22, s * 0.16), hex));
            parts.push(ball(NECK, at + vec3(s * 0.04, s * 0.18, s * 0.04), Vec3::splat(s * 0.16), hex));
            parts.push(ball(NECK, at + vec3(-s * 0.02, -s * 0.16, s * 0.02), Vec3::splat(s * 0.14), hex));
            parts.push(ball(NECK, at + vec3(s * 0.02, 0.0, s * 0.10), Vec3::splat(s * 0.12), 0xF7F1EA));
        }
        6 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.06), vec3(s * 0.22, s * 0.20, s * 0.12), hex));
            parts.push(ball(NECK, at + vec3(s * 0.04, s * 0.16, s * 0.10), Vec3::splat(s * 0.10), hex));
            parts.push(ball(NECK, at + vec3(s * 0.04, -s * 0.16, s * 0.10), Vec3::splat(s * 0.10), hex));
            parts.push(ball(NECK, at + vec3(-s * 0.02, s * 0.08, s * 0.16), Vec3::splat(s * 0.09), hex));
            parts.push(ball(NECK, at + vec3(-s * 0.02, -s * 0.08, s * 0.16), Vec3::splat(s * 0.09), hex));
        }
        7 => {
            parts.push(ball(NECK, at, vec3(s * 0.28, s * 0.14, s * 0.28), hex));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.12, 0.0, s * 0.04),
                vec3(s * 0.22, s * 0.12, s * 0.22),
                0xF7F1EA,
            ));
        }
        8 => {
            parts.push(ball(NECK, at, Vec3::splat(s * 0.10), hex));
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU + 0.5;
                parts.push(ball(
                    NECK,
                    at + vec3(a.cos() * s * 0.06, a.sin() * s * 0.22, a.cos() * s * 0.18),
                    Vec3::splat(s * 0.14),
                    hex,
                ));
            }
        }
        9 => {
            parts.push(ball(NECK, at, Vec3::splat(s * 0.12), 0xF6E27A));
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU;
                parts.push(ball(
                    NECK,
                    at + vec3(a.cos() * s * 0.05, a.sin() * s * 0.24, a.cos() * s * 0.20),
                    Vec3::splat(s * 0.11),
                    hex,
                ));
            }
        }
        10 => {
            parts.push(ball(NECK, at, vec3(s * 0.26, s * 0.22, s * 0.28), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, s * 0.10),
                at + vec3(0.0, 0.0, s * 0.32),
                s * 0.16,
                s * 0.04,
                0xE6C35C,
            ));
            parts.push(ball(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.04),
                vec3(s * 0.14, s * 0.12, s * 0.10),
                0xF7F1EA,
            ));
        }
        n => tag_shape(parts, at, s, n, hex),
    }
}

fn tag_shape(parts: &mut Vec<Part>, at: Vec3, s: f32, design: u8, hex: u32) {
    let ink = 0x5A4638;
    if design != 14 && design != 21 {
        parts.push(ball(NECK, at + vec3(-s * 0.02, 0.0, 0.0), Vec3::splat(s * 0.34), ink));
    }
    match design {
        11 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.02), vec3(s * 0.22, s * 0.24, s * 0.24), hex));
            parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.16), vec3(s * 0.16, s * 0.18, s * 0.12), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, s * 0.20),
                at + vec3(0.0, 0.0, s * 0.34),
                s * 0.04,
                s * 0.03,
                0x7CB87A,
            ));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.08, 0.0, s * 0.26),
                vec3(s * 0.10, s * 0.04, s * 0.05),
                0x7CB87A,
            ));
        }
        12 => {
            parts.push(ball(NECK, at, vec3(s * 0.28, s * 0.16, s * 0.16), hex));
            parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.02), vec3(s * 0.08, s * 0.17, s * 0.17), ink));
            parts.push(ball(NECK, at + vec3(-s * 0.22, 0.0, 0.0), Vec3::splat(s * 0.10), hex));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.06, s * 0.16, s * 0.10),
                vec3(s * 0.04, s * 0.14, s * 0.08),
                0xF7F1EA,
            ));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.06, -s * 0.16, s * 0.10),
                vec3(s * 0.04, s * 0.14, s * 0.08),
                0xF7F1EA,
            ));
        }
        13 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.04), vec3(s * 0.20, s * 0.22, s * 0.18), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.02),
                at + vec3(0.0, 0.0, -s * 0.22),
                s * 0.16,
                s * 0.24,
                hex,
            ));
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.26), Vec3::splat(s * 0.07), 0xC9A24A));
            parts.push(ring(NECK, at + vec3(0.0, 0.0, s * 0.20), s * 0.08, s * 0.03, 0xC9A24A));
        }
        14 => {
            let s = s * 0.75;
            parts.push(ball(NECK, at, vec3(s * 0.22, s * 0.36, s * 0.32), hex));
            parts.push(ball(NECK, at + vec3(0.0, s * 0.22, 0.0), vec3(s * 0.16, s * 0.20, s * 0.24), hex));
            parts.push(ball(NECK, at + vec3(0.0, -s * 0.22, 0.0), vec3(s * 0.16, s * 0.20, s * 0.24), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, s * 0.26),
                at + vec3(0.0, 0.0, s * 0.42),
                s * 0.05,
                s * 0.035,
                0x7A9A4A,
            ));
        }
        15 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.06), Vec3::splat(s * 0.18), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.02),
                at + vec3(0.0, 0.0, s * 0.28),
                s * 0.16,
                s * 0.03,
                hex,
            ));
        }
        16 => {
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.22),
                at + vec3(0.0, 0.0, s * 0.24),
                s * 0.22,
                s * 0.04,
                hex,
            ));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.04, 0.0, -s * 0.10),
                vec3(s * 0.06, s * 0.16, s * 0.08),
                0xF0A45A,
            ));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.05, 0.0, s * 0.12),
                vec3(s * 0.05, s * 0.10, s * 0.06),
                0xFFF6EA,
            ));
        }
        17 => {
            parts.push(cone(NECK, at, at + vec3(0.0, s * 0.32, 0.0), s * 0.07, s * 0.18, hex));
            parts.push(cone(NECK, at, at + vec3(0.0, -s * 0.32, 0.0), s * 0.07, s * 0.18, hex));
            parts.push(ball(NECK, at, Vec3::splat(s * 0.09), 0xF7F1EA));
        }
        18 => {
            parts.push(ball(NECK, at, vec3(s * 0.12, s * 0.26, s * 0.26), hex));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.06, s * 0.08, 0.0),
                vec3(s * 0.10, s * 0.18, s * 0.18),
                0xF7F1EA,
            ));
            parts.push(ball(NECK, at + vec3(s * 0.10, -s * 0.06, s * 0.04), Vec3::splat(s * 0.035), ink));
        }
        19 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.06), vec3(s * 0.16, s * 0.14, s * 0.16), hex));
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.10), vec3(s * 0.14, s * 0.12, s * 0.16), hex));
            parts.push(ball(
                NECK,
                at + vec3(s * 0.06, 0.0, 0.0),
                vec3(s * 0.08, s * 0.08, s * 0.10),
                0x8FCB8A,
            ));
        }
        20 => {
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.18),
                at + vec3(0.0, 0.0, s * 0.02),
                s * 0.16,
                s * 0.20,
                0xE8C98A,
            ));
            parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.10), vec3(s * 0.20, s * 0.20, s * 0.12), hex));
            parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.22), Vec3::splat(s * 0.06), 0xE4576A));
        }
        21 => {
            let s = s * 0.75;
            parts.push(ball(NECK, at, vec3(s * 0.16, s * 0.36, s * 0.36), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, s * 0.12),
                at + vec3(0.0, 0.0, s * 0.46),
                s * 0.26,
                s * 0.04,
                hex,
            ));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.12),
                at + vec3(0.0, 0.0, -s * 0.46),
                s * 0.26,
                s * 0.04,
                hex,
            ));
            parts.push(ball(NECK, at + vec3(s * 0.12, 0.0, s * 0.06), Vec3::splat(s * 0.08), 0xF7FBFE));
        }
        22 => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.06), vec3(s * 0.18, s * 0.16, s * 0.20), hex));
            parts.push(ball(
                NECK,
                at + vec3(0.0, 0.0, s * 0.12),
                vec3(s * 0.20, s * 0.20, s * 0.10),
                0x8E6A4A,
            ));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, s * 0.18),
                at + vec3(0.0, 0.0, s * 0.30),
                s * 0.04,
                s * 0.03,
                0x8E6A4A,
            ));
        }
        23 => {
            parts.push(ring(NECK, at + vec3(0.0, 0.0, s * 0.08), s * 0.16, s * 0.04, hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.06),
                at + vec3(0.0, 0.0, -s * 0.28),
                s * 0.035,
                s * 0.03,
                0xC4A574,
            ));
            parts.push(ball(NECK, at + vec3(s * 0.10, 0.0, s * 0.22), Vec3::splat(s * 0.08), 0xF7F1EA));
        }
        24 => {
            parts.push(ball(NECK, at, Vec3::splat(s * 0.22), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, s * 0.12, s * 0.08),
                at + vec3(0.0, s * 0.20, s * 0.30),
                s * 0.10,
                s * 0.03,
                hex,
            ));
            parts.push(cone(
                NECK,
                at + vec3(0.0, -s * 0.12, s * 0.08),
                at + vec3(0.0, -s * 0.20, s * 0.30),
                s * 0.10,
                s * 0.03,
                hex,
            ));
            parts.push(ball(NECK, at + vec3(s * 0.16, s * 0.07, s * 0.02), Vec3::splat(s * 0.04), ink));
            parts.push(ball(NECK, at + vec3(s * 0.16, -s * 0.07, s * 0.02), Vec3::splat(s * 0.04), ink));
            parts.push(ball(NECK, at + vec3(s * 0.18, 0.0, -s * 0.04), Vec3::splat(s * 0.035), 0xE4576A));
        }
        _ => {
            parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.06), vec3(s * 0.22, s * 0.20, s * 0.16), hex));
            parts.push(cone(
                NECK,
                at + vec3(0.0, 0.0, -s * 0.02),
                at + vec3(0.0, 0.0, -s * 0.28),
                s * 0.22,
                s * 0.04,
                hex,
            ));
            parts.push(ball(NECK, at + vec3(s * 0.08, 0.0, s * 0.04), Vec3::splat(s * 0.06), 0xF7F1EA));
        }
    }
}
