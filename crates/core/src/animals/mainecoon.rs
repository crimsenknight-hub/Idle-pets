use super::*;
use crate::anatomy::ball;
use glam::{Vec3, vec2, vec3};

pub fn blueprint() -> Blueprint {
    coon(false)
}

pub fn kitten() -> Blueprint {
    coon(true)
}

fn coon(young: bool) -> Blueprint {
    let grow = if young { 0.84 } else { 1.02 };
    let head = if young { 1.26 } else { 1.02 };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.19, 0.0, 0.355) * grow,
            waist: vec3(0.0, 0.0, 0.355) * grow,
            neck: vec3(0.165, 0.0, 0.395) * grow,
            atlas: vec3(0.230, 0.0, 0.500) * grow,
            jaw: vec3(0.290, 0.0, 0.545) * grow,
            vertebrae: [7, 13, 7, 3, 21],
        },
        thorax: [vec3(0.100, 0.0, 0.292) * grow, vec3(0.188, 0.162, 0.168) * grow],
        belly: [vec3(-0.055, 0.0, 0.284) * grow, vec3(0.188, 0.164, 0.158) * grow],
        rump: [vec3(-0.195, 0.0, 0.298) * grow, vec3(0.170, 0.166, 0.166) * grow],
        throat: [0.148 * grow, 0.158 * grow],
        head: [vec3(0.268, 0.0, 0.625) * grow, vec3(0.215, 0.268, 0.215) * grow * head],
        ear: vec3(0.245, 0.158, 0.790) * grow,
        tail_from: vec3(-0.330, 0.0, 0.390) * grow,
        tail_to: vec3(-0.96, 0.0, 0.42) * grow,
        tail_rest: vec2(1.0, 0.18),
        fore: Limb::new(
            vec3(0.115, 0.078, 0.385) * grow,
            vec3(0.155, 0.082, 0.0) * grow,
            [0.7, 1.0, 0.98, 0.5],
            0.90,
            78.0,
            25.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.20, 0.078, 0.315) * grow,
            vec3(-0.195, 0.092, 0.0) * grow,
            [0.0, 1.0, 1.05, 0.8],
            0.80,
            62.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.086, 0.070, 0.058, 0.052].map(|g| g * grow),
            paw: vec3(0.070, 0.060, 0.046) * grow,
            toes: 0.014 * grow,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.112, 0.076, 0.054, 0.050].map(|g| g * grow),
            paw: vec3(0.074, 0.060, 0.046) * grow,
            toes: 0.018 * grow,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    both(&mut p, [HEAD, HEAD], |b, s| {
        ball(b, vec3(0.445, 0.042 * s, 0.555) * grow, vec3(0.056, 0.064, 0.050) * grow, Paint::Light, 0.03)
    });
    cheeks(&mut p, vec3(0.285, 0.158, 0.548) * grow, vec3(0.148, 0.142, 0.124) * grow, Paint::Fur);
    p.push(ball(JAW, vec3(0.410, 0.0, 0.512) * grow, vec3(0.064, 0.070, 0.042) * grow, Paint::Light, 0.03));
    pointed_ears(&mut p, vec3(0.245, 0.162, 0.770) * grow, vec3(0.232, 0.222, 0.980) * grow, [0.112, 0.026]);
    both(&mut p, [EAR_L, EAR_R], |bone, s| {
        ball(bone, vec3(0.226, 0.214 * s, 1.020) * grow, vec3(0.026, 0.018, 0.088) * grow, Paint::Dark, 0.012)
    });
    mane(
        &mut p,
        NECK,
        &[
            (vec3(0.20, 0.0, 0.32) * grow, 0.145 * grow),
            (vec3(0.15, 0.12, 0.28) * grow, 0.130 * grow),
            (vec3(0.15, -0.12, 0.28) * grow, 0.130 * grow),
            (vec3(0.10, 0.0, 0.22) * grow, 0.155 * grow),
            (vec3(0.18, 0.0, 0.40) * grow, 0.120 * grow),
        ],
        Paint::Light,
    );
    fluff(&mut p, grow);
    f.tail_parts(
        [0.072, 0.082, 0.086, 0.078, 0.062, 0.040].map(|r| r * grow),
        [Paint::Fur; TAIL_LINKS],
        0.78,
        &mut p,
    );
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 33.0,
                eye_el: -4.0,
                eye_size: vec2(0.036, 0.044) * if young { 1.12 } else { 1.0 },
                nose_el: -11.0,
                nose_size: vec3(0.015, 0.020, 0.014),
                mouth: Mouth::Whisker,
                mouth_el: -17.5,
                cheek: vec2(52.0, -20.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, GALLOP],
                lift: 0.085,
                max_speed: if young { 4.0 } else { 3.6 },
                max_turn: 5.0,
                thrust: 14.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament {
                sleepy: if young { 0.35 } else { 0.55 },
                wag: 0.22,
                floppy: if young { 0.55 } else { 0.72 },
            },
            voice_hz: if young { 740.0 } else { 540.0 },
        },
    )
}

