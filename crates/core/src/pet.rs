use crate::anatomy::{HEAD, LUMBAR, PELVIS, THORAX, is_fore};
use crate::animals::Species;
use crate::bed::{self, Trip};
use crate::care::{self, Needs};
use crate::daze::Daze;
use crate::flesh::{Drape, Rope, Spring};
use crate::gaits::trained;
use crate::glide::Glider;
use crate::leash::Leash;
use crate::loft::{Bob, Loft};
use crate::model::{CELL, Model};
use crate::moves::{
    Act, CHANNELS, Cue, FACING, Grip, HIDING, Mood, Posture, Sound, TURNS, Tap, YAW, leap, perform, scrabble,
    seconds, stir, wave,
};
use crate::policy::Policy;
use crate::raster::{Canvas, Glyph, Outline, PITCH, Shot, Sprite, ground_to_screen};
use crate::rig::{Eyes, Pose};
use crate::sim::{Body, Command, POLICY_HZ, Sim};
use crate::swat::Swat;
use crate::swim::{Stroke, Swimmer};
use crate::wardrobe::Outfit;
use crate::wear::Accessory;
use crate::yard::{Tool, Toy};
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

mod paddle;
mod soar;
use std::sync::Arc;

const TICK: f32 = 1.0 / POLICY_HZ;
const MAX_CATCH_UP: f32 = 0.25;
const ARRIVE: f32 = 0.78;
const RISE: f32 = 4.0;
const LEAVE: f32 = 1.25;

fn circle_at(age: f32) -> Vec2 {
    let turn = age / bed::CIRCLE * std::f32::consts::TAU;
    vec2(turn.cos() * 0.42, turn.sin() * 0.24)
}

const DRAGGED: f32 = 0.07;
const HELD_FOR: f32 = 0.4;
const DOUBLE: f32 = 0.35;
const BODY_WIDE: f32 = 0.52;
const SNAKING: [f32; 5] = [0.75, 0.55, -0.45, -0.85, -0.75];
const POUNCE: f32 = 1.25;
const TOYING: f32 = 0.3;
const LIFTING: f32 = 0.34;
const CLEAR: f32 = 0.13;
const FASTEST_THROW: f32 = 5.5;
const DROP: f32 = 13.0;
const NOTCH: f32 = 2.2;
const FLOOR_STOPS: f32 = 0.28;
const SLIPS: f32 = 8.5;
const FOOTING: f32 = 5.0;
const ROLL: f32 = 0.24;
const STROLLING: f32 = 0.42;
const EAGER: f32 = 1.35;
const ERRAND: f32 = 0.6;
const FULL_RATE: f32 = 144.0;
const WHIPS: f32 = 17.0;
const ROOMY: f32 = 1.0;
const STARS: usize = 3;
const AGES: f32 = 20.0;

pub const INSTANT: f32 = 2.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub pointer: Option<Vec2>,
    pub clicked: bool,
    pub held: bool,
    pub scroll: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct House {
    pub live: bool,
    pub focus: bool,
    pub home: Option<Vec2>,
    pub home_style: u8,
    pub food: Option<Vec2>,
    pub water: Option<Vec2>,
    pub food_fill: f32,
    pub water_fill: f32,
    pub bowls: bool,
    pub hour: f32,
    pub tool: Tool,
    pub toy: Toy,
    pub toy_size: f32,
}

