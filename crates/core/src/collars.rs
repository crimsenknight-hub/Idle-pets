use crate::anatomy::*;
use crate::model::field;
use crate::sdf::Shape;
use crate::wardrobe::charm_colour;
use crate::wear::{neck_lean, snug, trunk, turned};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

fn part(bone: usize, shape: Shape, hex: u32) -> Part {
    Part { bone, shape, paint: Paint::Fixed(rgb(hex)), k: 0.008 }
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

fn oval(c: Vec3, r: Vec3, q: Quat, hex: u32) -> Part {
    part(NECK, Shape::Ball { c, r, q }, hex)
}

fn loop_down(parts: &mut Vec<Part>, from: Vec3, to: Vec3, s: f32) {
    parts.push(ring(NECK, from, s * 0.07, s * 0.022, 0xE6C35C));
    parts.push(cone(
        NECK,
        from + vec3(0.0, 0.0, -s * 0.04),
        to + vec3(0.0, 0.0, s * 0.16),
        s * 0.018,
        s * 0.018,
        0xC9A24A,
    ));
    parts.push(ring(NECK, to + vec3(0.0, 0.0, s * 0.18), s * 0.055, s * 0.018, 0xE6C35C));
}

fn rim(shape: Shape) -> Shape {
    match shape {
        Shape::Ball { c, r, q } => Shape::Ball { c: c - vec3(0.008, 0.0, 0.0), r: r * 1.14, q },
        Shape::Cone { a, b, ra, rb, flat, squash } => Shape::Cone {
            a: a - vec3(0.008, 0.0, 0.0),
            b: b - vec3(0.008, 0.0, 0.0),
            ra: ra * 1.16,
            rb: rb * 1.16,
            flat,
            squash,
        },
        Shape::Ring { c, q, major, minor } => {
            Shape::Ring { c: c - vec3(0.008, 0.0, 0.0), q, major, minor: minor * 1.28 }
        }
    }
}

fn outline(parts: &mut Vec<Part>, start: usize) {
    let drawn: Vec<Part> = parts[start..].to_vec();
    let mut edged = Vec::with_capacity(drawn.len() * 2);
    for piece in drawn {
        edged.push(Part {
            shape: rim(piece.shape),
            paint: Paint::Fixed(rgb(0x5A4638)),
            k: 0.006,
            bone: piece.bone,
        });
        edged.push(piece);
    }
    parts.truncate(start);
    parts.extend(edged);
}

pub fn charm(parts: &mut Vec<Part>, b: &Blueprint, design: u8, side: f32) {
    let from = hang(b) + vec3(0.024, side * b.neck_ring * 0.42, -0.018);
    let hex = charm_colour(design);
    let s = (b.neck_ring * if b.swim.is_some() { 1.70 } else { 2.20 }).clamp(0.148, 0.178);
    let at = from + vec3(0.026, 0.0, -0.038);
    loop_down(parts, from, at, s);
    let start = parts.len();
    let d = at + vec3(0.0, 0.0, -s * 0.10);
    match design {
        1 => bell(parts, d, s, hex),
        2 => strawberry(parts, d, s, hex),
        3 => carrot(parts, d, s, hex),
        4 => yarn(parts, d, s, hex),
        5 => butterfly(parts, d, s, hex),
        6 => bow(parts, d, s, hex, 0xFFD1DE),
        7 => rainbow(parts, d, s),
        8 => donut(parts, d, s, hex),
        9 => cherries(parts, d, s, hex),
        10 => star(parts, d, s, hex),
        11 => heart(parts, d, s, hex),
        12 => heart(parts, d, s * 0.92, hex),
        13 => bone(parts, d, s, hex),
        14 => fish(parts, d, s),
        15 => star(parts, d, s, hex),
        16 => cloud(parts, d, s, hex),
        17 => paw(parts, d, s, hex),
        18 => moon(parts, d, s, hex, false),
        19 => clover(parts, d, s, hex),
        20 => daisy(parts, d, s, hex),
        21 => crest(parts, d, s, hex),
        22 => apple(parts, d, s, hex),
        23 => bee(parts, d, s, hex),
        24 => bell(parts, d, s * 0.92, hex),
        25 => pumpkin(parts, d, s, hex),
        26 => drop(parts, d, s, hex),
        27 => corn(parts, d, s),
        28 => bow(parts, d, s, hex, 0xF7F1EA),
        29 => moon(parts, d, s, hex, true),
        30 => bean(parts, d, s, hex),
        31 => cupcake(parts, d, s, hex),
        32 => gem(parts, d, s, hex),
        33 => acorn(parts, d, s, hex),
        34 => wand(parts, d, s, hex),
        35 => kitty(parts, d, s, hex),
        _ => cap(parts, d, s, hex),
    }
    outline(parts, start);
}

fn bell(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.10), vec3(s * 0.22, s * 0.22, s * 0.16), hex));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.04),
        at + vec3(0.0, 0.0, -s * 0.22),
        s * 0.16,
        s * 0.26,
        hex,
    ));
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.28), Vec3::splat(s * 0.07), 0xC9A24A));
}