fn fluff(parts: &mut Vec<Part>, grow: f32) {
    let tufts = [
        (THORAX, vec3(0.08, 0.14, 0.27), 0.085),
        (THORAX, vec3(0.08, -0.14, 0.27), 0.085),
        (LUMBAR, vec3(-0.04, 0.15, 0.26), 0.090),
        (LUMBAR, vec3(-0.04, -0.15, 0.26), 0.090),
        (PELVIS, vec3(-0.18, 0.14, 0.27), 0.085),
        (PELVIS, vec3(-0.18, -0.14, 0.27), 0.085),
        (THORAX, vec3(0.02, 0.0, 0.20), 0.095),
        (LUMBAR, vec3(-0.02, 0.0, 0.20), 0.090),
    ];
    for (bone, at, r) in tufts {
        parts.push(ball(bone, at * grow, Vec3::splat(r * grow), Paint::Fur, 0.04));
    }
}

const COATS: &[Coat] = &[
    coat("butter", [0xF0D7A4, 0xFFF4DC, 0xD7B57A, 0xFFF8EA], Pattern::Tabby),
    coat("cream", [0xF6E6C8, 0xFFF9EE, 0xE4CBA0, 0xFFF9EE], Pattern::Tabby),
    coat("orange", [0xF0A45A, 0xFFE2B8, 0xD47832, 0xFFE8C8], Pattern::Tabby),
    coat("silver", [0xD5D8E0, 0xF7F8FB, 0xA8AEBC, 0xF4F6FA], Pattern::Tabby),
    coat("smoke", [0x4A4654, 0xC8C2D0, 0x2E2B36, 0xE8E2EE], Pattern::Countershade),
    coat("brown", [0xC4A07A, 0xF0DCC4, 0x8C6848, 0xF6E8D4], Pattern::Tabby),
    coat("blue", [0xA8B4C4, 0xE4EAF2, 0x7E8C9E, 0xEEF2F6], Pattern::Tabby),
];

const LOAF: Mood = Mood::Trick(0);
const SHRIMP: Mood = Mood::Trick(1);
const BISCUITS: Mood = Mood::Trick(2);
const WASH: Mood = Mood::Trick(3);
const STRETCH: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Maine Coon",
    ground: "#e7c98a",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Box, wide: 0.34 },
    moves: &[
        Move::new(LOAF, "Loaf", 7.0).seen(1.0),
        Move::new(SHRIMP, "Curl into a shrimp", 6.0).seen(1.35),
        Move::new(BISCUITS, "Make biscuits", 5.0).heard(Sound::Happy).seen(1.0),
        Move::new(Mood::Nap, "Curl up and sleep", f32::INFINITY).seen(0.9),
        Move::new(Mood::Play, "Bat the cursor", 1.7).heard(Sound::Play).seen(0.8),
        Move::new(WASH, "Wash its face", 3.4).seen(0.5),
        Move::new(STRETCH, "Have a big stretch", 2.8).heard(Sound::Yawn).seen(1.25),
        Move::new(Mood::Happy, "Purr", 3.4).heard(Sound::Happy).seen(0.5),
        Move::new(Mood::Eat, "Eat", 3.2).seen(0.7),
        Move::new(Mood::Drink, "Drink", 2.8).seen(0.7),
        Move::new(Mood::Yawn, "Yawn", 2.2).heard(Sound::Yawn).seen(0.6),
        Move::new(Mood::Scratch, "Scratch an ear", 2.4).seen(0.6),
        Move::new(Mood::Roll, "Roll over", 3.0).seen(1.1),
        Move::new(Mood::Beg, "Sit pretty", 3.0).seen(0.7),
        Move::new(Mood::Sniff, "Sniff around", 2.6).seen(0.8),
        Move::new(Mood::Sneeze, "Sneeze", 1.4).seen(0.6),
        Move::new(Mood::Leap, "Surprised jump", 1.2).heard(Sound::Play).seen(0.8),
        Move::new(Mood::ChaseTail, "Chase its tail", 3.2).heard(Sound::Play).seen(1.0),
        Move::new(Mood::Wobble, "Sleepy wobble", 2.4).seen(0.7),
    ],
    perform,
};

fn wrapped(p: &mut Posture, t: f32) {
    p.tail_drop = 0.72;
    p.tail_yaw = 1.15;
    p.tail_sway = 0.42 + 0.08 * wave(t, 0.28);
    p.ear_spread = [0.18 * flick(t, 3.2, 0.0), 0.18 * flick(t, 4.6, 1.1)];
}