impl Default for House {
    fn default() -> Self {
        House {
            live: false,
            focus: false,
            home: None,
            home_style: 0,
            food: None,
            water: None,
            food_fill: 1.0,
            water_fill: 1.0,
            bowls: true,
            hour: 12.0,
            tool: Tool::None,
            toy: Toy::None,
            toy_size: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Temper {
    pub speed: f32,
    pub nap_after: f32,
}

impl Default for Temper {
    fn default() -> Self {
        Temper { speed: 1.0, nap_after: 25.0 }
    }
}

#[derive(Clone, Copy, Debug)]
struct Puff {
    glyph: Glyph,
    at: Vec2,
    drift: Vec2,
    age: f32,
    life: f32,
    size: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Travel,
    Face(f32),
    Act(Mood),
    Gone,
}

#[derive(Clone, Copy, Debug)]
struct Press {
    from: Vec2,
    age: f32,
    on: bool,
    moved: bool,
}

impl Press {
    fn drags(&self) -> bool {
        self.moved || (self.on && self.age > HELD_FOR)
    }
}

struct Dice(u32);

impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

pub struct Pet {
    pub model: Arc<Model>,
    pub species: Species,
    pub temper: Temper,
    pub needs: Needs,
    pub outfit: Outfit,
    pub house: House,
    pub called: String,
    company: f32,
    mark: Option<Vec2>,
    wander: f32,
    away_nap: f32,
    trip: Trip,
    play_hold: bool,
    focus_wait: f32,
    focus_act: bool,
    stare: f32,
    mouse_move: f32,
    charm: Spring,
    tag: Spring,
    body: Body,
    policy: Policy,
    on_foot: bool,
    sim: Sim,
    state: State,
    clock: f32,
    length: f32,
    variant: u32,
    turn: f32,
    left: bool,
    posing: f32,
    posture: [Spring; CHANNELS],
    eyes: Eyes,
    look: [Spring; 2],
    ears: [Spring; 2],
    tail: Rope,
    drape: Drape,
    squash: Spring,
    height: [f32; 2],
    away: bool,
    scatter_wait: f32,
    blink: f32,
    still: f32,
    until_trick: f32,
    petting: f32,
    petted: f32,
    thrill: f32,
    pointer: Option<Vec2>,
    pointer_speed: f32,
    dice: Dice,
    puffs: Vec<Puff>,
    puff_wait: f32,
    sounds: Vec<Sound>,
    lag: f32,
    before: Pose,
    after: Pose,
    anchor_before: Vec2,
    anchor_after: Vec2,
    reported: Vec2,
    mend: Option<(Pose, f32)>,
    age: f32,
    grip: Grip,
    press: Option<Press>,
    leash: Leash,
    loft: Loft,
    bob: Bob,
    trail: [Spring; 3],
    swung: Vec2,
    hover: f32,
    taut: f32,
    depth: f32,
    lifted_from: (Loft, Vec2),
    rise: f32,
    drift: Vec2,
    way: Vec2,
    rolls: f32,
    rolled: f32,
    pointer_was: Option<Vec2>,
    pointer_way: Vec2,
    floor: f32,
    footing: f32,
    slide: Vec2,
    daze: Daze,
    stars: f32,
    rush: f32,
    airy: f32,
    bound: f32,
    glider: Glider,
    swimmer: Swimmer,
    lean: [Spring; 2],
    smear: Spring,
    pace: Vec2,
    ground: Vec2,
    swat: Swat,
    lunge: [Spring; 2],
    errand: Option<Vec2>,
    since_click: f32,
    seek: Option<Vec2>,
}

impl Pet {
    pub fn new(species: Species, coat: usize, accessory: Accessory, seed: u32) -> Pet {
        Pet::with_grain(species, coat, accessory, seed, CELL)
    }

    pub fn with_grain(species: Species, coat: usize, accessory: Accessory, seed: u32, grain: f32) -> Pet {
        Pet::with_model(species, Arc::new(Model::build_at(species, coat, accessory, grain)), seed)
    }

    pub fn with_model(species: Species, model: Arc<Model>, seed: u32) -> Pet {
        let body = Body::new(&model.blueprint);
        let sim = Sim::new(&body, Vec3::ZERO, -PI * 0.5);
        let mut posture = [Spring::default(); CHANNELS];
        for (s, v) in posture.iter_mut().zip(Posture::STAND.channels()) {
            s.at = v;
        }
        let rest = Pose::rest(&model.blueprint);
        let mut pet = Pet {
            species,
            temper: Temper::default(),
            needs: Needs::default(),
            outfit: Outfit::NONE,
            house: House::default(),
            called: String::from("Mochi"),
            company: 0.0,
            mark: None,
            wander: 2.0,
            away_nap: 0.0,
            trip: Trip::None,
            play_hold: false,
            focus_wait: 45.0,
            focus_act: false,
            stare: 0.0,
            mouse_move: 0.0,
            charm: Spring::default(),
            tag: Spring::default(),
            policy: trained(species),
            on_foot: false,
            body,
            sim,
            state: State::Act(Mood::Happy),
            clock: 0.0,
            length: seconds(species, Mood::Happy),
            variant: 0,
            turn: 0.0,
            left: false,
            posing: 1.0,
            posture,
            eyes: Eyes::Open,
            look: Default::default(),
            ears: Default::default(),
            tail: Rope::new(rest.rope),
            drape: Drape::new(rest.drape),
            squash: Spring::resting(1.0),
            height: [rest.position.z; 2],
            away: false,
            scatter_wait: 0.0,
            blink: 2.0,
            still: 0.0,
            until_trick: 6.0,
            petting: 0.0,
            petted: 0.0,
            thrill: 0.0,
            pointer: None,
            pointer_speed: 0.0,
            dice: Dice(seed | 1),
            puffs: Vec::new(),
            puff_wait: 0.0,
            sounds: Vec::new(),
            lag: 0.0,
            before: rest,
            after: rest,
            anchor_before: Vec2::ZERO,
            anchor_after: Vec2::ZERO,
            reported: Vec2::ZERO,
            mend: None,
            age: 0.0,
            grip: species.habits().grip,
            press: None,
            leash: Leash::new(),
            loft: Loft::GROUNDED,
            bob: Bob::hanging(0.2),
            trail: Default::default(),
            swung: Vec2::ZERO,
            hover: 0.0,
            taut: 0.0,
            depth: 0.0,
            lifted_from: (Loft::GROUNDED, Vec2::ZERO),
            rise: 0.0,
            drift: Vec2::ZERO,
            way: Vec2::X,
            rolls: 1.0,
            rolled: 0.0,
            pointer_was: None,
            pointer_way: Vec2::ZERO,
            floor: 0.0,
            footing: 0.0,
            slide: Vec2::ZERO,
            daze: Daze::default(),
            stars: 0.0,
            rush: 0.0,
            airy: 0.0,
            bound: 0.0,
            glider: Glider::DOWN,
            swimmer: Swimmer::STILL,
            lean: Default::default(),
            smear: Spring::default(),
            pace: Vec2::ZERO,
            ground: Vec2::ZERO,
            swat: Swat::new(Tap::of(species)),
            lunge: Default::default(),
            errand: None,
            since_click: f32::INFINITY,
            seek: None,
            model,
        };
        pet.after = pet.compose();
        pet.tail = Rope::new(pet.after.rope);
        pet.drape = Drape::new(pet.after.drape);
        pet.before = pet.after;
        pet
    }

    pub fn dress(&mut self, coat: usize, accessory: Accessory) {
        self.wear(Arc::new(Model::dressed(self.species, coat, accessory, self.outfit, crate::model::CELL)));
    }

    pub fn host(&mut self, mut house: House) {
        let origin = self.reported;
        for spot in [&mut house.home, &mut house.food, &mut house.water] {
            if let Some(at) = spot.as_mut() {
                *at += origin;
            }
        }
        let entering = house.focus && !self.house.focus;
        self.house = house;
        if entering {
            self.focus_wait = self.dice.range(30.0, 60.0);
            self.focus_act = false;
            self.seek = None;
            self.mark = self.bed_spot();
        }
    }

    pub fn seen(&self) -> Vec2 {
        self.reported
    }

    pub fn here(&self) -> Vec2 {
        self.sim.position.truncate()
    }

    pub fn occupied(&self) -> bool {
        self.hidden()
            || matches!(
                self.mood(),
                Some(Mood::Held | Mood::Fall | Mood::Tumble | Mood::Hide | Mood::Emerge | Mood::Dizzy)
            )
    }

    pub fn go_for(&mut self, spot: Option<Vec2>) {
        self.seek = spot.map(|at| self.reported + at);
    }

    pub fn leave_bed(&mut self) {
        if matches!(
            self.trip,
            Trip::Walking { .. } | Trip::Circling { .. } | Trip::Settled | Trip::Waking | Trip::Stretching
        ) {
            self.trip = Trip::None;
        }
        if self.mood() == Some(Mood::Nap) {
            self.begin(Mood::Wake);
        }
    }

    pub fn hold_for_play(&mut self, on: bool) {
        self.play_hold = on;
        if !on {
            return;
        }
        self.trip = Trip::None;
        if self.mood() == Some(Mood::Nap) {
            self.begin(Mood::Wake);
        }
    }

    pub fn place(&self) -> Vec2 {
        self.sim.position.truncate()
    }

    pub fn swat_at(&mut self, spot: Vec2) {
        let _ = self.reach_for(spot);
    }

    pub fn following(&self) -> bool {
        !self.house.live || self.company > 0.0
    }

    pub fn watching_home(&self) -> bool {
        self.house.live && !self.house.focus && self.company > 0.0
    }

    pub fn wants_bowl(&self) -> bool {
        self.house.live
            && self.house.bowls
            && ((self.needs.hunger < 0.45 && self.house.food.is_some() && self.house.food_fill > 0.05)
                || (self.needs.thirst < 0.45 && self.house.water.is_some() && self.house.water_fill > 0.05))
    }

    fn finishing_home_walk(&self) -> bool {
        self.house.live
            && !self.house.focus
            && matches!(
                self.trip,
                Trip::Waking | Trip::Stretching | Trip::Walking { .. } | Trip::Circling { .. }
            )
    }

    pub fn wear(&mut self, model: Arc<Model>) {
        self.model = model;
    }

    pub fn race_with(&mut self, policy: Policy) {
        self.policy = policy;
        self.on_foot = true;
    }

    pub fn mood(&self) -> Option<Mood> {
        match self.state {
            State::Act(m) => Some(m),
            _ => None,
        }
    }

    pub fn start(&mut self, mood: Mood) {
        if !matches!(self.mood(), Some(Mood::Held | Mood::Fall | Mood::Tumble)) {
            self.begin(mood);
        }
    }

    pub fn hide(&mut self) {
        self.away = true;
    }

    pub fn emerge(&mut self) {
        self.away = false;
    }

    pub fn tuck_away(&mut self) {
        self.state = State::Gone;
        self.sounds.clear();
        self.puffs.clear();
        self.stand_still();
        self.loft = Loft::GROUNDED;
        self.glider = Glider::DOWN;
        self.stars = 0.0;
        self.after = self.compose();
        self.before = self.after;
    }

    pub fn hidden(&self) -> bool {
        self.state == State::Gone
    }

    pub fn set_off(&mut self) {
        self.state = State::Travel;
        self.clock = 0.0;
    }

    pub fn heading(&self) -> f32 {
        self.sim.heading()
    }

    pub fn wanted_fps(&self) -> f32 {
        let glued = self.leash.taut;
        match self.state {
            State::Gone => 2.0,
            State::Act(Mood::Held) => FULL_RATE,
            _ if glued && self.leash.velocity.length() > 0.02 => FULL_RATE,
            _ if self.is_stirred() => 60.0,
            _ if !self.puffs.is_empty() && self.mood() != Some(Mood::Nap) => 60.0,
            State::Travel | State::Face(_) => 60.0,
            State::Act(Mood::Nap) if self.clock > 2.0 => 12.0,
            State::Act(Mood::Idle) if self.clock > 1.5 && !glued => 24.0,
            State::Act(_) => 60.0,
        }
    }

    fn is_stirred(&self) -> bool {
        let jelly = self.lean.iter().chain([&self.smear]).any(|s| s.at.abs() > 0.004 || s.speed.abs() > 0.05);
        jelly
            || self.glider.aloft > 0.0
            || self.floor.abs() > 0.05
            || self.stars > 0.01
            || !self.loft.is_grounded()
    }

    pub fn nudge(&mut self, by: Vec2) {
        self.reported += by;
        if self.leash.taut {
            return;
        }
        self.carry(by);
        self.tail.shift(-by.extend(0.0));
        self.drape.shift(-by.extend(0.0));
        self.anchor_before += by;
        self.anchor_after += by;
        self.ground += by;
    }

    pub fn sounds(&mut self) -> std::vec::Drain<'_, Sound> {
        self.sounds.drain(..)
    }

    pub fn update(&mut self, seconds: f32, input: Input) -> Vec2 {
        let pointer = input.pointer.map(|p| self.reported + p);
        let dt = seconds.clamp(0.0, MAX_CATCH_UP);
        let was = self.pointer.or(pointer);
        if let (Some(a), Some(b)) = (self.pointer, pointer) {
            let speed = (b - a).length() / seconds.max(1e-3);
            self.pointer_speed += (speed.min(40.0) - self.pointer_speed) * (dt * 10.0).min(1.0);
            if (b - a).length() > 0.02 && self.following() {
                self.still = 0.0;
            }
        }
        self.mouse_move = match (self.pointer, pointer) {
            (Some(was), Some(now)) => was.distance(now),
            _ => 0.0,
        };
        self.pointer = pointer;
        self.since_click += dt;
        self.feel_press(input.held, dt);
        if input.clicked {
            self.clicked();
        }
        if input.scroll.is_finite() && !matches!(self.state, State::Gone | State::Act(Mood::Held)) {
            self.floor = (self.floor + input.scroll * NOTCH).clamp(-12.0, 12.0);
        }
        let mut ago = self.lag + dt;
        self.lag = ago;
        while self.lag >= TICK {
            self.lag -= TICK;
            ago -= TICK;
            self.pointer = match (was, pointer) {
                (Some(a), Some(b)) => Some(b.lerp(a, (ago / dt.max(1e-6)).clamp(0.0, 1.0))),
                _ => pointer,
            };
            self.tick();
        }
        self.pointer = pointer;
        let part = self.lag / TICK;
        let walked = self.anchor_before.lerp(self.anchor_after, part);
        let at = self.leash.shown(pointer, walked, part, dt);
        let travel = at - self.reported;
        self.reported = at;
        if at.length() > 64.0 {
            self.recentre(at);
        }
        travel
    }

    pub fn pose(&self) -> Pose {
        self.before.lerp(&self.after, self.lag / TICK)
    }

    pub fn has_puffs(&self) -> bool {
        !self.puffs.is_empty() || self.stars > 0.01
    }

    fn circling_stars(&self) -> impl Iterator<Item = Sprite> {
        let count = if self.stars > 0.01 { STARS } else { 0 };
        let b = &self.model.blueprint;
        let bones = (count > 0).then(|| self.pose().bones(b));
        let crown = bones.map_or(Vec3::ZERO, |m| m[HEAD].transform_point3(b.head_centre));
        let middle = ground_to_screen(crown + Vec3::Z * (b.head_radius.z + 0.07));
        let turn = (self.age + self.lag) * TAU * 0.7;
        (0..count).map(move |i| {
            let around = Vec2::from_angle(turn + i as f32 * TAU / STARS as f32);
            let near = 0.85 + 0.2 * around.y;
            Sprite {
                glyph: Glyph::Star,
                at: middle + around * vec2(b.head_radius.y + 0.07, 0.075),
                size: 0.075 * near * self.stars,
                alpha: self.stars,
            }
        })
    }

    pub fn draw(&self, canvas: &mut Canvas, scale: f32, outline: Outline, fine: bool) {
        canvas.draw(&self.model, &self.pose(), &Shot { scale, outline, shadow: true, fine });
        for star in self.circling_stars() {
            canvas.sprite(&star, scale);
        }
        for p in &self.puffs {
            let t = p.age / p.life;
            canvas.sprite(
                &Sprite {
                    glyph: p.glyph,
                    at: p.at,
                    size: p.size * (t * 6.0).min(1.0),
                    alpha: ((1.0 - t) * 3.0).min(1.0),
                },
                scale,
            );
        }
    }

    pub fn draw_portrait(&self, canvas: &mut Canvas, scale: f32, outline: Outline) {
        let b = &self.model.blueprint;
        let mut pose = Pose::rest(b);
        pose.head = Quat::from_rotation_y(-0.25);
        let aside = if b.swim.is_some() && b.arms.is_empty() { 0.33 } else { 0.42 };
        if b.swim.is_some_and(|s| s.stroke == Stroke::Slither) {
            pose.bend.y = -0.25;
            pose.tail.iter_mut().zip(SNAKING).for_each(|(link, turn)| link.y += turn);
        }
        pose = pose.turned(b, Quat::from_rotation_z(-PI * aside));
        canvas.draw(&self.model, &pose, &Shot { scale, outline, shadow: false, fine: true });
    }

    fn recentre(&mut self, by: Vec2) {
        self.carry(-by);
        self.tail.shift(by.extend(0.0));
        self.drape.shift(by.extend(0.0));
        self.anchor_before -= by;
        self.anchor_after -= by;
        self.reported -= by;
        self.ground -= by;
        self.leash.shift(by);
        self.daze.shift(by);
        self.swat.shift(by);
        let moved =
            [&mut self.pointer, &mut self.pointer_was, &mut self.errand, &mut self.mark, &mut self.seek];
        moved.into_iter().flatten().for_each(|p| *p -= by);
        for spot in [&mut self.house.home, &mut self.house.food, &mut self.house.water] {
            if let Some(p) = spot.as_mut() {
                *p -= by;
            }
        }
        if let Some(press) = &mut self.press {
            press.from -= by;
        }
    }

    fn carry(&mut self, by: Vec2) {
        let by = by.extend(0.0);
        self.sim.position += by;
        for f in &mut self.sim.feet {
            *f += by;
        }
    }

    fn swivel(&mut self, by: f32) {
        let turn = Quat::from_rotation_z(by);
        let s = &mut self.sim;
        s.rotation = (turn * s.rotation).normalize();
        s.velocity = turn * s.velocity;
        s.spin = turn * s.spin;
        for (f, v) in s.feet.iter_mut().zip(&mut s.feet_velocity) {
            *f = s.position + turn * (*f - s.position);
            *v = turn * *v;
        }
    }

    fn feel_press(&mut self, held: bool, dt: f32) {
        let Some(at) = self.pointer.filter(|_| held) else {
            self.press = None;
            return;
        };
        let on = self.is_under(at);
        let press = self.press.get_or_insert(Press { from: at, age: 0.0, on, moved: false });
        press.age += dt;
        press.moved |= flattened(at - press.from).length() > DRAGGED;
    }

    fn is_under(&self, at: Vec2) -> bool {
        let b = &self.model.blueprint;
        let tall = (b.head_centre.z + b.head_radius.z * 0.6) * PITCH.cos();
        let at = flattened(at - self.reported);
        let near = at - Vec2::Y * at.y.clamp(0.1, tall.max(0.2));
        near.length() < BODY_WIDE && self.state != State::Gone && !self.after.is_sunk()
    }

    fn clicked(&mut self) {
        if self.house.focus {
            return;
        }
        let near = self.pointer_gap().is_some_and(|g| g.length() < LEAVE);
        if self.house.live && !self.house.focus {
            self.company = 30.0;
        }
        if self.house.tool == Tool::Treat && near {
            self.needs.treat();
            self.begin(Mood::Happy);
            return;
        }
        let quick = self.since_click < DOUBLE;
        self.since_click = 0.0;
        self.still = 0.0;
        self.cancel_trip();
        match self.state {
            State::Act(
                Mood::Play
                | Mood::Hide
                | Mood::Emerge
                | Mood::Held
                | Mood::Fall
                | Mood::Tumble
                | Mood::Dizzy
                | Mood::Shake,
            )
            | State::Gone => {}
            State::Act(Mood::Nap) => {
                self.begin(Mood::Wake);
                self.step_off_bed();
            }
            _ if quick && near => self.begin(Mood::Play),
            State::Act(Mood::Tap) => self.swat.next = self.pointer,
            _ => {
                let spot = self.pointer.unwrap_or(self.reported);
                if !self.reach_for(spot) {
                    self.errand = Some(spot);
                    self.thrill = 2.5;
                    self.puff(Glyph::Bang, 0.13);
                }
            }
        }
    }

    fn reach_for(&mut self, spot: Vec2) -> bool {
        let b = &self.model.blueprint;
        let away = spot - self.sim.position.truncate();
        let heading = self.sim.heading() + if self.posing > 0.5 { self.posture[YAW].at } else { 0.0 };
        let Some(plan) = self.swat.plan(b, away, heading, self.leash.taut) else {
            return false;
        };
        if let State::Act(mood) = self.state {
            self.finish(mood);
        }
        self.errand = None;
        self.begin(Mood::Tap);
        self.turn = wrap(plan.facing - self.sim.heading());
        self.left = plan.paw == 1;
        self.swat.aim(spot, plan, wrap(plan.facing - heading));
        self.length = self.swat.seconds();
        true
    }

    fn gap(&self) -> Option<Vec2> {
        self.aim().map(|p| p - self.sim.position.truncate())
    }

    fn aim(&self) -> Option<Vec2> {
        let spot = if self.play_hold {
            self.seek.or(self.pointer)
        } else if matches!(self.trip, Trip::Walking { .. }) {
            self.bed_spot().or(self.pointer)
        } else if let Trip::Circling { age } = self.trip {
            self.bed_spot().map(|bed| if age >= bed::CIRCLE { bed } else { bed + circle_at(age) })
        } else if self.trip == Trip::Settled {
            self.bed_spot().or(self.pointer)
        } else if let Some(spot) = self.seek {
            Some(spot)
        } else if self.following() {
            self.pointer
        } else {
            self.mark.or(self.house.home).or(self.pointer)
        };
        if self.house.focus { None } else { spot }
    }

    pub fn walking_to_bed(&self) -> bool {
        matches!(self.trip, Trip::Walking { .. } | Trip::Circling { .. })
    }

    pub fn settled_on_bed(&self) -> bool {
        self.trip == Trip::Settled && self.mood() == Some(Mood::Nap)
    }

    fn bed_spot(&self) -> Option<Vec2> {
        bed::bed_spot(self.house.home, self.house.home_style)
    }

    pub fn nap_at_home(&mut self) {
        self.nap_now();
    }

    fn nap_now(&mut self) {
        if self.play_hold {
            return;
        }
        if self.house.focus {
            self.trip = Trip::Settled;
            self.mark = self.bed_spot();
            if self.mood() != Some(Mood::Nap) {
                self.begin(Mood::Nap);
            }
            return;
        }
        if matches!(
            self.trip,
            Trip::Walking { .. } | Trip::Circling { .. } | Trip::Settled | Trip::Waking | Trip::Stretching
        ) {
            return;
        }
        let Some(bed) = self.bed_spot() else {
            self.begin(Mood::Nap);
            return;
        };
        if self.house.live || bed::at_bed(self.here(), bed) {
            if bed::at_bed(self.here(), bed) {
                self.trip = Trip::Circling { age: 0.0 };
                self.begin_circle();
            } else {
                self.trip = Trip::Walking { age: 0.0 };
                self.state = State::Travel;
                self.clock = 0.0;
            }
        } else {
            self.begin(Mood::Nap);
        }
    }

    fn begin_circle(&mut self) {
        if let State::Act(mood) = self.state {
            self.finish(mood);
        }
        self.state = State::Travel;
        self.clock = 0.0;
    }

    fn step_off_bed(&mut self) {
        if let Some(bed) = self.bed_spot()
            && (self.trip == Trip::Settled || bed::at_bed(self.here(), bed))
        {
            self.mark = Some(bed + vec2(1.15, 0.32));
        }
    }

    fn engaged(&self) -> bool {
        let close = self.pointer_gap().is_some_and(|g| g.length() < 1.3);
        let moving = self.mouse_move > 0.02;
        let brush = self.house.tool == Tool::Brush && close && self.pointer_speed > 0.3;
        let petting = self.pointer_gap().is_some_and(|g| {
            let up = self.model.blueprint.head_centre.z * 0.55;
            let on = vec2(g.x, (g.y - up / PITCH.tan()) * 0.5);
            on.length() < 0.5
        }) && (0.4..9.0).contains(&self.pointer_speed);
        (close && moving) || brush || petting
    }

    fn cancel_trip(&mut self) {
        self.away_nap = 0.0;
        if !matches!(self.trip, Trip::None | Trip::Settled) {
            self.trip = Trip::None;
        }
    }

    fn stretch_mood(&self) -> Mood {
        bed::stretch_mood(self.species)
    }

    fn named_mood(&self, words: &[&str]) -> Option<Mood> {
        self.species.habits().moves.iter().find_map(|step| {
            let label = step.label.to_ascii_lowercase();
            words.iter().any(|word| label.contains(word)).then_some(step.mood)
        })
    }

    fn focus_calm(&mut self) -> Mood {
        match (self.dice.unit() * 4.0) as u8 {
            0 => self.named_mood(&["loaf"]).unwrap_or(Mood::Idle),
            1 => self.named_mood(&["groom", "wash", "scratch"]).unwrap_or(Mood::Scratch),
            2 => self.stretch_mood(),
            _ => Mood::Yawn,
        }
    }

    fn keep_focus(&mut self) {
        if !self.house.focus || self.away {
            return;
        }
        self.seek = None;
        if let Some(bed) = self.bed_spot() {
            let by = bed - self.sim.position.truncate();
            if by != Vec2::ZERO {
                self.carry(by);
            }
            self.mark = Some(bed);
        }
        if matches!(self.state, State::Travel | State::Face(_)) {
            self.focus_act = false;
            self.trip = Trip::Settled;
            self.begin(Mood::Nap);
        }
    }

    fn tend_focus(&mut self) {
        if !self.house.focus || self.away {
            return;
        }
        if matches!(
            self.mood(),
            Some(
                Mood::Hide
                    | Mood::Emerge
                    | Mood::Held
                    | Mood::Fall
                    | Mood::Tumble
                    | Mood::Dizzy
                    | Mood::Happy
            )
        ) {
            return;
        }
        if self.focus_act {
            if self.mood().is_some_and(|mood| mood != Mood::Nap && mood != Mood::Idle) {
                return;
            }
            self.focus_act = false;
            self.focus_wait = self.dice.range(30.0, 60.0);
            self.trip = Trip::Settled;
            self.begin(Mood::Nap);
            return;
        }
        if self.mood() != Some(Mood::Nap) {
            self.trip = Trip::Settled;
            self.begin(Mood::Nap);
        }
        self.focus_wait -= TICK;
        if self.focus_wait <= 0.0 {
            self.focus_act = true;
            self.trip = Trip::None;
            self.begin(Mood::Wake);
        }
    }

    fn tend_bed_nap(&mut self) {
        if self.play_hold {
            self.trip = Trip::None;
            return;
        }
        if self.house.focus {
            if self.mood() == Some(Mood::Nap) {
                self.trip = Trip::Settled;
            } else if matches!(
                self.trip,
                Trip::Walking { .. } | Trip::Circling { .. } | Trip::Waking | Trip::Stretching
            ) {
                self.trip = Trip::None;
            }
            return;
        }
        if self.away {
            self.cancel_trip();
            self.trip = Trip::None;
            return;
        }
        if self.house.home.is_none() {
            self.away_nap = 0.0;
            if !matches!(self.trip, Trip::None) {
                self.trip = Trip::None;
            }
            return;
        }
        if self.occupied() {
            if matches!(
                self.trip,
                Trip::Waking | Trip::Stretching | Trip::Walking { .. } | Trip::Circling { .. }
            ) {
                self.cancel_trip();
            }
            return;
        }
        if matches!(self.trip, Trip::Waking) && self.mood() != Some(Mood::Wake) {
            self.cancel_trip();
            return;
        }
        if matches!(self.trip, Trip::Stretching) && self.mood() != Some(self.stretch_mood()) {
            self.cancel_trip();
            return;
        }
        if matches!(self.trip, Trip::Walking { .. }) {
            if let Trip::Walking { age } = &mut self.trip {
                *age += TICK;
            }
            let arrived = self.bed_spot().is_some_and(|bed| bed::at_bed(self.here(), bed));
            let late = matches!(self.trip, Trip::Walking { age } if age >= bed::WALK_LIMIT);
            if arrived || late {
                self.trip = Trip::Circling { age: 0.0 };
                self.state = State::Travel;
                self.clock = 0.0;
            }
            return;
        }
        if let Trip::Circling { age } = self.trip {
            let age = age + TICK;
            let centred = self.bed_spot().is_some_and(|bed| self.here().distance(bed) < 0.45);
            if age >= bed::CIRCLE && centred {
                self.trip = Trip::Settled;
                self.mark = self.bed_spot();
                self.begin(Mood::Nap);
            } else {
                self.trip = Trip::Circling { age };
            }
            return;
        }
        if self.house.live
            && self.trip == Trip::Settled
            && self.mood() == Some(Mood::Nap)
            && self.house.bowls
            && ((self.needs.hunger < 0.45 && self.house.food.is_some() && self.house.food_fill > 0.05)
                || (self.needs.thirst < 0.45 && self.house.water.is_some() && self.house.water_fill > 0.05))
        {
            self.begin(Mood::Wake);
            self.step_off_bed();
            self.trip = Trip::None;
            return;
        }
        if self.mood() != Some(Mood::Nap) {
            if self.trip == Trip::Settled {
                self.trip = Trip::None;
            }
            if !matches!(self.trip, Trip::Waking | Trip::Stretching) {
                self.away_nap = 0.0;
            }
            return;
        }
        if self.trip == Trip::Settled {
            return;
        }
        let Some(bed) = self.bed_spot() else {
            self.away_nap = 0.0;
            return;
        };
        if bed::at_bed(self.here(), bed) {
            self.away_nap = 0.0;
            if self.trip != Trip::Settled {
                self.trip = Trip::Circling { age: 0.0 };
                self.begin_circle();
            }
            return;
        }
        if self.house.live {
            self.away_nap = 0.0;
            if let State::Act(mood) = self.state {
                self.finish(mood);
            }
            self.trip = Trip::Walking { age: 0.0 };
            self.state = State::Travel;
            self.clock = 0.0;
            return;
        }
        self.away_nap += TICK;
        if self.away_nap >= bed::AWAY_NAP {
            self.away_nap = 0.0;
            self.trip = Trip::Waking;
            self.begin(Mood::Wake);
        }
    }

    fn pointer_gap(&self) -> Option<Vec2> {
        self.pointer.map(|p| p - self.sim.position.truncate())
    }

    fn begin(&mut self, mood: Mood) {
        let was = self.state;
        self.state = State::Act(mood);
        self.clock = 0.0;
        self.length = seconds(self.species, mood);
        self.variant = (self.dice.unit() * 12.0) as u32;
        self.puff_wait = 0.25;
        self.scatter_wait = 0.0;
        let known = self.species.habits().known(mood);
        if self.house.focus {
            self.left = self.sim.heading().cos() < 0.0;
            self.turn = 0.0;
        } else {
            let view = known.map_or(FACING, |m| m.view);
            let across = self.sim.heading().cos();
            let toward = self.gap().map_or(1.0, |g| g.x);
            self.left = if across.abs() < 0.2 { toward < 0.0 } else { across < 0.0 };
            let toward = if self.left { -1.0 } else { 1.0 };
            self.turn = wrap(toward * view - PI * 0.5 - self.sim.heading());
        }
        let heard = known.and_then(|m| m.sound);
        self.sounds.extend(heard);
        match mood {
            Mood::Play => self.puff(Glyph::Spark, 0.15),
            Mood::Held => self.sounds.push(Sound::Call),
            Mood::Wake => self.sounds.push(Sound::Yawn),
            Mood::Idle => {
                self.until_trick = self.dice.range(4.0, 10.0);
                if !matches!(was, State::Act(_)) {
                    self.sounds.push(Sound::Greet);
                }
            }
            _ => {}
        }
    }

    fn scatter(&mut self, glyph: Glyph) {
        let turn = self.dice.range(0.0, TAU);
        let out = Vec2::from_angle(turn) * vec2(1.0, PITCH.sin());
        let wide = self.model.den.wide * self.dice.range(0.55, 1.05);
        let (rise, size, life) = match glyph {
            Glyph::Bubble => (self.dice.range(-0.55, -0.25), self.dice.range(0.04, 0.09), 0.9),
            Glyph::Ink => (self.dice.range(-0.12, 0.10), self.dice.range(0.09, 0.16), 1.1),
            _ => (self.dice.range(-0.35, -0.10), self.dice.range(0.07, 0.13), 0.55),
        };
        if self.puffs.len() < 14 {
            let drift = out * 0.45 + vec2(0.0, rise);
            self.puffs.push(Puff { glyph, at: out * wide, drift, age: 0.0, life, size });
        }
    }

    fn puff(&mut self, glyph: Glyph, size: f32) {
        let b = &self.model.blueprint;
        let ahead = Quat::from_rotation_z(self.sim.heading()) * (b.head_centre - b.mass.centre).with_z(0.0);
        let top = ahead + Vec3::Z * (b.head_centre.z + b.head_radius.z * 0.9);
        let side = self.dice.range(-0.22, 0.22);
        let at = ground_to_screen(top) + vec2(side + 0.12, -0.10);
        let drift = vec2(self.dice.range(-0.08, 0.16), self.dice.range(-0.42, -0.26));
        if self.puffs.len() < 8 {
            self.puffs.push(Puff { glyph, at, drift, age: 0.0, life: 1.25, size });
        }
    }

    fn tick(&mut self) {
        self.clock += TICK;
        self.age = (self.age + TICK) % AGES;
        self.footing -= TICK;
        self.still += TICK;
        self.thrill -= TICK;
        self.petted -= TICK;
        self.puff_wait -= TICK;
        for p in &mut self.puffs {
            p.age += TICK;
            p.at += p.drift * TICK;
        }
        self.puffs.retain(|p| p.age < p.life);
        self.blink -= TICK;
        if self.blink < -0.13 {
            self.blink = self.dice.range(1.6, 5.5);
        }

        self.feel_motion();
        self.live();
        self.tend_bed_nap();
        self.keep_focus();
        self.tend_focus();
        self.think();
        self.keep_focus();
        self.hold_leash();
        let act = self.act();
        self.move_body(&act);
        self.settle_springs(&act);
        self.tap_spot();
        self.fly();

        self.scatter_wait -= TICK;
        if let Some(glyph) = act.scatter
            && self.scatter_wait < 0.0
        {
            self.scatter_wait = 0.045;
            self.scatter(glyph);
        }

        self.before = self.after;
        self.anchor_before = self.anchor_after;
        self.anchor_after = self.sim.position.truncate();
        self.after = self.compose();
        self.sway_flesh();
        self.pointer_was = self.pointer;
    }

    fn sway_flesh(&mut self) {
        let z = self.after.position.z;
        let [last, older] = self.height;
        let push = ((z - 2.0 * last + older) / (TICK * TICK)).clamp(-50.0, 50.0);
        self.height = [z, last];
        let dangling = self.mood() == Some(Mood::Held);
        self.squash.pull(1.0 - if dangling { 0.0 } else { 0.003 * push }, 26.0, 0.35, TICK);
        if !dangling {
            self.after.stretch *= self.squash.at.clamp(0.82, 1.14);
        }

        let goal = self.after.rope.map(|p| p + self.ground.extend(0.0));
        self.depth = match self.mood() {
            _ if self.after.is_sunk() => f32::NEG_INFINITY,
            Some(Mood::Held) => -1.0,
            _ => (self.depth.max(-1.0) + TICK * 2.6).min(0.0),
        };
        self.tail.follow(goal, self.depth, TICK);
        self.after.rope = self.tail.seen_from(self.ground);

        let hang = self.after.drape.map(|p| p + self.ground.extend(0.0));
        self.drape.follow(hang, TICK);
        self.after.drape = self.drape.seen_from(self.ground);

        let pace = (self.sim.velocity.truncate().length() / self.body.gait.max_speed).max(self.airy * 1.3);
        let loose = 0.4 + self.model.blueprint.temperament.floppy;
        self.ears[0].pull(-0.40 * pace * loose - 0.012 * push * loose, 22.0 - 6.0 * loose, 0.30, TICK);
        self.ears[1].pull(-0.05 * self.sim.spin.z * loose, 20.0, 0.35, TICK);
    }

    fn live(&mut self) {
        self.needs.drift(TICK);
        self.house.food_fill = care::tend_bowl(self.house.food_fill);
        self.house.water_fill = care::tend_bowl(self.house.water_fill);
        if !self.house.bowls {
            let calm = Needs::default();
            self.needs.hunger = self.needs.hunger.max(calm.hunger);
            self.needs.thirst = self.needs.thirst.max(calm.thirst);
        }
        self.company = (self.company - TICK).max(0.0);
        if self.mood() == Some(Mood::Nap) {
            self.needs.rest(TICK);
        }
        let swing = self.sim.velocity.truncate().length();
        self.charm.pull(-swing * 0.08, 14.0, 0.35, TICK);
        self.tag.pull(swing * 0.05, 12.0, 0.4, TICK);
        if self.house.tool == Tool::Brush
            && self.pointer_gap().is_some_and(|g| g.length() < 0.7)
            && self.pointer_speed > 0.3
        {
            self.needs.brush(TICK);
            self.petting = (self.petting + TICK).min(1.5);
            if self.puff_wait < 0.0 {
                self.puff_wait = 0.35;
                self.puff(Glyph::Spark, 0.08);
            }
        }
        if self.house.live && !self.house.focus && self.company > 0.0 && self.engaged() {
            self.company = 30.0;
        }
        if (!self.house.live || self.following()) && self.seek.is_none() {
            return;
        }
        if self.house.focus {
            return;
        }
        let here = self.sim.position.truncate();
        if !self.finishing_home_walk()
            && self.seek.is_none()
            && self.house.bowls
            && self.needs.hunger < 0.45
            && let Some(food) = self.house.food
            && self.house.food_fill > 0.05
        {
            self.mark = Some(food);
            if here.distance(food) <= ARRIVE && !matches!(self.mood(), Some(Mood::Eat)) {
                self.begin(Mood::Eat);
                self.needs.feed();
                self.house.food_fill = care::tend_bowl((self.house.food_fill - care::BOWL_MEAL).max(0.0));
            }
            return;
        }
        if !self.finishing_home_walk()
            && self.seek.is_none()
            && self.house.bowls
            && self.needs.thirst < 0.45
            && let Some(water) = self.house.water
            && self.house.water_fill > 0.05
        {
            self.mark = Some(water);
            if here.distance(water) <= ARRIVE && !matches!(self.mood(), Some(Mood::Drink)) {
                self.begin(Mood::Drink);
                self.needs.drink();
                self.house.water_fill = care::tend_bowl((self.house.water_fill - care::BOWL_MEAL).max(0.0));
            }
            return;
        }
        if self.seek.is_some() {
            return;
        }
        if let Some(home) = self.house.home {
            self.wander -= TICK;
            let away = self.mark.is_none_or(|m| here.distance(m) < 0.4);
            if self.wander < 0.0 || away {
                let span = 1.3;
                let wander =
                    home + vec2(self.dice.range(-span, span), self.dice.range(-span * 0.6, span * 0.6));
                self.mark = Some(wander);
                self.wander = self.dice.range(3.0, 7.0);
            }
        }
        if let Some(pointer) = self.pointer {
            let near = pointer.distance(here);
            if near < 1.4 && self.pointer_speed < 0.4 {
                self.stare += TICK;
            } else if self.stare > 0.8 && self.pointer_speed > 0.4 && self.pointer_speed < 3.0 {
                self.begin(Mood::Play);
                self.stare = 0.0;
            } else if self.stare > 1.2 && self.pointer_speed > 3.0 {
                self.thrill = 2.0;
                self.stare = 0.0;
            } else if self.pointer_speed > 0.5 {
                self.stare = 0.0;
            }
        }
    }

    fn pastime(&mut self) -> Mood {
        let night = self.house.hour < 7.0 || self.house.hour > 21.0;
        let tired = self.needs.energy < 0.4 || night;
        let roll = self.dice.unit();
        if tired && roll < 0.34 {
            return Mood::Nap;
        }
        if self.needs.hunger < 0.4 && roll < 0.35 {
            return Mood::Beg;
        }
        if self.needs.joy < 0.4 && roll < 0.28 {
            return Mood::Beg;
        }
        if roll < 0.42 {
            let tricks: Vec<Mood> = self.species.habits().tricks().map(|m| m.mood).collect();
            if !tricks.is_empty() {
                return tricks[(self.dice.unit() * tricks.len() as f32) as usize % tricks.len()];
            }
        }
        const CHOICES: [Mood; 12] = [
            Mood::Yawn,
            Mood::Scratch,
            Mood::Roll,
            Mood::Beg,
            Mood::Sniff,
            Mood::Sneeze,
            Mood::Leap,
            Mood::ChaseTail,
            Mood::Wobble,
            Mood::Happy,
            Mood::Trick(0),
            Mood::Trick(3),
        ];
        let pick = CHOICES[(self.dice.unit() * CHOICES.len() as f32) as usize % CHOICES.len()];
        if self.species.habits().known(pick).is_some() || !matches!(pick, Mood::Trick(_)) {
            pick
        } else {
            Mood::Happy
        }
    }

    pub fn note_click(&mut self, _on_pet: bool) {
        if self.house.live && !self.house.focus {
            self.company = 30.0;
        }
    }

    pub fn bathe(&mut self) {
        self.needs.bathe();
        self.begin(Mood::Shake);
        self.puff(Glyph::Bubble, 0.12);
    }

    pub fn emote(&self) -> Option<char> {
        let near = self.pointer_gap().is_some_and(|g| g.length() < 1.1);
        if !near {
            return None;
        }
        Some(if self.mood() == Some(Mood::Nap) {
            'z'
        } else if self.needs.hunger < 0.4 || self.needs.thirst < 0.4 {
            '!'
        } else if self.needs.joy > 0.75 {
            '♥'
        } else if self.company > 0.0 {
            '?'
        } else {
            '♪'
        })
    }

    fn think(&mut self) {
        let gap = self.gap();
        let roaming = self.leash.taut && self.leash.roam > STROLLING;
        let far = if self.leash.taut { roaming } else { gap.is_some_and(|g| g.length() > LEAVE) };
        let stroked = self.pointer_gap().is_some_and(|g| {
            let up = self.model.blueprint.head_centre.z * 0.55;
            let on = vec2(g.x, (g.y - up / PITCH.tan()) * 0.5);
            on.length() < 0.5
        }) && (0.4..9.0).contains(&self.pointer_speed);
        self.petting = (self.petting + if stroked { TICK } else { -TICK * 0.6 }).clamp(0.0, 1.5);

        if self.away && matches!(self.state, State::Act(Mood::Emerge)) {
            self.finish(Mood::Emerge);
            self.begin(Mood::Hide);
        } else if !self.away && matches!(self.state, State::Act(Mood::Hide)) {
            self.finish(Mood::Hide);
            self.begin(Mood::Emerge);
        } else if self.away && !matches!(self.state, State::Act(Mood::Hide | Mood::Emerge) | State::Gone) {
            if let State::Act(mood) = self.state {
                self.finish(mood);
            }
            self.begin(Mood::Hide);
        }
        if !self.away && self.is_upset() {
            return;
        }
        match self.state {
            State::Gone => {
                if !self.away {
                    self.begin(Mood::Emerge);
                }
            }
            State::Travel => {
                let Some(g) = gap else {
                    self.state = State::Face(self.camera_side());
                    return;
                };
                if let Some(spot) = self.errand {
                    let moved_on = self.pointer.is_some_and(|p| p.distance(spot) > ERRAND);
                    if moved_on {
                        self.errand = None;
                    } else if self.reach_for(spot) {
                        return;
                    }
                }
                let there = if matches!(self.trip, Trip::Walking { .. }) {
                    g.length() < ARRIVE
                } else if self.leash.taut {
                    !roaming && self.clock > 0.15
                } else {
                    g.length() < ARRIVE
                };
                if there {
                    if matches!(self.trip, Trip::Walking { .. }) {
                        self.trip = Trip::Circling { age: 0.0 };
                        self.clock = 0.0;
                    } else if !matches!(self.trip, Trip::Circling { .. }) {
                        self.state = State::Face(self.camera_side());
                        self.clock = 0.0;
                    }
                }
            }
            State::Face(to) => {
                if matches!(self.trip, Trip::Walking { .. }) {
                    self.trip = Trip::Circling { age: 0.0 };
                    self.state = State::Travel;
                    self.clock = 0.0;
                } else if far {
                    self.state = State::Travel;
                } else if wrap(to - self.sim.heading()).abs() < 0.22 || self.clock > 1.6 {
                    self.begin(Mood::Idle);
                }
            }
            State::Act(mood) => {
                let resting = matches!(mood, Mood::Idle | Mood::Nap);
                if self.petting > 0.55 && self.petted < 0.0 && resting {
                    self.petting = 0.0;
                    self.petted = 4.0;
                    self.needs.pet();
                    self.begin(Mood::Happy);
                    return;
                }
                if self.clock > self.length {
                    if mood == Mood::Hide {
                        self.state = State::Gone;
                        self.puffs.clear();
                        return;
                    }
                    self.finish(mood);
                    if self.trip == Trip::Waking && mood == Mood::Wake {
                        self.trip = Trip::Stretching;
                        self.begin(self.stretch_mood());
                        return;
                    }
                    if self.trip == Trip::Stretching {
                        self.trip = Trip::Walking { age: 0.0 };
                        self.state = State::Travel;
                        self.clock = 0.0;
                        return;
                    }
                    if self.house.focus {
                        if mood == Mood::Wake && self.focus_act {
                            let next = self.focus_calm();
                            self.begin(next);
                            return;
                        }
                        self.focus_act = false;
                        self.focus_wait = self.dice.range(30.0, 60.0);
                        self.trip = Trip::Settled;
                        self.begin(Mood::Nap);
                        return;
                    }
                    self.begin(match mood {
                        Mood::Tumble if self.stars > 0.0 => Mood::Dizzy,
                        Mood::Tumble => Mood::Shake,
                        _ => Mood::Idle,
                    });
                    return;
                }
                let committed = matches!(
                    mood,
                    Mood::Hide | Mood::Emerge | Mood::Held | Mood::Fall | Mood::Tumble | Mood::Dizzy
                );
                if roaming && (!committed || (mood == Mood::Dizzy && self.clock > 0.9)) {
                    self.finish(mood);
                    self.state = State::Travel;
                    self.clock = 0.0;
                    return;
                }
                match mood {
                    Mood::Tap => {
                        if let Some(next) = self.swat.next
                            && self.swat.is_done_with_spot(self.clock)
                            && !self.reach_for(next)
                        {
                            self.errand = self.swat.next.take();
                        }
                    }
                    Mood::Nap if far && self.still < 0.5 && self.following() => self.begin(Mood::Wake),
                    Mood::Idle | Mood::Trick(_) | Mood::Happy if far && !self.house.focus => {
                        self.finish(mood);
                        self.state = State::Travel;
                        self.clock = 0.0;
                    }
                    Mood::Idle if self.house.focus => {
                        self.trip = Trip::Settled;
                        self.begin(Mood::Nap);
                    }
                    Mood::Idle if !self.play_hold && self.still > self.nap_delay() => self.nap_now(),
                    Mood::Idle => {
                        self.until_trick -= TICK;
                        if self.until_trick < 0.0 {
                            let mood = self.pastime();
                            if mood == Mood::Nap {
                                self.nap_now();
                            } else {
                                self.begin(mood);
                            }
                        }
                    }
                    _ => {}
                }
                if self.puff_wait < 0.0 {
                    match mood {
                        Mood::Nap => {
                            self.puff_wait = 1.5;
                            self.puff(Glyph::Zed, 0.085);
                        }
                        Mood::Happy => {
                            self.puff_wait = 0.5;
                            self.puff(Glyph::Heart, 0.10);
                        }
                        Mood::Trick(_) => {
                            self.puff_wait = 0.8;
                            match self.species.habits().known(mood).and_then(|m| m.sound) {
                                Some(Sound::Call) => self.puff(Glyph::Note, 0.10),
                                Some(Sound::Happy) => self.puff(Glyph::Heart, 0.09),
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn is_swimmer(&self) -> bool {
        self.model.blueprint.swim.is_some()
    }

    fn kicked_up(&self) -> Glyph {
        if self.is_swimmer() { Glyph::Bubble } else { Glyph::Dust }
    }

    fn stand_still(&mut self) {
        self.swimmer.drop_anchor();
        self.drift = Vec2::ZERO;
        self.rush = 0.0;
        self.airy = 0.0;
        self.floor = 0.0;
        self.taut = 0.0;
        self.lean = Default::default();
        self.smear = Spring::default();
        self.lunge = Default::default();
        self.leash.release();
    }

    fn feel_motion(&mut self) {
        let moved = match (self.pointer_was, self.pointer) {
            (Some(a), Some(b)) => b - a,
            _ => Vec2::ZERO,
        };
        self.pointer_way += (moved / TICK - self.pointer_way) * (1.0 - (-TICK / 0.05f32).exp());
        let watching = !matches!(self.state, State::Gone | State::Act(Mood::Nap));
        self.daze.watch(self.pointer.filter(|_| watching), TICK);
        self.floor *= (-TICK / FLOOR_STOPS).exp();
        if self.floor.abs() < 0.01 {
            self.floor = 0.0;
        }
        let dizzy = matches!(self.state, State::Act(Mood::Tumble | Mood::Dizzy)) && self.stars > 0.0;
        let seated = self.mood() == Some(Mood::Dizzy) && self.clock < crate::moves::DIZZY - 0.9;
        let up = if seated {
            1.0
        } else if dizzy {
            0.02
        } else {
            0.0
        };
        self.stars += (up - self.stars) * (1.0 - (-TICK * 7.0f32).exp());
        if self.stars < 0.01 && !dizzy {
            self.stars = 0.0;
        }
    }

    fn is_upset(&mut self) -> bool {
        let State::Act(mood) = self.state else {
            return self.is_grabbed() || self.is_tripped();
        };
        match mood {
            Mood::Hide | Mood::Emerge => false,
            Mood::Held => {
                if self.press.is_none() || self.pointer.is_none() {
                    self.let_go();
                }
                self.press.is_none()
            }
            Mood::Fall | Mood::Tumble => self.is_grabbed(),
            _ => self.is_grabbed() || self.is_tripped(),
        }
    }

    fn is_grabbed(&mut self) -> bool {
        let Some(press) = self.press.filter(|p| p.drags()) else {
            return false;
        };
        let caught = self.pointer_gap().is_some_and(|g| g.length() < POUNCE) && self.is_toying();
        let asleep = self.mood() == Some(Mood::Nap);
        if !press.on && (!caught || asleep || self.pointer_way.length() > 14.0) {
            return false;
        }
        let habit = self.species.habits().grip;
        let hangs_on = !press.on && habit != Grip::Flap && !self.is_swimmer();
        self.grip = if hangs_on { Grip::Cling } else { habit };
        self.cancel_trip();
        if let State::Act(mood) = self.state {
            self.finish(mood);
        }
        self.lifted_from = (self.loft, Vec2::ZERO);
        self.begin(Mood::Held);
        self.swat.next = None;
        self.errand = None;
        self.drift = Vec2::ZERO;
        self.rush = 0.0;
        self.bob = Bob::hanging(0.2);
        self.swung = flattened(self.pointer_way);
        self.hover = 0.0;
        if let Some(p) = self.pointer {
            self.leash.take(self.anchor_after, p);
            self.lifted_from.1 = self.leash.offset();
        }
        true
    }

    fn let_go(&mut self) {
        let thrown = flattened(self.pointer_way);
        self.drift = vec2(thrown.x, thrown.y * 0.8).clamp_length_max(FASTEST_THROW);
        self.rise = (thrown.y * 0.35).clamp(0.0, 1.7);
        if self.pointer.is_none() || self.pointer_way.length() < 0.4 {
            self.drift = Vec2::ZERO;
        }
        self.finish(Mood::Held);
        self.begin(Mood::Fall);
        self.leash.release();
    }

    fn land(&mut self) {
        self.squash.speed -= (0.8 + self.rise.abs() * 0.55).min(3.0);
        let kicked_up = self.kicked_up();
        for _ in 0..6 {
            self.scatter(kicked_up);
        }
        let fast = self.drift.length();
        self.rise = 0.0;
        self.finish(Mood::Fall);
        if fast > 3.4 && self.footing < 0.0 {
            self.tumble(self.drift, false);
        } else if self.daze.is_reeling() {
            self.sit_dizzily();
        } else {
            self.begin(Mood::Shake);
        }
    }

    fn is_tripped(&mut self) -> bool {
        let slipped = self.floor.abs() > SLIPS && self.footing < 0.0;
        if slipped {
            self.leave_act();
            self.tumble(Vec2::Y * self.floor, false);
            return true;
        }
        if !self.daze.is_reeling() || self.mood() == Some(Mood::Nap) {
            return false;
        }
        let running = if self.leash.taut { self.leash.velocity } else { self.sim.velocity.truncate() };
        self.leave_act();
        if self.state == State::Travel && running.length() > 0.6 {
            self.tumble(running, true);
        } else {
            self.sit_dizzily();
        }
        true
    }

    fn leave_act(&mut self) {
        if let State::Act(mood) = self.state {
            self.finish(mood);
        }
    }

    fn sit_dizzily(&mut self) {
        self.daze.give_in();
        self.stars = 0.02;
        self.begin(Mood::Dizzy);
    }

    fn tumble(&mut self, along: Vec2, dizzy: bool) {
        self.footing = FOOTING;
        self.begin(Mood::Tumble);
        self.turn = 0.0;
        self.way = along.normalize_or(Vec2::X);
        self.drift = along.clamp_length_max(FASTEST_THROW);
        self.rolls = if along.length() > 3.0 { 2.0 } else { 1.0 };
        self.rolled = 0.0;
        self.length = 0.35 + 0.42 * self.rolls;
        self.rush = 0.0;
        self.errand = None;
        if dizzy {
            self.daze.give_in();
            self.stars = 0.02;
        }
        let kicked_up = self.kicked_up();
        for _ in 0..3 {
            self.scatter(kicked_up);
        }
    }

    fn hold_leash(&mut self) {
        let hiding = matches!(self.state, State::Gone | State::Act(Mood::Hide | Mood::Emerge));
        let held = self.mood() == Some(Mood::Held);
        let Some(pointer) = self.pointer.filter(|_| held || (self.is_instant() && !hiding)) else {
            if self.leash.taut {
                self.leash.release();
            }
            return;
        };
        if !self.leash.taut {
            self.leash.take(self.anchor_after, pointer);
        }
        if held {
            let hung = vec2(0.0, -self.hover / PITCH.tan());
            let w = smooth(self.clock / LIFTING);
            self.leash.pull(pointer, self.lifted_from.1.lerp(hung, w), TICK);
        } else {
            let beside = self.leash.beside(self.pointer_way * TICK, TICK);
            self.leash.reel(pointer, beside, TICK);
        }
    }

    fn carry_along(&mut self, from: Vec2) {
        let mood = self.mood();
        match mood {
            Some(Mood::Fall | Mood::Held) => {}
            Some(Mood::Tumble) => {
                let late = |t: f32| t - 0.07 * (1.0 - (-t / 0.07).exp());
                let t = (late(self.clock / self.length) / late(1.0)).min(1.0);
                let rolled = self.rolls * TAU * t * (1.9 - 0.9 * t);
                let speed = ((rolled - self.rolled) / TICK * ROLL).max(0.0);
                let was = self.drift.length();
                self.drift = self.way * (was + (speed - was) * (1.0 - (-TICK * 14.0f32).exp()));
                self.rolled = rolled;
            }
            _ => {
                self.drift *= (-TICK * 7.0f32).exp();
                if self.drift.length() < 0.02 {
                    self.drift = Vec2::ZERO;
                }
            }
        }
        if self.state != State::Travel {
            self.rush *= (-TICK * 20.0f32).exp();
        }
        let floor = Vec2::Y * self.floor;
        let ahead = Vec2::from_angle(self.sim.heading());
        let hop = if mood == Some(Mood::Tap) {
            self.swat.hopped(self.clock) - self.swat.hopped(self.clock - TICK)
        } else {
            Vec2::ZERO
        };
        let own = matches!(mood, Some(Mood::Fall | Mood::Tumble));
        let base = if own { from } else { self.sim.position.truncate() };
        let carried = self.drift + ahead * self.rush + if own { Vec2::ZERO } else { floor };
        let taut = self.leash.taut;
        let target = if taut { self.leash.target() } else { base + carried * TICK + hop };
        self.carry(target - self.sim.position.truncate());

        let lunge = if taut
            && mood == Some(Mood::Tap)
            && self.clock < self.swat.strike() + self.swat.kind.seconds()
        {
            self.swat.hopped(self.clock)
        } else {
            Vec2::ZERO
        };
        self.lunge[0].pull(lunge.x, 24.0, 1.0, TICK);
        self.lunge[1].pull(lunge.y, 24.0, 1.0, TICK);

        let slid = target - self.ground;
        let lost = slid - slid.clamp_length_max(8.0 * TICK);
        self.tail.shift(-lost.extend(0.0));
        self.drape.shift(-lost.extend(0.0));
        self.ground = target;

        self.slide = if taut { self.leash.velocity } else { self.drift } + floor;
        let pace = if taut { self.leash.velocity } else { carried }.clamp_length_max(9.0);
        let jerk = (pace - self.pace).clamp_length_max(1.5);
        self.pace += jerk;
        let loose = if own || mood == Some(Mood::Held) { 0.0 } else { 1.0 };
        self.lean[0].speed -= jerk.x * 0.34 * loose;
        self.lean[1].speed -= jerk.y * 0.34 * loose;
        self.lean.iter_mut().for_each(|l| l.pull(0.0, 17.0, 0.32, TICK));
        self.smear.speed += jerk.dot(ahead) * 0.30 * loose;
        self.smear.pull(0.20 * self.airy, 19.0, 0.36, TICK);

        let g = self.body.gait;
        let over = if taut { self.leash.velocity.length() - g.max_speed * 0.95 } else { self.rush };
        let flying = if self.state == State::Travel && !self.glider.up && !self.is_swimmer() {
            smooth(over / (g.max_speed * 0.6))
        } else {
            0.0
        };
        let rate = if flying > self.airy { 7.0 } else { 6.0 };
        self.airy = (self.airy + (flying - self.airy).clamp(-rate * TICK, rate * TICK)).clamp(0.0, 1.0);
        self.bound = if self.airy > 0.0 { (self.bound + TICK * 1.9).fract() } else { 0.0 };
    }

    fn tap_spot(&mut self) {
        let tapping = (self.mood() == Some(Mood::Tap)).then_some(self.clock);
        if self.swat.step(tapping, TICK) {
            self.squash.speed -= 0.7;
            let at = ground_to_screen((self.swat.spot - self.sim.position.truncate()).extend(0.0));
            for side in [-1.0, 1.0] {
                let drift = vec2(side * self.dice.range(0.15, 0.3), -0.10);
                self.puffs.push(Puff { glyph: Glyph::Dust, at, drift, age: 0.0, life: 0.4, size: 0.055 });
            }
        }
    }

    fn fly(&mut self) {
        match self.mood() {
            Some(Mood::Held) => self.swing(),
            Some(Mood::Fall) => {
                self.rise -= DROP * TICK;
                self.loft.shift.z += self.rise * TICK;
                let keep = (-TICK * 11.0 * smooth(self.clock / 0.15 + 0.1)).exp();
                self.loft.shift.x *= keep;
                self.loft.shift.y *= keep;
                self.loft.turn = self.loft.turn.slerp(Quat::IDENTITY, 1.0 - keep).normalize();
                self.loft.nod += (1.0 - self.loft.nod) * (1.0 - keep);
                self.taut *= keep;
                if self.loft.shift.z <= 0.0 && self.rise < 0.0 {
                    self.loft.shift.z = 0.0;
                    self.land();
                }
            }
            Some(Mood::Tumble) => {
                let t = self.rolled / (self.rolls * TAU);
                let axis = Vec3::Z.cross(self.way.extend(0.0));
                self.loft.nod = 1.0;
                self.loft.turn = Quat::from_axis_angle(axis, self.rolled);
                self.loft.shift = Vec3::ZERO;
                let mut pose = self.stance_pose();
                self.loft.raise(&mut pose);
                let bounce = 0.10 * (self.rolled * 1.5).sin().abs() * (1.0 - t);
                self.loft.shift.z = (-self.lowest(&pose)).max(0.0) + bounce;
                if t >= 1.0 {
                    self.loft.turn = Quat::IDENTITY;
                }
            }
            _ => {
                self.taut *= (-TICK * 10.0f32).exp();
                self.loft.settle(12.0 * smooth(self.clock / 0.2), TICK);
            }
        }
    }

    fn swing(&mut self) {
        let b = &self.model.blueprint;
        let pose = self.stance_pose();
        let bones = pose.bones(b);
        let pivot = match self.grip {
            Grip::Cling => (pose.feet[0] + pose.feet[1]) * 0.5,
            Grip::Scruff | Grip::Flap => {
                let nape = b.spine.neck + vec3(-0.03, 0.0, b.neck_ring * 0.85);
                bones[THORAX].transform_point3(nape)
            }
            Grip::Belly | Grip::Ball | Grip::Shell | Grip::Wriggle => {
                let bulk = b.bulk.iter().find(|l| l.bone == LUMBAR);
                let top = bulk.map_or(b.centre, |l| l.centre + Vec3::Z * l.radius.z * 0.85);
                bones[LUMBAR].transform_point3(top)
            }
        };
        let middle = match self.grip {
            Grip::Ball => {
                let tail = bones[PELVIS].transform_point3(b.tail[0]);
                bones[HEAD].transform_point3(b.head_centre).lerp(tail, 0.5)
            }
            _ => bones[LUMBAR].transform_point3(b.mass.centre),
        };
        let weight = middle - pivot;
        let long = weight.length().max(0.12);
        let rest = weight.normalize_or(Vec3::NEG_Z);
        let hang = Quat::from_rotation_arc(rest, Vec3::NEG_Z);

        let moved = match (self.pointer_was, self.pointer) {
            (Some(a), Some(b)) => flattened(b - a) / TICK,
            _ => Vec2::ZERO,
        };
        let jerked = moved - self.swung;
        self.swung = moved;
        let ends = pose.hang(b);
        let tail: f32 = ends.windows(2).map(|w| w[0].distance(w[1])).sum();
        let body = ends[0].distance(pivot) * 1.28;
        let wide = ((ROOMY - tail) / body.max(0.1)).clamp(0.3, 0.73);
        let highest = -(1.0 - wide * wide).sqrt();
        self.bob.swing(long, highest, vec3(jerked.x * 0.7, jerked.y * 0.2, jerked.y * 0.5), TICK);
        self.taut = self.bob.taut(long);
        let dir = self.bob.at.normalize_or(Vec3::NEG_Z);
        for (s, to) in self.trail.iter_mut().zip(dir.to_array()) {
            s.pull(to, 13.0, 0.35, TICK);
        }

        let from = pose.position;
        let about = |turn: Quat| pivot + turn * (from - pivot) - from;
        let mut hung = pose;
        Loft { turn: hang, shift: about(hang), nod: 0.5 }.raise(&mut hung);
        self.dangle(&mut hung, Vec3::NEG_Z);
        let feet = hung.feet.iter().map(|f| f.z - 0.02).fold(f32::MAX, f32::min);
        let floats = if self.is_swimmer() { self.lowest(&Pose::rest(b)).max(0.0) } else { 0.0 };
        let high = pivot.z - self.lowest(&hung).min(feet) + CLEAR + floats;
        self.hover = if self.hover == 0.0 { high } else { self.hover + (high - self.hover) * TICK * 4.0 };

        let turn = Quat::from_rotation_arc(rest, dir);
        let grip = vec3(0.0, 0.0, self.hover) - pivot;
        let swung = Loft { turn, shift: about(turn) + grip, nod: 0.5 };
        let x = self.clock / LIFTING;
        self.loft = self.lifted_from.0.lerp(&swung, smooth(x));
        self.loft.shift.z += 0.12 * (x.clamp(0.0, 1.0) * PI).sin();
    }

    fn nap_delay(&self) -> f32 {
        self.temper.nap_after * (1.5 - self.model.blueprint.temperament.sleepy)
    }

    fn camera_side(&self) -> f32 {
        let toward = self.gap().map_or(0.0, |g| g.x.signum());
        -PI * 0.5 + FACING * toward
    }

    fn finish(&mut self, mood: Mood) {
        let act = perform(self.species, mood, self.cue());
        let turned = act.posture.yaw;
        let whole = (turned / TAU).round() * TAU;
        let extra = turned - whole;
        self.posture[YAW].at -= turned;
        if extra.abs() > 0.05 {
            let heading = self.sim.heading() + extra;
            self.sim = Sim::new(&self.body, self.sim.position, heading);
        }
    }

    fn cue(&self) -> Cue {
        let b = &self.model.blueprint;
        let aim =
            self.gap().map(|g| Quat::from_rotation_z(-self.sim.heading()) * g.extend(0.0)).unwrap_or(Vec3::X);
        let reach = vec3(aim.x.max(0.1), aim.y, 0.0).normalize_or(Vec3::X) * 0.24;
        Cue {
            t: self.clock,
            grip: self.grip,
            strike: self.swat.strike(),
            aim: reach + Vec3::Z * b.spine.atlas.z * 0.55,
            variant: self.variant,
            tall: b.head_centre.z,
            turn: self.turn,
            left: self.left,
        }
    }

    fn act(&self) -> Act {
        let mut act = match self.state {
            State::Act(mood) => perform(self.species, mood, self.cue()),
            State::Gone => perform(self.species, Mood::Hide, Cue { t: HIDING, ..self.cue() }),
            _ if self.airy > 0.0 => leap(self.species.is_bird(), self.bound, self.airy),
            _ => Act::STAND,
        };
        match self.mood() {
            Some(Mood::Hide | Mood::Emerge | Mood::Held | Mood::Fall | Mood::Tumble) => {}
            Some(Mood::Nap) => stir(&mut act, (self.slide.length() * 0.35).min(1.0), self.age),
            Some(mood) => {
                if mood == Mood::Tap {
                    let hop = self.swat.hop_height(self.clock);
                    act.posture.lift += hop;
                    act.posture.tuck = act.posture.tuck.max((hop * 14.0).min(1.0));
                }
                let much = smooth((self.slide.length() - 0.25) / 0.9);
                if much > 0.0 {
                    let back = Vec2::from_angle(-self.sim.heading() - act.posture.yaw);
                    let step = self.leash.velocity - Vec2::Y * self.floor;
                    scrabble(&mut act, much, back.rotate(self.slide), back.rotate(step), self.age);
                }
            }
            None => {}
        }
        if self.is_toying() && self.mood().is_none() {
            act.eyes = Eyes::Happy;
        }
        act
    }

    fn move_body(&mut self, act: &Act) {
        let posing = matches!(self.state, State::Act(_) | State::Gone);
        let rise = if self.leash.taut { RISE * 2.0 } else { RISE };
        self.posing = (self.posing + if posing { TICK * 7.0 } else { -TICK * rise }).clamp(0.0, 1.0);
        let from = self.sim.position.truncate();
        if let Some(swim) = self.model.blueprint.swim {
            self.swims(&swim, act);
            self.carry_along(from);
            return;
        }
        if self.glides() {
            self.carry_along(from);
            return;
        }
        if posing {
            let heading = self.sim.heading();
            if self.house.focus {
                let at = self.bed_spot().map_or(self.sim.position, |bed| bed.extend(self.sim.position.z));
                self.sim = Sim::new(&self.body, at, heading);
            } else {
                let step = Quat::from_rotation_z(heading) * Vec3::X * act.drift * TICK;
                if self.posing >= 1.0 || act.drift > 0.0 {
                    let at = self.sim.position + step;
                    self.sim = Sim::new(&self.body, at, heading);
                } else {
                    self.sim.steer(&self.body, Command::default());
                    self.sim.step(&self.body, &self.policy);
                }
            }
        } else {
            let g = self.body.gait;
            let goal = match self.state {
                State::Face(to) => Command {
                    forward: 0.0,
                    turn: (wrap(to - self.sim.heading()) * 4.0).clamp(-g.max_turn * 0.8, g.max_turn * 0.8),
                },
                _ => self.chase(),
            };
            let assist = 1.0 - 1.0 / self.zest();
            if assist > 0.0 {
                let off = self.course().map_or(0.0, |way| wrap(way - self.sim.heading()));
                let off =
                    if let State::Face(to) = self.state { wrap(to - self.sim.heading()) * 0.4 } else { off };
                let whip = (WHIPS * TICK) * smooth(self.clock / 0.10 + 0.25);
                self.swivel((off * assist * (1.0 - (-TICK * 17.0).exp())).clamp(-whip, whip));
            }
            self.sim.steer(&self.body, goal);
            self.sim.step(&self.body, &self.policy);
        }
        if self.sim.fallen(&self.body) {
            let heading = if self.sim.rotation.is_finite() { self.sim.heading() } else { 0.0 };
            let at =
                if self.sim.position.is_finite() { self.sim.position } else { self.anchor_after.extend(0.0) };
            if self.after.is_finite() {
                self.mend = Some((self.after, 0.0));
            }
            self.sim = Sim::new(&self.body, at, heading);
        }
        self.carry_along(from);
    }

    fn zest(&self) -> f32 {
        let speed = self.temper.speed.clamp(0.3, INSTANT);
        let own = if speed <= 1.0 { 1.0 } else { 1.0 / (INSTANT - speed).max(0.04) };
        if self.is_toying() { own * EAGER } else { own }
    }

    fn is_instant(&self) -> bool {
        if matches!(self.trip, Trip::Waking | Trip::Stretching | Trip::Walking { .. } | Trip::Circling { .. })
        {
            return false;
        }
        if self.trip == Trip::Settled && self.mood() == Some(Mood::Nap) {
            return false;
        }
        self.following() && self.temper.speed >= INSTANT - 0.01
    }

    fn is_toying(&self) -> bool {
        self.press.is_some_and(|p| !p.on && p.moved && p.age > TOYING)
    }

    fn course(&self) -> Option<f32> {
        if self.leash.taut {
            let v = self.leash.velocity;
            return (v.length() > 0.3).then(|| v.to_angle());
        }
        self.gap().map(|g| g.to_angle())
    }

    fn chase(&mut self) -> Command {
        let g = self.body.gait;
        let (Some(gap), Some(course)) = (self.gap(), self.course()) else {
            self.rush = 0.0;
            return Command::default();
        };
        let daze = self.daze.amount();
        let unsure = daze * (0.7 * wave(self.age, 0.45) + 0.4 * wave(self.age, 0.75));
        let falter = 1.0 - 0.45 * daze * (0.5 + 0.5 * wave(self.age, 0.6));
        let zest = self.zest();
        let off = wrap(course - self.sim.heading()) + if self.leash.taut { 0.0 } else { unsure };
        let hurry =
            if self.thrill > 0.0 || zest > 1.0 { 1.0 } else { 0.92 } * self.temper.speed.clamp(0.3, 1.0);
        let most = g.max_speed * hurry * falter;
        let ease = (self.clock * 3.0 * zest).min(1.0);
        let wanted = if self.leash.taut {
            self.leash.velocity.length()
        } else {
            ((gap.length() - ARRIVE * 0.75) * 2.4 * zest).clamp(0.35, most * zest)
        };
        let speed = wanted.min(most);
        let ahead = off.cos().max(0.0).powf(1.4);
        let turn = (off * 4.5).clamp(-g.max_turn, g.max_turn);
        let rush = (wanted - most).max(0.0) * ahead * ease;
        let rate = if rush > self.rush { 5.0 * zest } else { 40.0 };
        self.rush += (rush - self.rush) * (1.0 - (-TICK * rate).exp());
        Command { forward: speed * ahead * ease, turn: turn * (1.0 - 0.35 * speed / g.max_speed * ahead) }
    }

    fn settle_springs(&mut self, act: &Act) {
        let want = act.posture.channels();
        let begun = if self.mood().is_some() { smooth(self.clock / 0.12) } else { 1.0 };
        let eager = act.snap * (0.45 + 0.55 * begun);
        for (i, (s, to)) in self.posture.iter_mut().zip(want).enumerate() {
            if TURNS.contains(&i) {
                s.at -= ((s.at - to) / TAU).round() * TAU;
            }
            s.pull(to, (13.0 * eager).min(45.0), 0.85, TICK);
        }
        self.eyes = act.eyes;

        let heading = self.sim.heading();
        let (mut yaw, mut pitch) = (0.0, 0.0);
        let seen =
            if self.house.focus { self.pointer_gap().filter(|gap| gap.length() < 1.8) } else { self.gap() };
        if let Some(g) = seen {
            let off = wrap(g.y.atan2(g.x) - heading);
            yaw = off.clamp(-1.0, 1.0) * if off.abs() > 2.4 { 0.3 } else { 1.0 };
            let b = &self.model.blueprint;
            pitch = ((b.head_centre.z - 0.35) / g.length().max(0.4)).atan().clamp(-0.4, 0.38) * 0.45 - 0.20;
        }
        self.look[0].pull(yaw, 11.0, 1.0, TICK);
        self.look[1].pull(pitch, 11.0, 1.0, TICK);

        if let Some((_, age)) = &mut self.mend {
            *age += TICK * 4.0;
            if *age >= 1.0 {
                self.mend = None;
            }
        }
    }

    fn compose(&self) -> Pose {
        let mut pose = self.stance_pose();
        for ear in &mut pose.ears {
            ear.x += self.ears[0].at.clamp(-1.1, 0.6);
            ear.y += self.ears[1].at.clamp(-0.4, 0.4);
        }
        if !self.loft.is_grounded() {
            self.loft.raise(&mut pose);
            if self.mood() != Some(Mood::Held) {
                pose.position.z += (-self.lowest(&pose) - pose.sink).max(0.0);
                pose.feet = pose.feet.map(|f| f.with_z(f.z.max(-pose.sink)));
            }
        }
        self.dangle(&mut pose, Vec3::from(self.trail.map(|s| s.at)));
        let lunge = vec2(self.lunge[0].at, self.lunge[1].at).extend(0.0);
        pose.position += lunge;
        pose.feet = pose.feet.map(|f| f + lunge);
        self.swat.touch(&self.model.blueprint, &mut pose, self.sim.position.truncate(), self.clock);
        pose.eyes = self.eyes;
        pose.eye_open = if self.blink < 0.0 { 0.0 } else { 1.0 };
        if let Some((from, t)) = &self.mend {
            let eyes = pose.eyes;
            pose = from.lerp(&pose, t * t * (3.0 - 2.0 * t));
            pose.eyes = eyes;
        }
        pose.rope = pose.hang(&self.model.blueprint);
        pose.drape = pose.hang_drape(&self.model.blueprint);
        pose
    }

    fn stance_pose(&self) -> Pose {
        let w = smooth(self.posing).max(smooth(self.airy));
        let swim = self.model.blueprint.swim;
        let moving = || swim.map_or_else(|| self.running_pose(), |s| self.swimming_pose(&s));
        let mut pose = if w <= 0.0 {
            moving()
        } else if w >= 1.0 {
            self.resting_pose()
        } else {
            moving().lerp(&self.resting_pose(), w)
        };
        if let Some(s) = &swim {
            let p = Posture::from_channels(&self.posture.map(|s| s.at));
            self.tread_water(s, &mut pose, (p.settle * w).clamp(0.0, 1.0));
        }
        let along = matches!(self.grip, Grip::Scruff | Grip::Cling);
        if self.glider.aloft > 0.0
            && let Some(g) = self.species.glide()
        {
            pose = pose.lerp(&self.soaring_pose(&g), smooth(self.glider.aloft));
        }
        pose.smear = self.smear.at.clamp(-0.22, 0.45) + if along { self.taut } else { 0.0 };
        pose.stretch *= 1.0 + if along { 0.0 } else { self.taut };
        let lean = vec2(self.lean[0].at, self.lean[1].at).clamp_length_max(0.16);
        if lean.length() > 1e-4 {
            let tilt = Quat::from_scaled_axis(Vec3::Z.cross(lean.extend(0.0)) * 1.3);
            pose.position += lean.extend(0.0);
            pose.rotation = tilt * pose.rotation;
            pose.head = Quat::IDENTITY.slerp(tilt, 0.5) * pose.head;
        }
        let daze = self.daze.amount();
        if daze > 0.0 && self.mood() != Some(Mood::Nap) {
            let facing = Quat::from_rotation_z(self.sim.heading());
            let about = |axis: Vec3, much: f32| Quat::from_axis_angle(facing * axis, much * daze);
            pose.head = about(Vec3::X, 0.36 * wave(self.age, 1.1))
                * about(Vec3::Z, 0.24 * wave(self.age, 0.8))
                * pose.head;
            pose.rotation = about(Vec3::X, 0.13 * wave(self.age + 0.2, 1.1)) * pose.rotation;
        }
        pose
    }

    fn dangle(&self, pose: &mut Pose, trail: Vec3) {
        let limp = Posture::from_channels(&self.posture.map(|s| s.at)).limp;
        let w = smooth(self.posing);
        if self.is_swimmer() {
            return;
        }
        if limp[0].max(limp[1]) * w < 1e-3 {
            return;
        }
        let b = &self.model.blueprint;
        let p = Posture::from_channels(&self.posture.map(|s| s.at));
        let trunk = pose.trunk(b);
        for leg in 0..4 {
            let (hub, much) = if is_fore(leg) { (trunk.thorax, limp[0]) } else { (trunk.pelvis, limp[1]) };
            let hip = hub.transform_point3(b.root(leg));
            let foot = hip + trail * b.limb(leg).long() * 0.92 + pose.rotation * p.feet[leg].with_z(0.0);
            pose.feet[leg] = pose.feet[leg].lerp(foot, (much * w).clamp(0.0, 1.0));
        }
    }

    fn running_pose(&self) -> Pose {
        let b = &self.model.blueprint;
        let s = &self.sim;
        let at = s.position.truncate().extend(0.0);
        let heading = s.heading();
        let mut pose = Pose::rest(b);
        pose.position = s.position - at + s.rotation * (b.centre - self.body.centre);
        pose.rotation = s.rotation;
        let ahead = Quat::from_rotation_z(heading) * Vec3::X;
        pose.feet = std::array::from_fn(|leg| {
            let f = s.feet[leg] - at + ahead * b.limb(leg).heel();
            f.with_z(f.z.max(0.0))
        });
        pose.bend = s.spine + vec2(0.0, (s.spin.z * 0.07).clamp(-0.4, 0.4));
        let pace = s.velocity.truncate().length() / self.body.gait.max_speed;
        if b.biped() {
            let open = 0.10 + self.body.gait.flutter * pace;
            pose.wings = [vec2(open * 0.35 * (s.phase * TAU * 2.0).sin() * pace, open); 2];
        }
        let beat = (s.phase * TAU).sin();
        let wag = beat * (0.10 + 0.30 * b.temperament.wag) * self.sim.velocity.length().min(1.0);
        for (i, t) in pose.tail.iter_mut().enumerate() {
            t.x += if i == 0 { 0.22 * pace } else { 0.0 };
            t.y += wag * (0.35 + 0.2 * i as f32);
        }
        let nod = -s.velocity.z * 0.05;
        pose.head = Quat::from_rotation_z(heading + self.look[0].at * 0.7)
            * Quat::from_rotation_y((self.look[1].at * 0.6 + nod).clamp(-0.5, 0.5));
        pose
    }

    fn resting_pose(&self) -> Pose {
        let b = &self.model.blueprint;
        let p = Posture::from_channels(&self.posture.map(|s| s.at));
        let heading = Quat::from_rotation_z(self.sim.heading() + p.yaw);
        let rotation = heading * Quat::from_rotation_y(p.pitch) * Quat::from_rotation_x(p.roll);

        let under = b.mass.centre.with_z(0.0);
        let base = b.centre - under;
        let mut pose = Pose::rest(b);
        pose.rotation = rotation;
        pose.position = heading * base + Vec3::Z * p.lift;
        pose.bend = vec2(p.bend_pitch, p.bend_yaw);
        pose.twist = p.twist;
        pose.neck = p.neck;
        pose.reach = p.reach;
        pose.flat = p.flat.map(|f| f.clamp(0.0, 1.0));
        pose.stretch = p.stretch;
        pose.head = heading
            * Quat::from_rotation_z(p.head_yaw + p.bend_yaw * 0.5 + self.look[0].at * p.look)
            * Quat::from_rotation_x(p.roll)
            * Quat::from_rotation_y(p.head_pitch + self.look[1].at * p.look)
            * Quat::from_rotation_x(p.head_roll);
        pose.ears = [0, 1].map(|i| vec2(p.ear_pitch[i], p.ear_spread[i]));
        for (i, t) in pose.tail.iter_mut().enumerate() {
            let [pitch, yaw] = if i == 0 { [p.tail_pitch, p.tail_yaw] } else { [p.tail_curl, p.tail_sway] };
            *t = *t * (1.0 - p.tail_drop) + vec2(pitch, yaw);
        }
        let fins = b.swim.map_or(0.0, |s| s.fins);
        pose.wings = [0, 1].map(|i| vec2(p.wings[i], fins + (1.0 - fins) * p.spread[i].clamp(0.0, 1.0)));
        pose.tips = p.tips;
        for (i, arm) in pose.arms.iter_mut().enumerate() {
            *arm = vec2(p.open, p.coil);
            if let Some(side) = [1, 6].iter().position(|front| *front == i) {
                *arm += vec2(p.raise[side], p.raise[side] * 0.25);
            }
        }
        pose.mouth = p.mouth.max(0.0);
        pose.tongue = p.tongue.max(0.0);
        pose.throat = p.throat.max(0.0);
        pose.prop = p.prop.max(0.0);
        pose.den = p.den.max(0.0);
        pose.sink = p.sink.max(0.0);

        let drop = -self.lowest(&pose) + p.lift.max(0.0);
        pose.position.z += drop * p.settle.clamp(0.0, 1.0);
        pose.position.z -= self.lowest(&pose).min(0.0);
        pose.position.z -= pose.sink;

        for leg in 0..4 {
            let foot = b.foot(leg) + p.feet[leg];
            let planted = heading * (foot - under);
            let carried = pose.position + rotation * (foot - b.centre);
            pose.feet[leg] = planted.lerp(carried, p.tuck.clamp(0.0, 1.0));
            pose.feet[leg].z = pose.feet[leg].z.max(-pose.sink);
        }
        if self.is_swimmer() {
            pose.bend.y += self.look[0].at * p.look * 0.2;
            pose.feet = b.feet().map(|f| pose.position + rotation * (f - b.centre));
            pose.head = rotation
                * Quat::from_rotation_z(p.head_yaw + p.bend_yaw * 0.5 + self.look[0].at * p.look * 0.6)
                * Quat::from_rotation_y(p.head_pitch + self.look[1].at * p.look)
                * Quat::from_rotation_x(p.head_roll);
        }
        pose
    }

    fn lowest(&self, pose: &Pose) -> f32 {
        let b = &self.model.blueprint;
        let bones = pose.bones(b);
        b.bulk
            .iter()
            .map(|bulk| {
                let m = bones[bulk.bone];
                let (x, r) = (m.matrix3, bulk.radius);
                let reach = vec3(x.x_axis.z * r.x, x.y_axis.z * r.y, x.z_axis.z * r.z).length();
                m.transform_point3(bulk.centre).z - reach
            })
            .fold(f32::MAX, f32::min)
    }
}

fn flattened(ground: Vec2) -> Vec2 {
    vec2(ground.x, ground.y * PITCH.sin())
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn wrap(a: f32) -> f32 {
    a - (a / TAU).round() * TAU
}

#[cfg(test)]
mod reactions;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anatomy::{Blueprint, GIRDLE, limb};
    use crate::moves::{EMERGING, HIDING};

    fn chase_for(pet: &mut Pet, seconds: f32, fps: f32, target: Vec2) -> Vec2 {
        let mut at = Vec2::ZERO;
        for _ in 0..(seconds * fps) as usize {
            at += pet
                .update(1.0 / fps, Input { pointer: Some(target - at), clicked: false, ..Input::default() });
        }
        at
    }

    fn knees_and_ankles(pose: &Pose, b: &Blueprint) -> [[Vec3; 2]; 4] {
        let bones = pose.bones(b);
        let level = pose.rotation.inverse();
        std::array::from_fn(|leg| {
            let rest = b.standing(leg);
            [2, 3]
                .map(|i| level * (bones[limb(leg, GIRDLE + i)].transform_point3(rest.at[i]) - pose.position))
        })
    }

    #[test]
    fn knees_and_ankles_never_jump_between_frames() {
        for s in Species::walkers() {
            let b = s.blueprint();
            for pace in [0.3, 0.5, 0.75, 1.0] {
                let mut pet = Pet::new(s, 0, Accessory::None, 5);
                pet.race_with(trained(s));
                pet.temper.speed = pace;
                pet.set_off();
                let far = Input { pointer: Some(vec2(40.0, 0.0)), ..Input::default() };
                for _ in 0..150 {
                    pet.update(TICK, far);
                }
                let mut last = knees_and_ankles(&pet.after, &b);
                for _ in 0..120 {
                    pet.update(TICK, far);
                    let now = knees_and_ankles(&pet.after, &b);
                    for leg in 0..4 {
                        let [knee, ankle] = [0, 1].map(|i| now[leg][i].distance(last[leg][i]));
                        let who = s.id();
                        assert!(knee < 0.195, "{who} leg {leg} knee jumped {knee} at pace {pace}");
                        assert!(ankle < 0.215, "{who} leg {leg} ankle jumped {ankle} at pace {pace}");
                    }
                    last = now;
                }
            }
        }
    }

    #[test]
    fn every_animal_reaches_the_pointer() {
        for s in Species::ALL {
            let mut pet = Pet::new(s, 0, Accessory::None, 7);
            let target = vec2(6.0, 3.0);
            let at = chase_for(&mut pet, 11.0, 60.0, target);
            assert!(at.distance(target) < 1.6, "{} stopped at {at}", s.id());
        }
    }

    #[test]
    fn frame_rate_does_not_change_where_the_pet_goes() {
        let run = |fps: f32| {
            let mut pet = Pet::new(Species::Cat, 0, Accessory::None, 7);
            chase_for(&mut pet, 4.5, fps, vec2(30.0, 0.0))
        };
        let reference = run(60.0);
        for fps in [10.0, 24.0, 144.0, 240.0] {
            assert!(run(fps).distance(reference) < 0.5, "{fps} fps drifted to {}", run(fps));
        }
    }

    #[test]
    fn a_long_stall_does_not_teleport_the_pet() {
        let mut pet = Pet::new(Species::Fox, 0, Accessory::None, 7);
        chase_for(&mut pet, 4.0, 60.0, vec2(50.0, 0.0));
        let jump =
            pet.update(30.0, Input { pointer: Some(vec2(50.0, 0.0)), clicked: false, ..Input::default() });
        assert!(jump.length() < 2.0);
    }

    #[test]
    fn a_still_pointer_leads_to_a_nap_and_a_moving_one_ends_it() {
        let mut pet = Pet::new(Species::Capybara, 0, Accessory::None, 7);
        chase_for(&mut pet, 40.0, 60.0, vec2(0.3, 0.0));
        assert_eq!(pet.mood(), Some(Mood::Nap));
        chase_for(&mut pet, 3.0, 60.0, vec2(9.0, 0.0));
        assert_ne!(pet.mood(), Some(Mood::Nap));
    }

    #[test]
    fn idle_and_nap_keep_their_shipped_frame_rates() {
        let mut pet = Pet::new(Species::Cat, 0, Accessory::None, 7);
        chase_for(&mut pet, 8.0, 60.0, vec2(0.3, 0.0));
        let mut idle = None;
        let mut nap = None;
        for _ in 0..240 {
            pet.update(1.0 / 60.0, Input { pointer: Some(vec2(0.3, 0.0)), ..Input::default() });
            if pet.mood() == Some(Mood::Idle) && pet.wanted_fps() < 60.0 {
                idle = Some(pet.wanted_fps());
            }
            if pet.mood() == Some(Mood::Nap) && pet.wanted_fps() < 60.0 {
                nap = Some(pet.wanted_fps());
            }
        }
        assert_eq!(idle, Some(24.0));
        if let Some(rate) = nap {
            assert_eq!(rate, 12.0);
        }
        chase_for(&mut pet, 1.0, 60.0, vec2(8.0, 0.0));
        assert!(pet.wanted_fps() >= 60.0, "walking stayed at {}", pet.wanted_fps());
    }

    #[test]
    fn a_new_target_is_followed_at_once_and_without_a_jolt() {
        for s in Species::ALL {
            let tricks = s.habits().tricks().map(|m| m.mood);
            for mood in tricks.chain([Mood::Idle, Mood::Happy]) {
                for wait in [12, 40, 75, 110, 150] {
                    let mut pet = Pet::new(s, 0, Accessory::None, 7);
                    let jolt = |p: &Pet| {
                        let eyes = (p.before.eyes, p.before.eye_open);
                        Pose { eyes: eyes.0, eye_open: eyes.1, ..p.after }.apart(&p.before)
                    };
                    let mut worst = 0.0f32;
                    pet.begin(mood);
                    for _ in 0..wait {
                        pet.update(
                            TICK,
                            Input { pointer: Some(vec2(0.3, -0.3)), clicked: false, ..Input::default() },
                        );
                    }
                    let mut left = vec2(2.5, 1.5);
                    for i in 0..54 {
                        left -= pet
                            .update(TICK, Input { pointer: Some(left), clicked: i == 0, ..Input::default() });
                        worst = worst.max(jolt(&pet));
                    }
                    let name = format!("{} {mood:?} {wait}", s.id());
                    let begun = (s.blueprint().gait.max_speed * 0.12).min(0.265);
                    let far = if matches!(mood, Mood::Trick(_)) { 3.2 } else { 2.915 - begun };
                    assert!(left.length() < far, "{name} is still {} away", left.length());
                    let most = if matches!(mood, Mood::Trick(_)) { 0.26 } else { 0.2 };
                    assert!(worst < most, "{name} jumps by {worst}");
                }
            }
        }
    }

    #[test]
    fn no_mood_pushes_a_body_through_the_floor() {
        for s in Species::ALL {
            for m in s.habits().moves.iter().map(|m| m.mood).chain([Mood::Idle, Mood::Wake, Mood::Emerge]) {
                let mut pet = Pet::new(s, 0, Accessory::None, 7);
                pet.begin(m);
                for _ in 0..240 {
                    pet.update(
                        TICK,
                        Input { pointer: Some(vec2(0.6, 0.1)), clicked: false, ..Input::default() },
                    );
                    assert!(pet.after.is_finite());
                    let low = pet.lowest(&pet.after) + pet.after.sink;
                    assert!(low > -0.12, "{} {m:?} {low}", s.id());
                }
            }
        }
    }

    #[test]
    fn every_animal_can_vanish_from_anything_it_is_doing_and_come_back() {
        for s in Species::ALL {
            for mood in s.habits().moves.iter().map(|m| m.mood).chain([Mood::Idle, Mood::Wake]) {
                let mut pet = Pet::new(s, 0, Accessory::None, 7);
                pet.begin(mood);
                chase_for(&mut pet, 0.8, 60.0, vec2(0.3, -0.2));
                pet.hide();
                chase_for(&mut pet, HIDING + 0.2, 60.0, vec2(5.0, 0.0));
                assert!(pet.hidden() && !pet.has_puffs() && pet.wanted_fps() < 5.0, "{} {mood:?}", s.id());
                let mut canvas = Canvas::default();
                pet.draw(&mut canvas, 60.0, Outline::Sticker, true);
                assert!(canvas.pixels.iter().all(|p| p >> 24 == 0), "{} can still be seen", s.id());
                pet.emerge();
                chase_for(&mut pet, 2.6, 60.0, vec2(0.3, 0.0));
                assert!(!pet.hidden() && pet.after.sink < 0.02, "{} is stuck", s.id());
            }
        }
    }

    #[test]
    fn hide_me_plays_once_and_comes_back_after_rapid_toggles() {
        for s in Species::ALL {
            let mut pet = Pet::new(s, 0, Accessory::None, 11);
            pet.hide();
            chase_for(&mut pet, HIDING + 0.3, 60.0, vec2(4.0, 0.0));
            assert!(pet.hidden(), "{} did not stay hidden", s.id());
            let sunk = pet.after.sink;
            chase_for(&mut pet, 1.5, 60.0, vec2(4.0, 0.0));
            assert!(pet.hidden() && (pet.after.sink - sunk).abs() < 0.05, "{} hid again", s.id());
            pet.emerge();
            chase_for(&mut pet, 0.4, 60.0, vec2(0.3, 0.0));
            pet.hide();
            chase_for(&mut pet, 0.3, 60.0, vec2(0.3, 0.0));
            pet.emerge();
            chase_for(&mut pet, EMERGING + HIDING + 0.6, 60.0, vec2(0.3, 0.0));
            assert!(!pet.hidden() && pet.after.sink < 0.02, "{} is stuck after rapid toggles", s.id());
            pet.hide();
            chase_for(&mut pet, HIDING + 0.3, 60.0, vec2(4.0, 0.0));
            pet.emerge();
            chase_for(&mut pet, EMERGING + 0.4, 60.0, vec2(0.3, 0.0));
            assert!(!pet.hidden() && pet.after.sink < 0.02, "{} did not come back out", s.id());
            pet.hide();
            chase_for(&mut pet, HIDING + 0.3, 60.0, vec2(4.0, 0.0));
            pet.tuck_away();
            chase_for(&mut pet, 1.0, 60.0, vec2(4.0, 0.0));
            assert!(pet.hidden(), "{} came back after a restart while hidden", s.id());
            pet.emerge();
            chase_for(&mut pet, EMERGING + 0.4, 60.0, vec2(0.3, 0.0));
            assert!(!pet.hidden() && pet.after.sink < 0.02, "{} stayed hidden after a restart", s.id());
        }
    }

    #[test]
    fn a_pet_at_home_stays_near_its_bed_until_it_is_clicked() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 4);
        pet.host(House { live: true, home: Some(vec2(0.0, 0.0)), ..House::default() });
        let away = Input { pointer: Some(vec2(8.0, 0.0)), ..Input::default() };
        for _ in 0..240 {
            pet.update(1.0 / 60.0, away);
        }
        assert!(pet.sim.position.truncate().length() < 3.2, "left home to chase");
        let far = Input { pointer: Some(vec2(8.0, 0.0)), clicked: true, ..Input::default() };
        pet.update(1.0 / 60.0, far);
        assert!(pet.following());
        chase_for(&mut pet, 20.0, 60.0, vec2(8.0, 0.0));
        assert!(pet.following());
        let again = Input { pointer: Some(vec2(8.0, 0.0)), clicked: true, ..Input::default() };
        pet.update(1.0 / 60.0, again);
        chase_for(&mut pet, 20.0, 60.0, vec2(8.0, 0.0));
        assert!(pet.following());
        chase_for(&mut pet, 12.0, 60.0, vec2(8.0, 0.0));
        assert!(!pet.following());
        chase_for(&mut pet, 8.0, 60.0, vec2(8.0, 0.0));
        assert!(pet.sim.position.truncate().length() < 3.4, "did not go back home");
    }

    #[test]
    fn stay_home_ignores_mouse_movement_until_a_click() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 4);
        pet.host(House { live: true, home: Some(vec2(0.0, 0.0)), ..House::default() });
        for _ in 0..150 {
            pet.update(1.0 / 60.0, Input { pointer: Some(vec2(0.2, 0.05)), ..Input::default() });
        }
        assert!(!pet.following(), "mouse over the pet started a watch without a click");
        let mut at = pet.here();
        for _ in 0..180 {
            let away = vec2(7.5, 0.4);
            at += pet.update(1.0 / 60.0, Input { pointer: Some(away - at), ..Input::default() });
        }
        assert!(!pet.following(), "mouse movement started a watch without a click");
        assert!(pet.here().distance(Vec2::ZERO) < 3.2, "left home without a click at {}", pet.here());
        pet.update(
            1.0 / 60.0,
            Input { pointer: Some(vec2(7.5, 0.4) - pet.here()), clicked: true, ..Input::default() },
        );
        assert!(pet.following());
    }

    #[test]
    fn stay_home_nap_does_not_wake_for_mouse_movement() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 6);
        let bed = vec2(0.0, 0.0);
        pet.host(House { live: true, home: Some(bed), home_style: 1, bowls: false, ..House::default() });
        pet.temper.nap_after = 2.0;
        for _ in 0..2400 {
            chase_for(&mut pet, 0.25, 60.0, vec2(4.0, 0.0));
            if pet.settled_on_bed() {
                break;
            }
        }
        assert!(pet.settled_on_bed(), "mood {:?} at {}", pet.mood(), pet.here());
        let mut at = pet.here();
        for _ in 0..90 {
            at += pet.update(1.0 / 60.0, Input { pointer: Some(vec2(5.0, 0.2) - at), ..Input::default() });
        }
        assert_eq!(pet.mood(), Some(Mood::Nap), "mouse movement woke the nap");
        assert!(pet.here().distance(bed) < 0.7, "left the bed without a click");
        assert!(!pet.following());
    }

    #[test]
    fn a_treat_click_still_feeds_a_pet_at_home() {
        let mut pet = Pet::new(Species::Cat, 0, Accessory::None, 2);
        pet.host(House { live: true, home: Some(vec2(0.0, 0.0)), tool: Tool::Treat, ..House::default() });
        pet.needs.hunger = 0.3;
        let before = pet.needs.hunger;
        let close = Input { pointer: Some(vec2(0.15, 0.0)), clicked: true, ..Input::default() };
        pet.update(1.0 / 60.0, close);
        assert!(pet.needs.hunger > before);
        assert_eq!(pet.mood(), Some(Mood::Happy));
        assert!(pet.following());
    }

    #[test]
    fn petting_keeps_a_home_pet_watching_the_cursor() {
        let mut pet = Pet::new(Species::Cat, 0, Accessory::None, 5);
        pet.host(House { live: true, home: Some(vec2(0.0, 0.0)), ..House::default() });
        pet.update(1.0 / 60.0, Input { pointer: Some(vec2(6.0, 0.0)), clicked: true, ..Input::default() });
        chase_for(&mut pet, 20.0, 60.0, vec2(6.0, 0.0));
        assert!(pet.following());
        for i in 0..40 {
            let wobble = vec2(0.18 * ((i as f32) * 0.4).sin(), 0.05);
            pet.update(1.0 / 60.0, Input { pointer: Some(wobble), ..Input::default() });
        }
        let away = pet.here() + vec2(6.0, 0.0);
        chase_for(&mut pet, 20.0, 60.0, away);
        assert!(pet.following());
        chase_for(&mut pet, 12.0, 60.0, away);
        assert!(!pet.following());
    }

    #[test]
    fn a_home_nap_settles_on_the_bed_and_a_click_steps_off() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 6);
        let bed = vec2(0.0, 0.0);
        pet.host(House { live: true, home: Some(bed), home_style: 1, bowls: false, ..House::default() });
        pet.temper.nap_after = 2.0;
        for _ in 0..2400 {
            chase_for(&mut pet, 0.25, 60.0, vec2(4.0, 0.0));
            if pet.settled_on_bed() {
                break;
            }
        }
        assert!(pet.settled_on_bed(), "mood {:?} at {}", pet.mood(), pet.here());
        assert!(pet.here().distance(bed) < 0.7, "napped off centre at {}", pet.here());
        pet.update(1.0 / 20.0, Input { pointer: Some(vec2(0.2, 0.0)), clicked: true, ..Input::default() });
        assert_ne!(pet.mood(), Some(Mood::Nap));
        wait_with(&mut pet, 2.0, vec2(3.0, 0.0));
        assert!(pet.here().distance(bed) > 0.4, "stayed on the bed after the click");
    }

    #[test]
    fn a_home_nap_curls_asleep_on_every_bed() {
        for style in 0..crate::wardrobe::HOME_STYLES as u8 {
            let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 6);
            let bed = vec2(0.0, 0.0);
            pet.host(House {
                live: true,
                home: Some(bed),
                home_style: style,
                bowls: false,
                ..House::default()
            });
            pet.temper.nap_after = 1.5;
            let mut settled = false;
            for _ in 0..900 {
                pet.update(1.0 / 20.0, Input { pointer: Some(vec2(3.2, 0.0)), ..Input::default() });
                if pet.settled_on_bed() {
                    settled = true;
                    break;
                }
            }
            assert!(settled, "style {style} mood {:?} at {}", pet.mood(), pet.here());
            let mut shown = false;
            for held in 0..90 {
                pet.update(1.0 / 20.0, Input { pointer: Some(vec2(3.2, 0.0)), ..Input::default() });
                if held >= 40 && pet.settled_on_bed() && pet.has_puffs() {
                    shown = true;
                    break;
                }
            }
            assert!(shown, "style {style} never showed sleep puffs");
            assert_eq!(pet.mood(), Some(Mood::Nap), "style {style}");
            assert_eq!(pet.pose().eyes, Eyes::Asleep, "style {style}");
            assert!(pet.pose().bend.y.abs() > 0.9, "style {style} bend {}", pet.pose().bend);
            let spot = crate::bed::bed_spot(Some(bed), style).unwrap();
            assert!(pet.here().distance(spot) < 0.7, "style {style} napped off cushion at {}", pet.here());
        }
    }