fn strawberry(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.04), vec3(s * 0.20, s * 0.18, s * 0.24), hex));
    parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.16), vec3(s * 0.14, s * 0.12, s * 0.06), 0x7CB87A));
    parts.push(ball(NECK, at + vec3(s * 0.08, 0.0, s * 0.22), vec3(s * 0.05, s * 0.04, s * 0.08), 0x7CB87A));
}

fn carrot(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.12),
        at + vec3(0.0, 0.0, -s * 0.36),
        s * 0.12,
        s * 0.04,
        hex,
    ));
    parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.20), vec3(s * 0.05, s * 0.05, s * 0.10), 0x7CB87A));
    parts.push(ball(NECK, at + vec3(s * 0.06, 0.0, s * 0.26), vec3(s * 0.04, s * 0.04, s * 0.08), 0x9ED0A0));
}

fn yarn(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at, Vec3::splat(s * 0.24), hex));
    parts.push(ring(NECK, at, s * 0.16, s * 0.045, 0xF7F1EA));
    parts.push(ring(NECK, at + vec3(0.0, 0.0, s * 0.02), s * 0.09, s * 0.035, 0xE8D2F0));
}

fn butterfly(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, s * 0.20, 0.0), vec3(s * 0.10, s * 0.20, s * 0.14), hex));
    parts.push(ball(NECK, at + vec3(0.0, -s * 0.20, 0.0), vec3(s * 0.10, s * 0.20, s * 0.14), hex));
    parts.push(ball(NECK, at + vec3(0.0, s * 0.16, 0.0), vec3(s * 0.06, s * 0.10, s * 0.07), 0xF7D6E4));
    parts.push(ball(NECK, at + vec3(0.0, -s * 0.16, 0.0), vec3(s * 0.06, s * 0.10, s * 0.07), 0xF7D6E4));
    parts.push(ball(NECK, at, Vec3::splat(s * 0.07), 0xF6E27A));
}

fn bow(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32, knot: u32) {
    parts.push(cone(NECK, at, at + vec3(0.0, s * 0.28, s * 0.04), s * 0.06, s * 0.14, hex));
    parts.push(cone(NECK, at, at + vec3(0.0, -s * 0.28, s * 0.04), s * 0.06, s * 0.14, hex));
    parts.push(cone(NECK, at, at + vec3(0.0, s * 0.12, -s * 0.20), s * 0.05, s * 0.08, hex));
    parts.push(cone(NECK, at, at + vec3(0.0, -s * 0.12, -s * 0.20), s * 0.05, s * 0.08, hex));
    parts.push(ball(NECK, at, Vec3::splat(s * 0.08), knot));
}