pub(crate) fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = if c.variant.is_multiple_of(3) { sit() } else { loaf() };
            wrapped(&mut a.posture, t);
            a.posture.head_pitch = -0.04;
        }
        LOAF => {
            a.posture = loaf();
            wrapped(&mut a.posture, t);
            let p = &mut a.posture;
            p.stretch = 1.04 + 0.014 * wave(t, 0.42);
            p.head_pitch = -0.02;
            p.look = 0.35;
            if hold(t, [1.6, 1.8, 2.9, 3.1]) + hold(t, [4.6, 4.8, 6.4, 6.6]) > 0.5 {
                a.eyes = Eyes::Asleep;
            }
        }
        SHRIMP => {
            a.posture = on_back();
            let p = &mut a.posture;
            let wriggle = wave(t, 0.38);
            p.roll = PI + 0.28 + 0.10 * wriggle;
            p.bend_pitch = 0.38;
            p.bend_yaw = 0.92 + 0.12 * wriggle;
            p.head_pitch = 0.48;
            p.head_yaw = -1.05;
            p.tail_curl = 0.22;
            p.tail_yaw = -0.35;
            a.eyes = if t > 1.4 { Eyes::Happy } else { Eyes::Open };
        }
        BISCUITS => {
            a.posture = loaf();
            wrapped(&mut a.posture, t);
            let p = &mut a.posture;
            let knead = wave(t, 0.95);
            p.feet[0] = vec3(0.12 + 0.02 * knead, 0.01, 0.05 * knead.max(0.0));
            p.feet[1] = vec3(0.12 - 0.02 * knead, -0.01, 0.05 * (-knead).max(0.0));
            p.pitch = -0.08;
            p.roll = 0.04 * knead;
            a.eyes = Eyes::Happy;
        }
        Mood::Nap => {
            a.posture = curl();
            a.posture.tail_curl = 0.35;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let crouch = 1.0 - ramp(t, 0.55, 0.7);
            p.pitch = 0.26 * crouch;
            p.lift = -0.06 * crouch;
            p.twist = 0.18 * wave(t, 3.6) * crouch;
            p.tail_yaw = 0.62 * wave(t, 2.6) * crouch;
            p.ear_pitch = [0.28; 2];
            for (i, start) in [0.62, 0.92, 1.22].into_iter().enumerate() {
                let s = bump(t, start, start + 0.30);
                if s > 0.0 {
                    let paw = i % 2;
                    let turn = if paw == 0 { 1.0 } else { -1.0 };
                    p.feet[paw] = c.aim * s + Vec3::Z * 0.10 * s;
                    p.pitch = -0.24 * s;
                    p.roll = -0.12 * turn * s;
                }
            }
            a.snap = 2.4;
        }
        WASH => {
            a.posture = sit();
            wrapped(&mut a.posture, t);
            let p = &mut a.posture;
            let up = hold(t, [0.1, 0.4, 2.9, 3.3]);
            let rub = wave(t, 1.3);
            p.feet[1] = vec3(0.18, 0.04, 0.44 + 0.06 * rub) * up;
            p.head_pitch = (0.12 + 0.14 * rub) * up;
            p.head_roll = 0.32 * up;
            p.tongue = 0.45 * up * f32::from(u8::from(rub > 0.0));
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
        }
        STRETCH => {
            let p = &mut a.posture;
            stretch_out(p, hold(t, [0.0, 0.5, 1.3, 1.7]));
            let arch = hold(t, [1.5, 1.9, 2.2, 2.7]);
            p.bend_pitch += 0.48 * arch;
            p.lift += 0.04 * arch;
            p.tail_curl = 0.18;
            p.mouth = bump(t, 0.3, 1.4);
            a.eyes = if (0.3..1.6).contains(&t) { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let crouch = hold(t, [0.45, 0.65, 0.75, 0.82]);
            let in_air = ramp(t, 0.78, 0.86);
            p.den = hold(t, [0.0, 0.40, 1.80, 2.12]);
            p.lift = 0.42 * bump(t, 0.78, 1.28) + 0.30 * hold(t, [0.0, 0.3, 0.7, 0.8]) - 0.05 * crouch;
            p.tuck = in_air.max(hold(t, [0.0, 0.2, 0.7, 0.8]));
            p.pitch = -0.35 * bump(t, 0.75, 1.0) - 0.85 * ramp(t, 1.0, 1.2);
            p.sink = 0.16 * ramp(t, 1.05, 1.25) + (c.tall + 0.7) * ramp(t, 1.45, 1.78);
            p.look = 1.0 - in_air;
            a.snap = 3.2;
        }
        Mood::Emerge => {
            pop_up(c, a);
            a.posture.sink -= 0.18 * hold(t, [0.2, 0.45, 1.1, 1.2]);
        }
        _ => {
            a.posture = sit();
            wrapped(&mut a.posture, t);
            let p = &mut a.posture;
            p.head_pitch = -0.12;
            p.head_roll = 0.16 * wave(t, 0.5);
            p.look = 0.45;
            p.stretch = 1.0 + 0.01 * wave(t, 11.0);
            a.eyes = Eyes::Happy;
        }
    }
}