    fn host_window(pet: &mut Pet, at: Vec2, bed: Vec2, focus: bool) {
        pet.host(House {
            live: true,
            focus,
            home: Some(bed - at),
            home_style: 1,
            food: Some(bed + vec2(-1.6, 0.7) - at),
            water: Some(bed + vec2(1.6, 0.7) - at),
            bowls: true,
            hour: 2.0,
            ..House::default()
        });
    }

    #[test]
    fn a_night_nap_at_home_walks_onto_the_bed() {
        let bed = vec2(4.2, 0.6);
        for (focus, seed) in [(false, 11u32), (true, 12)] {
            let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, seed);
            pet.temper.nap_after = 25.0;
            let mut at = Vec2::ZERO;
            host_window(&mut pet, at, bed, focus);
            let mut settled = false;
            for _ in 0..2400 {
                at += pet.update(
                    1.0 / 60.0,
                    Input { pointer: Some(vec2(3.2, 0.8) - at), clicked: false, ..Input::default() },
                );
                host_window(&mut pet, at, bed, focus);
                if pet.mood() == Some(Mood::Nap) {
                    assert!(pet.settled_on_bed(), "napped off the bed at window {at}");
                    assert!(at.distance(bed) < 0.8, "window napped at {at}, bed {bed}");
                    settled = true;
                    break;
                }
            }
            assert!(settled, "focus {focus} never settled, mood {:?} window {at}", pet.mood());
            if focus {
                let held = at;
                let heading = pet.heading();
                let mut woke = false;
                let mut acted = false;
                let mut napped_again = false;
                let mut clock = 0.0;
                for _ in 0..4800 {
                    at += pet.update(
                        1.0 / 60.0,
                        Input { pointer: Some(vec2(3.2, 0.8) - at), clicked: true, ..Input::default() },
                    );
                    host_window(&mut pet, at, bed, true);
                    clock += 1.0 / 60.0;
                    assert!(at.distance(held) < 0.05, "Focus left the bed at {at}");
                    assert!(pet.mood().is_some(), "Focus walked or turned");
                    let delta = (pet.heading() - heading).abs();
                    let spun = delta.min((delta - std::f32::consts::TAU).abs());
                    assert!(spun < 0.35, "Focus spun by {spun}");
                    match pet.mood() {
                        Some(Mood::Wake) => woke = true,
                        Some(Mood::Yawn | Mood::Scratch | Mood::Idle | Mood::Trick(_)) if woke => {
                            acted = true
                        }
                        Some(Mood::Nap) if acted => napped_again = true,
                        _ => {}
                    }
                    if napped_again && clock > 70.0 {
                        break;
                    }
                }
                assert!(
                    woke && acted && napped_again,
                    "Focus sequence woke {woke} acted {acted} napped {napped_again}"
                );
                let mut zzz = false;
                for _ in 0..180 {
                    at += pet.update(
                        1.0 / 60.0,
                        Input { pointer: Some(vec2(3.2, 0.8) - at), clicked: false, ..Input::default() },
                    );
                    host_window(&mut pet, at, bed, true);
                    zzz |= pet.mood() == Some(Mood::Nap) && pet.has_puffs();
                }
                assert!(zzz, "Focus nap never showed zzz");
                let mut hearts = false;
                for step in 0..90 {
                    let wobble = vec2(0.18 * ((step as f32) * 0.4).sin(), 0.05);
                    at += pet.update(1.0 / 60.0, Input { pointer: Some(wobble), ..Input::default() });
                    host_window(&mut pet, at, bed, true);
                    hearts |= pet.mood() == Some(Mood::Happy);
                    assert!(at.distance(held) < 0.05, "Focus left the bed while petting at {at}");
                }
                assert!(hearts, "Focus petting never showed hearts");
            }
        }
    }

    #[test]
    fn hunger_wakes_a_pet_napping_on_the_bed() {
        let mut pet = Pet::new(Species::Cat, 0, Accessory::None, 8);
        pet.host(House {
            live: true,
            home: Some(vec2(0.0, 0.0)),
            food: Some(vec2(2.2, 0.0)),
            food_fill: 1.0,
            bowls: true,
            ..House::default()
        });
        pet.temper.nap_after = 2.0;
        for _ in 0..2400 {
            chase_for(&mut pet, 0.25, 60.0, vec2(4.0, 0.0));
            if pet.settled_on_bed() {
                break;
            }
        }
        assert!(pet.settled_on_bed());
        pet.needs.hunger = 0.2;
        chase_for(&mut pet, 1.0, 60.0, vec2(4.0, 0.0));
        assert_ne!(pet.mood(), Some(Mood::Nap));
    }

    fn wait_with(pet: &mut Pet, seconds: f32, pointer: Vec2) -> Vec2 {
        chase_for(pet, seconds, 20.0, pointer)
    }

    fn nap_in_place(pet: &mut Pet, pointer: Vec2) {
        pet.temper.nap_after = 3.0;
        for _ in 0..400 {
            wait_with(pet, 0.25, pointer);
            if pet.mood() == Some(Mood::Nap) {
                return;
            }
        }
        panic!("did not nap");
    }

    #[test]
    fn a_nap_starts_wherever_the_pet_is() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 7);
        pet.host(House { live: false, home: Some(vec2(6.0, 0.0)), home_style: 7, ..House::default() });
        nap_in_place(&mut pet, vec2(0.3, 0.0));
        assert_eq!(pet.mood(), Some(Mood::Nap));
        assert!(pet.sim.position.truncate().distance(vec2(6.0, 0.0)) > 2.0);
        assert!(!pet.walking_to_bed());
    }

    #[test]
    fn after_five_minutes_away_the_pet_goes_to_bed() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 7);
        let bed = vec2(5.0, 0.0);
        pet.host(House { live: false, home: Some(bed), home_style: 0, ..House::default() });
        nap_in_place(&mut pet, vec2(0.3, 0.0));
        wait_with(&mut pet, crate::bed::AWAY_NAP + 1.0, vec2(0.3, 0.0));
        let mut arrived = false;
        for _ in 0..400 {
            wait_with(&mut pet, 0.25, vec2(0.3, 0.0));
            if pet.mood() == Some(Mood::Nap) && pet.sim.position.truncate().distance(bed) < 1.4 {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "still at {}", pet.sim.position.truncate());
        wait_with(&mut pet, 8.0, vec2(0.3, 0.0));
        assert_eq!(pet.mood(), Some(Mood::Nap));
        assert!(pet.sim.position.truncate().distance(bed) < 1.4);
        assert!(!pet.walking_to_bed());
    }

    #[test]
    fn waking_before_five_minutes_resets_the_bed_trip() {
        let mut pet = Pet::new(Species::Cat, 0, Accessory::None, 3);
        let bed = vec2(5.5, 0.0);
        pet.host(House { live: false, home: Some(bed), ..House::default() });
        nap_in_place(&mut pet, vec2(0.3, 0.0));
        wait_with(&mut pet, 120.0, vec2(0.3, 0.0));
        assert_eq!(pet.mood(), Some(Mood::Nap));
        pet.update(1.0 / 20.0, Input { pointer: Some(vec2(0.2, 0.0)), clicked: true, ..Input::default() });
        nap_in_place(&mut pet, vec2(0.3, 0.0));
        wait_with(&mut pet, 180.0, vec2(0.3, 0.0));
        assert_eq!(pet.mood(), Some(Mood::Nap));
        assert!(pet.sim.position.truncate().distance(bed) > 2.0);
        assert!(!pet.walking_to_bed());
    }

    #[test]
    fn no_home_keeps_the_pet_napping_where_it_is() {
        let mut pet = Pet::new(Species::Wolf, 0, Accessory::None, 5);
        pet.host(House { live: false, home: None, ..House::default() });
        nap_in_place(&mut pet, vec2(0.3, 0.0));
        let at = pet.sim.position.truncate();
        wait_with(&mut pet, crate::bed::AWAY_NAP + 2.0, vec2(0.3, 0.0));
        assert_eq!(pet.mood(), Some(Mood::Nap));
        assert!(pet.sim.position.truncate().distance(at) < 0.8);
    }

    #[test]
    fn stay_home_also_returns_to_bed_after_a_long_nap_away() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 9);
        let bed = vec2(0.0, 0.0);
        pet.host(House { live: true, home: Some(bed), home_style: 3, ..House::default() });
        pet.temper.nap_after = 3.0;
        let close = Input { pointer: Some(vec2(0.15, 0.0)), clicked: true, ..Input::default() };
        pet.update(1.0 / 20.0, close);
        wait_with(&mut pet, 6.0, vec2(5.5, 0.0));
        nap_in_place(&mut pet, vec2(5.5, 0.0));
        wait_with(&mut pet, crate::bed::AWAY_NAP + 1.0, vec2(5.5, 0.0));
        let mut arrived = false;
        for _ in 0..400 {
            wait_with(&mut pet, 0.25, vec2(5.5, 0.0));
            if pet.mood() == Some(Mood::Nap) && pet.sim.position.truncate().distance(bed) < 1.6 {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "stay-home still at {}", pet.sim.position.truncate());
    }

    #[test]
    fn hide_me_cancels_the_walk_to_bed() {
        let mut pet = Pet::new(Species::Fox, 0, Accessory::None, 2);
        pet.host(House { live: false, home: Some(vec2(5.0, 0.0)), ..House::default() });
        nap_in_place(&mut pet, vec2(0.3, 0.0));
        wait_with(&mut pet, crate::bed::AWAY_NAP + 1.0, vec2(0.3, 0.0));
        for _ in 0..80 {
            wait_with(&mut pet, 0.25, vec2(0.3, 0.0));
            if pet.walking_to_bed() {
                break;
            }
        }
        pet.hide();
        wait_with(&mut pet, HIDING + 0.4, vec2(0.3, 0.0));
        assert!(pet.hidden());
        assert!(!pet.walking_to_bed());
    }

    #[test]
    fn an_instant_pet_walks_to_bed_after_a_long_nap() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 8);
        let bed = vec2(6.0, 0.0);
        pet.host(House { live: false, home: Some(bed), ..House::default() });
        nap_in_place(&mut pet, vec2(0.3, 0.0));
        pet.temper.speed = INSTANT;
        let mut at = Vec2::ZERO;
        let mut arrived = false;
        for _ in 0..((crate::bed::AWAY_NAP + 40.0) * 60.0) as usize {
            at += pet.update(
                1.0 / 60.0,
                Input { pointer: Some(vec2(0.3, 0.0) - at), clicked: false, ..Input::default() },
            );
            pet.host(House { live: false, home: Some(bed - at), ..House::default() });
            if pet.settled_on_bed() {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "instant pet still at {at}");
        assert!(at.distance(bed) < 1.2, "window stopped at {at}, bed {bed}");
        assert!(!pet.walking_to_bed());
    }

    #[test]
    fn a_moved_bed_is_followed_during_the_walk() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 6);
        pet.host(House { live: false, home: Some(vec2(5.0, 0.0)), home_style: 1, ..House::default() });
        nap_in_place(&mut pet, vec2(0.3, 0.0));
        wait_with(&mut pet, crate::bed::AWAY_NAP + 1.0, vec2(0.3, 0.0));
        for _ in 0..80 {
            wait_with(&mut pet, 0.25, vec2(0.3, 0.0));
            if pet.walking_to_bed() {
                break;
            }
        }
        let moved = vec2(4.2, 1.4);
        pet.host(House { live: false, home: Some(moved - pet.seen()), home_style: 1, ..House::default() });
        let mut arrived = false;
        for _ in 0..240 {
            wait_with(&mut pet, 0.25, vec2(0.3, 0.0));
            if pet.mood() == Some(Mood::Nap) && pet.sim.position.truncate().distance(moved) < 1.5 {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "missed moved bed at {}", pet.sim.position.truncate());
    }

    #[test]
    fn bowls_stay_usable_and_hidden_bowls_keep_the_pet_calm() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 4);
        pet.host(House {
            live: true,
            home: Some(vec2(0.0, 0.0)),
            food: Some(vec2(0.8, 0.0)),
            water: Some(vec2(-0.8, 0.0)),
            food_fill: 0.2,
            water_fill: 0.1,
            bowls: true,
            ..House::default()
        });
        pet.needs.hunger = 0.3;
        pet.needs.thirst = 0.3;
        for _ in 0..80 {
            pet.update(1.0 / 20.0, Input { pointer: Some(vec2(0.2, 0.0)), ..Input::default() });
        }
        assert!(pet.house.food_fill > 0.05);
        assert!(pet.house.water_fill > 0.05);
        let mut bare = Pet::new(Species::Fox, 0, Accessory::None, 5);
        bare.host(House { live: false, bowls: false, food: None, water: None, ..House::default() });
        bare.needs.hunger = 0.2;
        bare.needs.thirst = 0.2;
        for _ in 0..40 {
            bare.update(1.0 / 20.0, Input { pointer: Some(vec2(0.3, 0.0)), ..Input::default() });
        }
        assert!(bare.needs.hunger >= 0.8);
        assert!(bare.needs.thirst >= 0.8);
        assert_ne!(bare.emote(), Some('!'));
    }

    #[test]
    fn a_seek_does_not_steal_the_walk_to_bed_or_stick_after_fetch() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 7);
        let bed = vec2(0.0, 0.0);
        pet.host(House { live: true, home: Some(bed), ..House::default() });
        pet.temper.nap_after = 3.0;
        let close = Input { pointer: Some(vec2(0.15, 0.0)), clicked: true, ..Input::default() };
        pet.update(1.0 / 20.0, close);
        wait_with(&mut pet, 6.0, vec2(5.5, 0.0));
        nap_in_place(&mut pet, vec2(5.5, 0.0));
        wait_with(&mut pet, crate::bed::AWAY_NAP + 1.0, vec2(5.5, 0.0));
        pet.go_for(Some(vec2(8.0, 0.0) - pet.seen()));
        let mut arrived = false;
        for _ in 0..400 {
            wait_with(&mut pet, 0.25, vec2(5.5, 0.0));
            pet.go_for(Some(vec2(8.0, 0.0) - pet.seen()));
            if pet.mood() == Some(Mood::Nap) && pet.sim.position.truncate().distance(bed) < 1.6 {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "seek pulled the pet off the bed walk to {}", pet.sim.position.truncate());
        pet.go_for(None);
        let mut home = Pet::new(Species::Cat, 0, Accessory::None, 3);
        home.host(House { live: true, home: Some(vec2(0.0, 0.0)), ..House::default() });
        home.go_for(Some(vec2(3.5, 0.0)));
        wait_with(&mut home, 4.0, vec2(8.0, 0.0));
        home.go_for(None);
        wait_with(&mut home, 3.0, vec2(8.0, 0.0));
        assert!(home.sim.position.truncate().length() < 3.4, "left the old seek mark");
    }

    #[test]
    fn grabbing_during_the_bed_trip_does_not_nap_or_stick() {
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 8);
        let bed = vec2(5.0, 0.0);
        pet.host(House { live: false, home: Some(bed), ..House::default() });
        nap_in_place(&mut pet, vec2(0.3, 0.0));
        wait_with(&mut pet, crate::bed::AWAY_NAP + 1.0, vec2(0.3, 0.0));
        for _ in 0..80 {
            wait_with(&mut pet, 0.25, vec2(0.3, 0.0));
            if pet.walking_to_bed() || pet.mood() == Some(Mood::Wake) {
                break;
            }
        }
        let hold = Input { pointer: Some(pet.here()), clicked: false, held: true, ..Input::default() };
        pet.update(1.0 / 20.0, hold);
        for i in 0..12 {
            let lift = pet.here() + vec2(0.15 * i as f32, 0.35 + 0.08 * i as f32);
            pet.update(1.0 / 20.0, Input { pointer: Some(lift), held: true, ..Input::default() });
        }
        pet.update(1.0 / 20.0, Input { pointer: Some(pet.here()), held: false, ..Input::default() });
        wait_with(&mut pet, 2.0, vec2(0.3, 0.0));
        assert_ne!(pet.mood(), Some(Mood::Nap));
        assert!(!pet.walking_to_bed());
        pet.temper.speed = INSTANT;
        wait_with(&mut pet, 1.0, vec2(0.3, 0.0));
        assert!(pet.following() || pet.house.home.is_some());
    }

    #[test]
    fn every_species_stays_finite_through_a_long_mixed_session() {
        for (i, species) in Species::ALL.into_iter().enumerate() {
            let mut pet = Pet::new(species, 0, Accessory::None, 11 + i as u32);
            pet.host(House {
                live: i % 2 == 0,
                home: Some(vec2(1.5, 0.0)),
                food: Some(vec2(0.6, 0.2)),
                water: Some(vec2(-0.6, 0.2)),
                bowls: i % 3 != 0,
                home_style: (i % crate::wardrobe::HOME_STYLES) as u8,
                ..House::default()
            });
            pet.temper.nap_after = 4.0;
            let mut dice = 17u32.wrapping_add(i as u32);
            for step in 0..360 {
                dice = dice.wrapping_mul(1664525).wrapping_add(1013904223);
                let pointer = vec2(((dice % 17) as f32) * 0.4 - 3.0, ((dice % 9) as f32) * 0.3 - 1.2);
                if step == 40 {
                    pet.go_for(Some(vec2(2.4, 0.3) - pet.seen()));
                }
                if step == 90 {
                    pet.go_for(None);
                }
                if step == 140 {
                    pet.hide();
                }
                if step == 170 {
                    pet.emerge();
                }
                if step == 220 {
                    pet.needs.hunger = 0.3;
                    pet.needs.thirst = 0.3;
                }
                pet.update(
                    1.0 / 20.0,
                    Input {
                        pointer: Some(pointer),
                        clicked: step % 47 == 0,
                        held: step % 83 == 0,
                        ..Input::default()
                    },
                );
                assert!(pet.here().is_finite(), "{} left the world at {step}", species.id());
                assert!(pet.after.is_finite(), "{} pose broke at {step}", species.id());
                assert!(pet.needs.hunger.is_finite() && pet.needs.thirst.is_finite());
                assert!(pet.house.food_fill.is_finite() && pet.house.water_fill.is_finite());
            }
            pet.hide();
            wait_with(&mut pet, HIDING + 0.3, vec2(4.0, 0.0));
            pet.emerge();
            wait_with(&mut pet, EMERGING + 0.5, vec2(0.3, 0.0));
            assert!(!pet.hidden(), "{} stuck hidden", species.id());
        }
    }

    #[test]
    fn a_hungry_pet_finishes_the_bed_walk_before_the_bowl() {
        let bed = vec2(4.0, 0.0);
        let food = vec2(4.8, 0.6);
        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 9);
        pet.needs.hunger = 0.3;
        pet.needs.thirst = 0.84;
        let mut at = Vec2::ZERO;
        let host = |pet: &mut Pet, at: Vec2| {
            pet.host(House {
                live: true,
                home: Some(bed - at),
                home_style: 2,
                food: Some(food - at),
                water: Some(vec2(5.4, 0.6) - at),
                bowls: true,
                hour: 12.0,
                ..House::default()
            });
        };
        host(&mut pet, at);
        pet.nap_at_home();
        let mut walked = false;
        for _ in 0..480 {
            host(&mut pet, at);
            at += pet.update(1.0 / 60.0, Input { pointer: Some(vec2(2.0, 0.4)), ..Input::default() });
            if pet.walking_to_bed() {
                walked = true;
                assert!(pet.needs.hunger < 0.45, "pet ate before finishing the walk home");
            }
            if pet.settled_on_bed() {
                break;
            }
        }
        assert!(walked, "hungry pet never started the walk home");
        assert!(pet.settled_on_bed(), "hungry pet did not reach the bed first");
        assert!(pet.needs.hunger < 0.45, "hungry pet ate during the walk home");
    }
}