fn rainbow(parts: &mut Vec<Part>, at: Vec3, s: f32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.12), vec3(s * 0.07, s * 0.28, s * 0.07), 0xF2A0B0));
    parts.push(ball(NECK, at, vec3(s * 0.07, s * 0.28, s * 0.07), 0xF6E27A));
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.12), vec3(s * 0.07, s * 0.28, s * 0.07), 0xA9D4F5));
}

fn donut(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ring(NECK, at, s * 0.18, s * 0.09, hex));
    parts.push(ball(NECK, at + vec3(s * 0.12, s * 0.06, s * 0.04), Vec3::splat(s * 0.045), 0xF7F1EA));
    parts.push(ball(NECK, at + vec3(-s * 0.08, -s * 0.12, s * 0.02), Vec3::splat(s * 0.04), 0xF2A0B0));
}

fn cherries(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, s * 0.12, -s * 0.10), Vec3::splat(s * 0.14), hex));
    parts.push(ball(NECK, at + vec3(0.0, -s * 0.12, -s * 0.10), Vec3::splat(s * 0.14), hex));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.16),
        at + vec3(0.0, s * 0.12, -s * 0.02),
        s * 0.03,
        s * 0.03,
        0x7CB87A,
    ));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.16),
        at + vec3(0.0, -s * 0.12, -s * 0.02),
        s * 0.03,
        s * 0.03,
        0x7CB87A,
    ));
}

fn star(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at, Vec3::splat(s * 0.11), hex));
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU - 0.3;
        parts.push(cone(
            NECK,
            at,
            at + vec3(a.cos() * s * 0.06, a.sin() * s * 0.28, a.cos() * s * 0.22),
            s * 0.065,
            s * 0.02,
            hex,
        ));
    }
}

fn heart(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, s * 0.09, s * 0.04), Vec3::splat(s * 0.12), hex));
    parts.push(ball(NECK, at + vec3(0.0, -s * 0.09, s * 0.04), Vec3::splat(s * 0.12), hex));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.02),
        at + vec3(0.0, 0.0, -s * 0.24),
        s * 0.18,
        s * 0.03,
        hex,
    ));
}

fn bone(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    let hang = at + vec3(0.0, 0.0, -s * 0.16);
    parts.push(ball(NECK, hang, vec3(s * 0.10, s * 0.40, s * 0.10), hex));
    parts.push(ball(NECK, hang + vec3(0.0, s * 0.38, s * 0.10), Vec3::splat(s * 0.15), hex));
    parts.push(ball(NECK, hang + vec3(0.0, s * 0.38, -s * 0.10), Vec3::splat(s * 0.15), hex));
    parts.push(ball(NECK, hang + vec3(0.0, -s * 0.38, s * 0.10), Vec3::splat(s * 0.15), hex));
    parts.push(ball(NECK, hang + vec3(0.0, -s * 0.38, -s * 0.10), Vec3::splat(s * 0.15), hex));
}

fn fish(parts: &mut Vec<Part>, at: Vec3, s: f32) {
    let body = 0xE4574A;
    let hang = at + vec3(0.0, 0.0, -s * 0.18);
    parts.push(ball(NECK, hang + vec3(0.0, s * 0.04, 0.0), vec3(s * 0.11, s * 0.36, s * 0.18), body));
    parts.push(ball(
        NECK,
        hang + vec3(s * 0.04, s * 0.02, -s * 0.06),
        vec3(s * 0.05, s * 0.18, s * 0.07),
        0xF6C27A,
    ));
    parts.push(cone(
        NECK,
        hang + vec3(0.0, -s * 0.22, 0.0),
        hang + vec3(0.0, -s * 0.46, s * 0.12),
        s * 0.11,
        s * 0.03,
        body,
    ));
    parts.push(cone(
        NECK,
        hang + vec3(0.0, -s * 0.22, 0.0),
        hang + vec3(0.0, -s * 0.46, -s * 0.12),
        s * 0.11,
        s * 0.03,
        body,
    ));
    parts.push(ball(NECK, hang + vec3(s * 0.08, s * 0.18, s * 0.04), Vec3::splat(s * 0.04), 0x41335A));
}

fn cloud(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.04), vec3(s * 0.12, s * 0.24, s * 0.12), hex));
    parts.push(ball(NECK, at + vec3(0.0, s * 0.14, s * 0.02), Vec3::splat(s * 0.12), hex));
    parts.push(ball(NECK, at + vec3(0.0, -s * 0.14, 0.0), Vec3::splat(s * 0.11), hex));
    parts.push(ball(NECK, at + vec3(s * 0.04, 0.0, s * 0.04), Vec3::splat(s * 0.09), 0xF7F1EA));
}

fn paw(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.12), vec3(s * 0.11, s * 0.18, s * 0.14), hex));
    parts.push(ball(NECK, at + vec3(0.0, s * 0.14, s * 0.08), Vec3::splat(s * 0.075), hex));
    parts.push(ball(NECK, at + vec3(0.0, -s * 0.14, s * 0.08), Vec3::splat(s * 0.075), hex));
    parts.push(ball(NECK, at + vec3(0.0, s * 0.06, s * 0.18), Vec3::splat(s * 0.07), hex));
    parts.push(ball(NECK, at + vec3(0.0, -s * 0.06, s * 0.18), Vec3::splat(s * 0.07), hex));
    parts.push(ball(NECK, at + vec3(s * 0.06, 0.0, -s * 0.12), vec3(s * 0.03, s * 0.08, s * 0.06), 0xE8A090));
}

fn moon(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32, sleepy: bool) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.04), vec3(s * 0.10, s * 0.22, s * 0.22), hex));
    parts.push(ball(
        NECK,
        at + vec3(s * 0.04, s * 0.08, -s * 0.02),
        vec3(s * 0.08, s * 0.16, s * 0.16),
        0xF7F1EA,
    ));
    if sleepy {
        parts.push(ball(
            NECK,
            at + vec3(s * 0.08, -s * 0.06, -s * 0.02),
            vec3(s * 0.02, s * 0.06, s * 0.02),
            0x5A4638,
        ));
    }
}

fn clover(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.04), Vec3::splat(s * 0.07), hex));
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.5;
        parts.push(ball(
            NECK,
            at + vec3(0.0, a.sin() * s * 0.16, -s * 0.04 + a.cos() * s * 0.14),
            Vec3::splat(s * 0.10),
            hex,
        ));
    }
}

fn daisy(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.04), Vec3::splat(s * 0.08), 0xF6E27A));
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU;
        parts.push(ball(
            NECK,
            at + vec3(0.0, a.sin() * s * 0.16, -s * 0.04 + a.cos() * s * 0.14),
            Vec3::splat(s * 0.08),
            hex,
        ));
    }
}

fn crest(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.02), vec3(s * 0.09, s * 0.20, s * 0.18), hex));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, -s * 0.06),
        at + vec3(0.0, 0.0, -s * 0.30),
        s * 0.18,
        s * 0.03,
        hex,
    ));
    parts.push(ball(NECK, at + vec3(s * 0.06, 0.0, -s * 0.02), vec3(s * 0.03, s * 0.14, s * 0.05), 0x8E0E1E));
    parts.push(cone(
        NECK,
        at + vec3(0.0, -s * 0.10, s * 0.12),
        at + vec3(0.0, -s * 0.10, s * 0.26),
        s * 0.05,
        s * 0.02,
        0xE6C35C,
    ));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.12),
        at + vec3(0.0, 0.0, s * 0.30),
        s * 0.055,
        s * 0.02,
        0xE6C35C,
    ));
    parts.push(cone(
        NECK,
        at + vec3(0.0, s * 0.10, s * 0.12),
        at + vec3(0.0, s * 0.10, s * 0.26),
        s * 0.05,
        s * 0.02,
        0xE6C35C,
    ));
}

fn apple(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, -s * 0.04, -s * 0.10), vec3(s * 0.12, s * 0.16, s * 0.16), hex));
    parts.push(ball(NECK, at + vec3(0.0, s * 0.06, -s * 0.08), vec3(s * 0.11, s * 0.14, s * 0.15), hex));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.04),
        at + vec3(0.0, 0.0, s * 0.18),
        s * 0.03,
        s * 0.02,
        0x6B8F3A,
    ));
    parts.push(ball(
        NECK,
        at + vec3(s * 0.02, s * 0.12, s * 0.12),
        vec3(s * 0.03, s * 0.10, s * 0.05),
        0x7CB87A,
    ));
}

fn bee(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    let hang = at + vec3(0.0, 0.0, -s * 0.10);
    parts.push(ball(NECK, hang, vec3(s * 0.10, s * 0.24, s * 0.13), hex));
    parts.push(ball(NECK, hang, vec3(s * 0.11, s * 0.05, s * 0.14), 0x3D322C));
    parts.push(ball(NECK, hang + vec3(0.0, s * 0.10, 0.0), vec3(s * 0.11, s * 0.04, s * 0.14), 0x3D322C));
    parts.push(ball(NECK, hang + vec3(0.0, -s * 0.20, s * 0.02), Vec3::splat(s * 0.09), hex));
    parts.push(ball(
        NECK,
        hang + vec3(s * 0.02, s * 0.16, s * 0.14),
        vec3(s * 0.035, s * 0.18, s * 0.10),
        0xF7FBFE,
    ));
    parts.push(ball(
        NECK,
        hang + vec3(s * 0.02, -s * 0.14, s * 0.14),
        vec3(s * 0.035, s * 0.18, s * 0.10),
        0xF7FBFE,
    ));
}

fn pumpkin(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.06), vec3(s * 0.12, s * 0.16, s * 0.16), hex));
    parts.push(ball(NECK, at + vec3(0.0, s * 0.12, -s * 0.06), vec3(s * 0.10, s * 0.10, s * 0.14), hex));
    parts.push(ball(NECK, at + vec3(0.0, -s * 0.12, -s * 0.06), vec3(s * 0.10, s * 0.10, s * 0.14), hex));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.08),
        at + vec3(0.0, 0.0, s * 0.20),
        s * 0.035,
        s * 0.025,
        0x7A9A4A,
    ));
}

fn drop(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.10), Vec3::splat(s * 0.14), hex));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, -s * 0.04),
        at + vec3(0.0, 0.0, s * 0.20),
        s * 0.12,
        s * 0.025,
        hex,
    ));
}

fn corn(parts: &mut Vec<Part>, at: Vec3, s: f32) {
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, -s * 0.28),
        at + vec3(0.0, 0.0, -s * 0.08),
        s * 0.16,
        s * 0.12,
        0xFFF6EA,
    ));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, -s * 0.08),
        at + vec3(0.0, 0.0, s * 0.06),
        s * 0.12,
        s * 0.08,
        0xF0A45A,
    ));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.06),
        at + vec3(0.0, 0.0, s * 0.20),
        s * 0.08,
        s * 0.03,
        0xF6E27A,
    ));
}

fn bean(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(oval(
        at + vec3(0.0, 0.0, -s * 0.06),
        vec3(s * 0.10, s * 0.12, s * 0.22),
        Quat::from_rotation_x(0.6),
        hex,
    ));
    parts.push(ball(
        NECK,
        at + vec3(s * 0.04, s * 0.04, s * 0.02),
        vec3(s * 0.04, s * 0.06, s * 0.08),
        0x8FCB8A,
    ));
}

fn cupcake(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, -s * 0.20),
        at + vec3(0.0, 0.0, -s * 0.02),
        s * 0.12,
        s * 0.16,
        0xE8C98A,
    ));
    parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.06), vec3(s * 0.10, s * 0.16, s * 0.10), hex));
    parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.16), Vec3::splat(s * 0.05), 0xE4576A));
}

fn gem(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.16),
        at + vec3(0.0, 0.0, -s * 0.02),
        s * 0.04,
        s * 0.16,
        hex,
    ));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, -s * 0.02),
        at + vec3(0.0, 0.0, -s * 0.24),
        s * 0.16,
        s * 0.03,
        hex,
    ));
    parts.push(ball(NECK, at + vec3(s * 0.06, 0.0, s * 0.02), Vec3::splat(s * 0.04), 0xF7FBFE));
}

fn acorn(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.14), vec3(s * 0.11, s * 0.15, s * 0.16), hex));
    parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.02), vec3(s * 0.12, s * 0.18, s * 0.09), 0x8E6A4A));
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.08),
        at + vec3(0.0, 0.0, s * 0.20),
        s * 0.035,
        s * 0.02,
        0x6E5238,
    ));
}

fn wand(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(cone(
        NECK,
        at + vec3(0.0, 0.0, s * 0.06),
        at + vec3(0.0, 0.0, -s * 0.34),
        s * 0.035,
        s * 0.035,
        0xC4A574,
    ));
    parts.push(ring(NECK, at + vec3(0.0, 0.0, s * 0.16), s * 0.16, s * 0.04, hex));
    parts.push(ball(NECK, at + vec3(s * 0.04, 0.0, s * 0.16), Vec3::splat(s * 0.05), 0xD7F1FF));
    parts.push(ball(NECK, at + vec3(s * 0.12, s * 0.10, s * 0.30), Vec3::splat(s * 0.08), 0xE8F7FF));
}

fn kitty(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, -s * 0.08), Vec3::splat(s * 0.20), hex));
    parts.push(cone(
        NECK,
        at + vec3(0.0, s * 0.09, s * 0.04),
        at + vec3(0.0, s * 0.18, s * 0.28),
        s * 0.09,
        s * 0.02,
        hex,
    ));
    parts.push(cone(
        NECK,
        at + vec3(0.0, -s * 0.09, s * 0.04),
        at + vec3(0.0, -s * 0.18, s * 0.28),
        s * 0.09,
        s * 0.02,
        hex,
    ));
    parts.push(ball(
        NECK,
        at + vec3(s * 0.04, s * 0.12, s * 0.16),
        vec3(s * 0.03, s * 0.04, s * 0.05),
        0xF4B6C2,
    ));
    parts.push(ball(
        NECK,
        at + vec3(s * 0.04, -s * 0.12, s * 0.16),
        vec3(s * 0.03, s * 0.04, s * 0.05),
        0xF4B6C2,
    ));
    parts.push(ball(NECK, at + vec3(s * 0.16, s * 0.07, -s * 0.04), Vec3::splat(s * 0.04), 0x41335A));
    parts.push(ball(NECK, at + vec3(s * 0.16, -s * 0.07, -s * 0.04), Vec3::splat(s * 0.04), 0x41335A));
    parts.push(ball(NECK, at + vec3(s * 0.17, 0.0, -s * 0.11), Vec3::splat(s * 0.035), 0xE4576A));
}

fn cap(parts: &mut Vec<Part>, at: Vec3, s: f32, hex: u32) {
    parts.push(ball(NECK, at + vec3(0.0, 0.0, s * 0.02), vec3(s * 0.10, s * 0.18, s * 0.12), hex));
    parts.push(ball(NECK, at + vec3(s * 0.06, 0.0, -s * 0.04), vec3(s * 0.08, s * 0.16, s * 0.05), hex));
    parts.push(ball(NECK, at + vec3(s * 0.08, 0.0, s * 0.04), Vec3::splat(s * 0.04), 0xF7F1EA));
}
