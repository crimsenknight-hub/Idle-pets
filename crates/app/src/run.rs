use crate::desk::Desk;
use crate::fetch::Fetch;
use crate::link::{Link, Status, Wish};
use crate::menu::{self, Order};
use crate::news::News;
use crate::play::{self, Play};
use crate::settings::{Saves, Settings, folder};
use crate::stage::{Failure, Frame, Stage, YardView};
use crate::{autostart, pointer};
use pitterpat_core::glam::{Vec2, vec2};
use pitterpat_core::look::Look;
use pitterpat_core::moves::Mood;
use pitterpat_core::pet::{House, Input, Pet, Temper};
use pitterpat_core::raster::{Canvas, ground_to_screen, screen_to_ground};
use pitterpat_core::rig::Pose;
use pitterpat_core::voice;
use pitterpat_core::wardrobe::Outfit;
use pitterpat_core::yard::{self, Layer};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

const ICON: usize = 32;
const VISIBLE_PIXELS: f32 = 0.3;
const HIDDEN_POLL: Duration = Duration::from_millis(500);
const GOOD_MANNERS: Duration = Duration::from_secs(20);
const PRINT_LIFE: f32 = 8.0;
const PRINT_CAP: usize = 6;
static YARD_FULL_REDRAWS: AtomicU64 = AtomicU64::new(0);
static YARD_REDRAWS: AtomicU64 = AtomicU64::new(0);

pub fn yard_full_redraws() -> u64 {
    YARD_FULL_REDRAWS.load(Ordering::Relaxed)
}

pub fn yard_redraws() -> u64 {
    YARD_REDRAWS.load(Ordering::Relaxed)
}

pub fn quit_file() -> std::path::PathBuf {
    folder().join("quit")
}

pub fn settings_file() -> std::path::PathBuf {
    folder().join("open-settings")
}

fn asked_with(file: std::path::PathBuf) -> bool {
    file.exists() && std::fs::remove_file(file).is_ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Quit,
    Restart,
}

pub fn run(stage: &mut dyn Stage) -> Result<Ending, Failure> {
    let mut settings = Settings::load();
    let _guard = Borrowed;
    let _ = pointer::recover(None);
    let mut seen = Settings::changed_at();
    if settings.take_away_credit(crate::settings::unix_now()) > 0 {
        if let Err(e) = settings.save() {
            eprintln!("pitterpat: could not save settings: {e}");
        }
        seen = Settings::changed_at();
    }
    let _ = asked_with(quit_file());
    let _ = asked_with(settings_file());
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.subsec_nanos() | 1);
    let mut pet = hatch(&settings, seed);
    if settings.paused {
        pet.hide();
        pet.tuck_away();
    }
    let news = News::new();
    let mut link: Option<Link> = None;
    let mut canvas = Canvas::default();
    stage.film(settings.obs);
    let mut desk = stage.desk();
    let mut at = start(&desk, stage.pointer());
    refresh_tray(stage, &settings);
    let mut last = Instant::now();
    let mut next = last;
    let mut chores = last;
    let mut saves = Saves::new(last);
    let ask_at = last + GOOD_MANNERS;
    let mut shown: Option<Picture> = None;
    let mut prints: Vec<(f64, f64, u8, f32, f32)> = Vec::new();
    let mut planted = [false; 4];
    let mut play = Play::new(seed);
    let mut last_random_outfit = settings.outfit;
    let mut fetch = Fetch::new();
    let mut carry = crate::carry::Carry::default();
    let mut yard: Vec<Layer> = Vec::new();
    let mut yard_key: Vec<String> = Vec::new();
    let mut yard_bytes = 0usize;
    let mut bed_lip = Layer::new(8, 8);

    loop {
        let placing_before = settings.placing;
        let now = Instant::now();
        if next > now {
            stage.wait(next - now)?;
        } else {
            stage.wait(Duration::ZERO)?;
        }
        if crate::platform::leaving() {
            let mut kept = latest(&settings, &settings);
            kept.mark_clean();
            keep(&kept, &mut seen);
            let _ = pointer::take_off();
            stage.hide_yard();
            stage.hide();
            report_stats();
            report_memory(&canvas, &yard, &bed_lip, settings.obs, true);
            return Ok(Ending::Quit);
        }
        if crate::platform::save_now() {
            let kept = latest(&settings, &settings);
            keep(&kept, &mut seen);
        }

        let mut fresh = settings.clone();
        let mut changed = false;
        let mut orders = stage.orders();
        orders.extend(news.orders());
        for wish in link.iter().flat_map(Link::wishes) {
            match wish {
                Wish::Change(text) => fresh = fresh.with(&text),
                Wish::Do(order) => orders.push(order),
            }
        }
        for order in orders {
            match order {
                Order::Wear(look) => fresh.look = look,
                Order::Point(cursor) => fresh.cursor = cursor,
                Order::Follow(speed) => fresh.speed = speed,
                Order::Sound(on) => fresh.sound = on,
                Order::Pause(on) => fresh.paused = on,
                Order::Film(on) => fresh.obs = on,
                Order::StartWithComputer(on) => {
                    if let Err(e) = autostart::set(on) {
                        eprintln!("pitterpat: could not change start with computer: {e}");
                    }
                    changed = true;
                }
                Order::Perform(mood) if !pet.hidden() => pet.start(mood),
                Order::Perform(_) => {}
                Order::Nap(after) => fresh.nap_after = after,
                Order::Frames(fps) => fresh.max_fps = fps,
                Order::Settings => link = open_settings(status(&fresh), None),
                Order::Rename => link = open_settings(status(&fresh), Some("name")),
                Order::Restart => {
                    let mut kept = latest(&fresh, &settings);
                    kept.mark_clean();
                    keep(&kept, &mut seen);
                    let _ = pointer::take_off();
                    stage.hide_yard();
                    stage.hide();
                    return Ok(Ending::Restart);
                }
                Order::Quit => {
                    let mut kept = latest(&fresh, &settings);
                    kept.mark_clean();
                    keep(&kept, &mut seen);
                    let _ = pointer::take_off();
                    stage.hide_yard();
                    stage.hide();
                    report_stats();
                    return Ok(Ending::Quit);
                }
                Order::Place(what) => {
                    if what == 4 {
                        fresh.roam = crate::settings::MoveMode::Follow;
                    } else if what == 0 {
                        fresh.roam = crate::settings::MoveMode::Stay;
                        fresh.show_home = true;
                        if fresh.home.is_none() {
                            fresh.placing = 1;
                        }
                    } else {
                        fresh.placing = what;
                        fresh.roam = crate::settings::MoveMode::Stay;
                        fresh.show_home = true;
                    }
                }
                Order::Care(tool) => fresh.tool = tool,
                Order::Bathe => {
                    pet.bathe();
                    fresh.needs = pet.needs;
                }
                Order::Plaything(_) => fresh.toy = pitterpat_core::yard::Toy::None,
                Order::ToySize(size) => fresh.toy_size = size,
                Order::Bell(on) => fresh.bell = on,
                Order::WearSlot(slot, design) => {
                    if fresh.hoard.unlocked(fresh.gacha, fresh.look.species.id(), slot, design) {
                        fresh.outfit.set(slot, design);
                    }
                }
                Order::RandomOutfit => {
                    let seed = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(1, |d| d.subsec_nanos() | 1);
                    let previous =
                        if fresh.outfit == Outfit::NONE { last_random_outfit } else { fresh.outfit };
                    fresh.outfit = pitterpat_core::gacha::random_outfit_after(
                        &fresh.hoard,
                        fresh.gacha,
                        fresh.look.species.id(),
                        seed,
                        previous,
                    );
                    last_random_outfit = fresh.outfit;
                }
                Order::RemoveAll => {
                    if fresh.outfit != Outfit::NONE {
                        last_random_outfit = fresh.outfit;
                    }
                    fresh.outfit = Outfit::NONE;
                    fresh.look.accessory = pitterpat_core::wear::Accessory::None;
                }
                Order::Prints(on) => fresh.prints = on,
                Order::HomeStyle(style) => fresh.home_style = style,
                Order::Gacha(on) => fresh.gacha = on,
                Order::Pull => play.ask_chest(&mut fresh, at),
                Order::Starter => link = open_settings(status(&fresh), Some("starter")),
            }
        }
        if fresh != settings {
            fresh.settle_wardrobe();
            saves.user(now);
        }

        let now = Instant::now();
        if now >= chores {
            chores = now + Duration::from_secs(1);
            if asked_with(quit_file()) {
                let mut kept = latest(&fresh, &settings);
                kept.mark_clean();
                keep(&kept, &mut seen);
                let _ = pointer::take_off();
                stage.hide_yard();
                stage.hide();
                report_stats();
                return Ok(Ending::Quit);
            }
            if asked_with(settings_file()) {
                link = open_settings(status(&fresh), None);
            }
            if link.as_ref().is_some_and(Link::idle) {
                link = None;
                crate::platform::release_unused();
            }
            fresh = Settings::settle(fresh, &mut seen);
            let mut kept = latest(&fresh, &settings);
            saves.checkpoint(now, &mut kept, &mut seen);
            fresh.checkpoint_at = kept.checkpoint_at;
            fresh.session_started = kept.session_started;
            fresh.session_open = kept.session_open;
            desk = stage.desk();
            pointer::hold(fresh.cursor);
            if !settings.asked_to_start && now >= ask_at {
                fresh.asked_to_start = true;
                if !autostart::enabled() {
                    news.ask_to_start_with_computer();
                }
                saves.user(now);
            }
        }
        if fresh.look.species != settings.look.species {
            remember_outfit(&mut fresh, settings.look.species.id(), settings.outfit);
            fresh.remember_name(settings.look.species.id(), &settings.name);
            fresh.outfit = outfit_for(&fresh, fresh.look.species.id());
            fresh.name = fresh.name_for(fresh.look.species.id());
            fresh.settle_wardrobe();
        } else {
            let id = fresh.look.species.id();
            let outfit = fresh.outfit;
            remember_outfit(&mut fresh, id, outfit);
            let name = fresh.name.clone();
            fresh.remember_name(id, &name);
        }
        if fresh != settings {
            if settings.look.species != fresh.look.species {
                prints.clear();
                planted = [false; 4];
            }
            adopt(&mut pet, &settings, &fresh, seed);
            if settings.obs != fresh.obs {
                stage.film(fresh.obs);
                desk = stage.desk();
                shown = None;
            }
            if settings.outfit != fresh.outfit
                || settings.name != fresh.name
                || settings.see_through != fresh.see_through
            {
                shown = None;
            }
            settings = fresh;
            settings.toy = pitterpat_core::yard::Toy::None;
            changed = true;
        }
        if changed {
            refresh_tray(stage, &settings);
            if let Some(open) = &link {
                open.tell(status(&settings));
            }
        }

        let elapsed = (now - last).as_secs_f32();
        last = now;
        let pointer = stage.pointer();
        let goal = pointer;
        at = desk.settle(at.0, at.1);
        let Some(screen) = desk.at(at.0, at.1).map(|i| desk.screens[i]) else {
            next = now + HIDDEN_POLL;
            continue;
        };
        let pet_px = Look::fitted(settings.look.size, screen.w as f32, screen.h as f32, screen.scale as f32);
        let reach = pet_px as f64 * screen.scale;
        let dpi = (screen.scale * screen.density) as f32;
        play.set_dpi(dpi);
        play.set_pet_px(pet_px);
        fetch.set_dpi(dpi);
        fetch.set_pet_px(reach);
        let pressed = stage.clicked();
        let lifted = stage.released();
        let down = stage.held();
        let hidden = settings.paused;
        let swallow = carry.tick(&mut settings, pointer, pressed, down, elapsed, dpi, hidden, pet_px);
        if carry.placed() {
            saves.user(now);
        }
        if settings.paused {
            pet.hide();
            stage.hide_yard();
        } else {
            pet.emerge();
        }
        let toward = goal
            .map(|p| screen_to_ground(vec2(((p.0 - at.0) / reach) as f32, ((p.1 - at.1) / reach) as f32)));
        let clicked = pressed && !swallow;
        let chest_click = (pressed || lifted) && !swallow;
        let held = down && !carry.holding();
        let loot_click = play.blocks_click(&settings, pointer) || fetch.blocks_click(&settings, pointer);
        let fetch_click = fetch.blocks_click(&settings, pointer);
        let mut kept = settings.clone();
        if settings.placing != 0
            && placing_before == settings.placing
            && clicked
            && let Some(p) = pointer
        {
            match settings.placing {
                1 if settings.show_home => kept.home = Some(p),
                2 if settings.show_bowls => kept.food = Some(p),
                3 if settings.show_bowls => kept.water = Some(p),
                _ => {}
            }
            kept.placing = 0;
        }
        if let Some(p) = pointer {
            let near = |spot: Option<(f64, f64)>| {
                spot.is_some_and(|s| (s.0 - p.0).hypot(s.1 - p.1) < 36.0 * f64::from(dpi))
            };
            if held && near(settings.shown_home()) {
                kept.home = Some(p);
            } else if held && near(settings.shown_food()) {
                kept.food = Some(p);
            } else if held && near(settings.shown_water()) {
                kept.water = Some(p);
            }
            if clicked && near(settings.shown_food()) {
                kept.food_fill = 1.0;
            }
            if clicked && near(settings.shown_water()) {
                kept.water_fill = 1.0;
            }
        }
        let local = |spot: Option<(f64, f64)>| {
            spot.map(|p| screen_to_ground(vec2(((p.0 - at.0) / reach) as f32, ((p.1 - at.1) / reach) as f32)))
        };
        if let Some(home_screen) =
            desk.at(0.0, 0.0).map(|i| desk.screens[i]).or_else(|| desk.screens.first().copied())
        {
            if kept.show_home && kept.home.is_none() {
                kept.home = Some((home_screen.x + home_screen.w * 0.5, home_screen.y + home_screen.h * 0.72));
            }
            if kept.show_bowls {
                kept.food = kept
                    .food
                    .or(Some((home_screen.x + home_screen.w * 0.42, home_screen.y + home_screen.h * 0.78)));
                kept.water = kept
                    .water
                    .or(Some((home_screen.x + home_screen.w * 0.58, home_screen.y + home_screen.h * 0.78)));
            }
        }
        pet.host(House {
            live: kept.shown_home().is_some() && !kept.roam.follows(),
            focus: kept.roam == crate::settings::MoveMode::Focus,
            home: local(kept.shown_home()),
            home_style: kept.home_style,
            food: local(kept.shown_food()),
            water: local(kept.shown_water()),
            food_fill: kept.food_fill,
            water_fill: kept.water_fill,
            bowls: kept.show_bowls,
            hour: hour_now(),
            tool: kept.tool,
            toy: pitterpat_core::yard::Toy::None,
            toy_size: kept.toy_size,
        });
        pet.outfit = kept.outfit;
        pet.called = kept.name.clone();
        pet.needs = kept.needs;
        let on_pet = toward.is_some_and(|p| p.length() < 0.8);
        fetch.hear_click(clicked, elapsed);
        let doubled = fetch.doubled_click();
        play.tick(play::Tick {
            settings: &mut kept,
            pet: &mut pet,
            pet_at: at,
            pointer,
            clicked: chest_click,
            elapsed,
            reach,
        });
        fetch.tick(&mut kept, &mut pet, at, pointer, held, elapsed, reach, Some(&desk));
        let toy_click = loot_click || fetch.toy_in_hand() || fetch.blocks_click(&kept, pointer);
        if clicked && !toy_click && (doubled || !fetch.play_session()) {
            pet.note_click(on_pet);
        }
        stage.catch_yard(fetch.catches_pointer(&kept, pointer));
        let felt = Input {
            pointer: toward,
            clicked: clicked && !toy_click,
            held: held && !fetch_click,
            scroll: stage.scrolled(),
        };
        let travel = pet.update(elapsed, felt);
        kept.needs = pet.needs;
        kept.food_fill = pet.house.food_fill;
        kept.water_fill = pet.house.water_fill;
        kept.play = settings.play + elapsed.max(0.0);
        let filled =
            clicked && (kept.food_fill != settings.food_fill || kept.water_fill != settings.water_fill);
        let user_move = kept.home != settings.home
            || kept.food != settings.food
            || kept.water != settings.water
            || kept.placing != settings.placing
            || kept.outfit != settings.outfit
            || kept.gacha != settings.gacha
            || play.acted()
            || filled;
        let background = kept.needs != settings.needs
            || kept.play != settings.play
            || kept.food_fill != settings.food_fill
            || kept.water_fill != settings.water_fill
            || kept.hoard != settings.hoard
            || play.dirty();
        settings = kept;
        settings.toy = pitterpat_core::yard::Toy::None;
        settings.session_open = true;
        if settings.session_started == 0 {
            settings.session_started = crate::settings::unix_now();
        }
        if user_move {
            saves.user(now);
        } else if background {
            saves.background();
        }
        saves.due(now, &settings, &mut seen);
        if let Some(open) = &link {
            open.tell(status(&settings));
        }
        let step: Vec2 = ground_to_screen(travel.extend(0.0));
        if travel != Vec2::ZERO {
            let wanted = (at.0 + step.x as f64 * reach, at.1 + step.y as f64 * reach);
            let walk_goal = if pet.walking_to_bed() { settings.shown_home().or(goal) } else { goal };
            at = desk.walk(at, (step.x as f64 * reach, step.y as f64 * reach), walk_goal);
            let short = vec2(((at.0 - wanted.0) / reach) as f32, ((at.1 - wanted.1) / reach) as f32);
            pet.nudge(screen_to_ground(short));
        }
        if pet.hidden() {
            if shown.take().is_some() {
                stage.hide();
            }
            pet.sounds();
            next = now + HIDDEN_POLL;
            continue;
        }
        if settings.sound {
            let heard = pet.sounds().next();
            if let Some(s) = heard {
                stage.sound(voice::wav(&voice::speak(pet.species, s)));
            }
        } else {
            pet.sounds();
        }

        let scale = pet_picture_scale(reach, screen.density);
        let mut draw_at = at;
        let home_scale = pitterpat_core::homes::bed_scale_for(scale / screen.density as f32);
        let near_bed = settings
            .shown_home()
            .is_some_and(|home| (home.0 - at.0).hypot(home.1 - at.1) < 56.0 * home_scale as f64);
        if pet.settled_on_bed() && near_bed {
            draw_at.1 -= (pitterpat_core::homes::rest_lift(settings.home_style) * home_scale) as f64;
        }
        canvas.fit(scale);
        let left = draw_at.0 - canvas.anchor.x as f64 / screen.density;
        let top = draw_at.1 - canvas.anchor.y as f64 / screen.density;
        canvas.nudge = vec2(
            ((left - left.floor()) * screen.density) as f32,
            ((top - top.floor()) * screen.density) as f32,
        );
        let picture = Picture {
            pose: pet.pose(),
            look: settings.look,
            outfit: settings.outfit,
            name: settings.name.clone(),
            left,
            top,
            scale,
            puffs: pet.has_puffs(),
            carrying: fetch.carried_toy().is_some(),
        };
        if shown.as_ref().is_none_or(|s| picture.differs(s)) {
            pet.draw(&mut canvas, scale, settings.look.outline, scale < 280.0);
            if pet.mood() == Some(Mood::Nap)
                && let Some(home) = settings.shown_home()
                && near_bed
            {
                let lip = vec2(
                    canvas.anchor.x + ((home.0 - draw_at.0) * screen.density) as f32,
                    canvas.anchor.y + ((home.1 - draw_at.1) * screen.density) as f32,
                );
                let solid: Vec<bool> = canvas.pixels.iter().map(|pixel| pixel >> 24 != 0).collect();
                pitterpat_core::homes::cover_pet(
                    &mut canvas.pixels,
                    canvas.width,
                    canvas.height,
                    lip,
                    home_scale * screen.density as f32,
                    settings.home_style,
                    &mut bed_lip,
                );
                for (pixel, solid) in canvas.pixels.iter_mut().zip(solid) {
                    if !solid {
                        *pixel = 0;
                    }
                }
            }
            if !settings.name.is_empty() {
                let name_at = vec2(
                    canvas.anchor.x + ((at.0 - draw_at.0) * screen.density) as f32,
                    canvas.anchor.y + ((at.1 - draw_at.1) * screen.density) as f32 + 36.0 * dpi,
                );
                let mut plate = Layer {
                    width: canvas.width,
                    height: canvas.height,
                    pixels: std::mem::take(&mut canvas.pixels),
                };
                yard::plate(
                    &mut plate,
                    name_at,
                    dpi,
                    yard::Plate {
                        name: &settings.name,
                        design: 0,
                        border: settings.outfit.border,
                        ink: settings.name_ink,
                        back: settings.name_back,
                        edge: settings.name_edge,
                    },
                );
                canvas.pixels = plate.pixels;
            }
            if let Some(toy) = fetch.carried_toy() {
                let pose = pet.pose();
                let bones = pose.bones(&pet.model.blueprint);
                let unit = pet_px * dpi;
                let head = canvas.anchor
                    + ground_to_screen(
                        bones[pitterpat_core::anatomy::HEAD]
                            .transform_point3(pet.model.blueprint.head_centre),
                    ) * unit;
                let ahead = ground_to_screen(
                    pitterpat_core::glam::Quat::from_rotation_z(pet.heading())
                        * pitterpat_core::glam::Vec3::X,
                );
                let mouth = head + ahead * (18.0 * dpi);
                let mut shown = toy;
                let shift = mouth - shown.centre();
                for blob in &mut shown.blobs {
                    *blob += shift;
                }
                let mut plate = Layer {
                    width: canvas.width,
                    height: canvas.height,
                    pixels: std::mem::take(&mut canvas.pixels),
                };
                shown.paint(&mut plate, fetch_scale(&settings, dpi, pet_px));
                canvas.pixels = plate.pixels;
            }
            let faded = settings.see_through > 0.0;
            let kept = faded.then(|| canvas.pixels.clone());
            if faded {
                see_through(&mut canvas.pixels, settings.see_through);
            }
            let shown_ok = stage.show(&Frame {
                canvas: &canvas,
                left: left.floor() as i32,
                top: top.floor() as i32,
                screen,
            });
            if let Some(kept) = kept {
                canvas.pixels = kept;
            }
            shown_ok?;
            shown = Some(picture);
        }
        if settings.prints
            && let Some(kind) = settings.look.species.tracks()
            && !settings.paused
        {
            let pose = pet.pose();
            for (leg, foot) in pose.feet.iter().enumerate() {
                let down = foot.z <= 0.045;
                if down && !planted[leg] {
                    let screen = ground_to_screen(*foot);
                    let ahead = pose.rotation * pitterpat_core::glam::Vec3::X;
                    let step = pitterpat_core::raster::ground_to_screen(ahead);
                    let turn = step.y.atan2(step.x) + std::f32::consts::FRAC_PI_2;
                    prints.push((
                        at.0 + screen.x as f64 * reach,
                        at.1 + screen.y as f64 * reach,
                        kind,
                        turn,
                        0.0,
                    ));
                    if prints.len() > PRINT_CAP {
                        prints.remove(0);
                    }
                }
                planted[leg] = down;
            }
        } else if settings.paused || !settings.prints {
            prints.clear();
            planted = [false; 4];
        }
        for print in &mut prints {
            print.4 += elapsed.max(0.0);
        }
        prints.retain(|print| print.4 < PRINT_LIFE);
        if settings.paused {
            stage.hide_yard();
            yard_key.clear();
            yard.clear();
            play.saved();
        } else {
            show_yard(
                stage,
                &settings,
                &pet,
                at,
                draw_at,
                &canvas,
                screen.density,
                &prints,
                &play,
                &fetch,
                dpi,
                pet_px,
                elapsed,
                screen,
                &desk,
                &mut yard,
                &mut yard_key,
                &mut yard_bytes,
            )?;
            report_memory(&canvas, &yard, &bed_lip, settings.obs, false);
            play.saved();
        }
        let wanted = if fetch.toys_busy() { pet.wanted_fps().max(60.0) } else { pet.wanted_fps() };
        let pace = Duration::from_secs_f32(1.0 / pace_fps(wanted, pet_px, settings.max_fps));
        next = (next + pace).max(now);
    }
}

struct Borrowed;

impl Drop for Borrowed {
    fn drop(&mut self) {
        let _ = pointer::take_off();
    }
}

struct Picture {
    pose: Pose,
    look: Look,
    outfit: pitterpat_core::wardrobe::Outfit,
    name: String,
    left: f64,
    top: f64,
    scale: f32,
    puffs: bool,
    carrying: bool,
}

impl Picture {
    fn differs(&self, from: &Picture) -> bool {
        self.puffs
            || from.puffs
            || self.carrying
            || from.carrying
            || (self.look, self.outfit, self.scale) != (from.look, from.outfit, from.scale)
            || self.name != from.name
            || (self.left - from.left).abs() + (self.top - from.top).abs() > 0.1
            || self.pose.apart(&from.pose) * self.scale > VISIBLE_PIXELS
    }
}

fn pet_picture_scale(reach: f64, density: f64) -> f32 {
    (reach * density) as f32
}

fn hatch(s: &Settings, seed: u32) -> Pet {
    let mut pet = Pet::new(s.look.species, s.look.coat, s.look.accessory, seed);
    pet.temper = temper(s);
    pet.outfit = s.outfit;
    pet.needs = s.needs;
    pet.called = s.name.clone();
    pet.dress(s.look.coat, s.look.accessory);
    pet.tuck_away();
    pet
}

fn hour_now() -> f32 {
    crate::clock::hour()
}

fn remember_outfit(settings: &mut Settings, id: &str, outfit: pitterpat_core::wardrobe::Outfit) {
    if let Some(slot) = settings.outfits.iter_mut().find(|(who, _)| who == id) {
        slot.1 = outfit;
    } else {
        settings.outfits.push((id.to_string(), outfit));
    }
}

fn outfit_for(settings: &Settings, id: &str) -> pitterpat_core::wardrobe::Outfit {
    settings.outfits.iter().find(|(who, _)| who == id).map(|(_, outfit)| *outfit).unwrap_or_default()
}

fn report_stats() {
    if std::env::var_os("PITTERPAT_STATS").is_none() {
        return;
    }
    eprintln!(
        "pitterpat: bed rebuilds {} yard full redraws {} yard redraws {}",
        pitterpat_core::homes::bed_rebuilds(),
        yard_full_redraws(),
        yard_redraws()
    );
}

fn layer_bytes(layer: &Layer) -> usize {
    layer.pixels.capacity() * 4
}

fn layers_bytes(layers: &[Layer]) -> usize {
    layers.iter().map(layer_bytes).sum()
}

fn report_memory(canvas: &Canvas, yard: &[Layer], lip: &Layer, filmed: bool, force: bool) {
    if std::env::var_os("PITTERPAT_STATS").is_none() {
        return;
    }
    static LAST: AtomicU64 = AtomicU64::new(0);
    let yard_len = yard.iter().map(|layer| layer.pixels.len() as u64).sum::<u64>();
    let now = u64::from(filmed) ^ (yard_len << 8) ^ (canvas.pixels.len() as u64);
    if !force && LAST.swap(now, Ordering::Relaxed) == now {
        return;
    }
    eprintln!(
        "pitterpat: surfaces {} pet {}x{}{} yards {} lip {} beds {} font 0",
        1 + yard.len(),
        canvas.width,
        canvas.height,
        if filmed { " filmed" } else { "" },
        layers_bytes(yard),
        layer_bytes(lip),
        pitterpat_core::homes::cache_bytes()
    );
}

#[allow(clippy::too_many_arguments)]
fn show_yard(
    stage: &mut dyn Stage,
    settings: &Settings,
    _pet: &Pet,
    pet_at: (f64, f64),
    _draw_at: (f64, f64),
    _canvas: &Canvas,
    _density: f64,
    prints: &[(f64, f64, u8, f32, f32)],
    play: &Play,
    fetch: &Fetch,
    dpi: f32,
    pet_px: f32,
    _seconds: f32,
    screen: crate::desk::Screen,
    desk: &crate::desk::Desk,
    layers: &mut Vec<Layer>,
    yard_key: &mut Vec<String>,
    yard_bytes: &mut usize,
) -> Result<(), Failure> {
    let surfaces = yard_surfaces(settings, pet_at, prints, play, fetch, desk, screen, pet_px, dpi);
    if surfaces.is_empty() {
        stage.hide_yard();
        yard_key.clear();
        layers.clear();
        return Ok(());
    }
    layers.resize_with(surfaces.len(), || Layer::new(8, 8));
    layers.truncate(surfaces.len());
    yard_key.resize(surfaces.len(), String::new());
    let mut views = Vec::new();
    *yard_bytes = 0;
    for (index, surface) in surfaces.iter().enumerate() {
        let layer = &mut layers[index];
        if yard_key[index] != surface.key || layer.width != surface.width || layer.height != surface.height {
            if layer.width != surface.width || layer.height != surface.height {
                layer.fit(surface.width, surface.height);
            } else {
                layer.clear();
            }
            let at = |p: (f64, f64)| vec2((p.0 - surface.left) as f32, (p.1 - surface.top) as f32);
            match surface.role {
                "bed" => {
                    if let Some(home) = settings.shown_home() {
                        let home_scale = pitterpat_core::homes::bed_scale_for(pet_px) * dpi;
                        yard::home(layer, at(home), home_scale, settings.home_style);
                    }
                    for (i, print) in prints.iter().enumerate() {
                        if !inside(surface, (print.0, print.1)) {
                            continue;
                        }
                        let fade = (1.0 - print.4 / PRINT_LIFE).clamp(0.0, 1.0) * (i + 1) as f32
                            / prints.len().max(1) as f32;
                        yard::track_turned(
                            layer,
                            at((print.0, print.1)),
                            dpi * (pet_px / 96.0).max(0.45),
                            fade,
                            print.2,
                            settings.print_ink,
                            print.3,
                        );
                    }
                    YARD_FULL_REDRAWS.fetch_add(1, Ordering::Relaxed);
                }
                "food" => {
                    if let Some(food) = settings.shown_food() {
                        yard::bowl_look(
                            layer,
                            at(food),
                            dpi,
                            settings.food_fill,
                            false,
                            settings.bowl_skin,
                            settings.bowl_colour,
                        );
                    }
                }
                "water" => {
                    if let Some(water) = settings.shown_water() {
                        yard::bowl_look(
                            layer,
                            at(water),
                            dpi,
                            settings.water_fill,
                            true,
                            settings.bowl_skin,
                            settings.bowl_colour,
                        );
                    }
                }
                "coins" | "chest" | "drop" => {
                    play.draw(layer, settings, pet_at, (surface.left, surface.top));
                }
                _ => fetch.draw_toys(layer, settings, (surface.left, surface.top)),
            }
            if settings.see_through > 0.0 {
                see_through(&mut layer.pixels, settings.see_through);
            }
            yard_key[index] = surface.key.clone();
            YARD_REDRAWS.fetch_add(1, Ordering::Relaxed);
        }
        *yard_bytes += layer.pixels.len() * 4;
    }
    yard_key.truncate(surfaces.len());
    for (index, surface) in surfaces.iter().enumerate() {
        let layer = &layers[index];
        views.push(YardView {
            pixels: &layer.pixels,
            width: layer.width,
            height: layer.height,
            left: surface.left as i32,
            top: surface.top as i32,
        });
    }
    stage.show_yards(&views)?;
    if std::env::var_os("PITTERPAT_STATS").is_some() {
        eprintln!("pitterpat: pet {}x{}", _canvas.width, _canvas.height);
        for surface in &surfaces {
            eprintln!("pitterpat: {} {}x{}", surface.role, surface.width, surface.height);
        }
    }
    Ok(())
}

struct YardSurface {
    role: &'static str,
    left: f64,
    top: f64,
    width: usize,
    height: usize,
    key: String,
}

fn inside(surface: &YardSurface, spot: (f64, f64)) -> bool {
    spot.0 >= surface.left
        && spot.1 >= surface.top
        && spot.0 < surface.left + surface.width as f64
        && spot.1 < surface.top + surface.height as f64
}

fn item_window(
    role: &'static str,
    spot: (f64, f64),
    pad: f64,
    desk: &crate::desk::Desk,
    fallback: crate::desk::Screen,
    key: String,
) -> YardSurface {
    let screen = desk.at(spot.0, spot.1).map(|i| desk.screens[i]).unwrap_or(fallback);
    let (left, top, width, height) = clip_yard(yard_layout(&[spot], pad), screen);
    YardSurface { role, left, top, width, height, key }
}

#[allow(clippy::too_many_arguments)]
fn yard_surfaces(
    settings: &Settings,
    pet_at: (f64, f64),
    prints: &[(f64, f64, u8, f32, f32)],
    play: &Play,
    fetch: &Fetch,
    desk: &crate::desk::Desk,
    fallback: crate::desk::Screen,
    pet_px: f32,
    dpi: f32,
) -> Vec<YardSurface> {
    let mut surfaces = Vec::new();
    if let Some(home) = settings.shown_home() {
        let pad = yard_pad(settings, pet_px, dpi);
        let print_key = prints
            .iter()
            .map(|print| format!("{:.0},{:.0},{:.1}", print.0, print.1, print.4))
            .collect::<Vec<_>>()
            .join(";");
        surfaces.push(item_window(
            "bed",
            home,
            pad,
            desk,
            fallback,
            format!("bed:{home:?}:{}:{pet_px}:{print_key}", settings.home_style),
        ));
    }
    if let Some(food) = settings.shown_food() {
        surfaces.push(item_window(
            "food",
            food,
            48.0 * f64::from(dpi),
            desk,
            fallback,
            format!("food:{food:?}:{}:{}", settings.food_fill, settings.bowl_skin),
        ));
    }
    if let Some(water) = settings.shown_water() {
        surfaces.push(item_window(
            "water",
            water,
            48.0 * f64::from(dpi),
            desk,
            fallback,
            format!("water:{water:?}:{}:{}", settings.water_fill, settings.bowl_skin),
        ));
    }
    if settings.gacha
        && let Some(coins) = play.coins_at(settings, pet_at)
    {
        surfaces.push(item_window(
            "coins",
            coins,
            56.0 * f64::from(dpi),
            desk,
            fallback,
            format!("coins:{coins:?}:{}", settings.hoard.coins),
        ));
    }
    if let Some(chest) = play.chest_at() {
        surfaces.push(item_window(
            "chest",
            chest,
            48.0 * f64::from(dpi),
            desk,
            fallback,
            format!("chest:{chest:?}"),
        ));
    }
    for (index, drop) in play.drop_spots().into_iter().enumerate() {
        surfaces.push(item_window(
            "drop",
            drop,
            20.0 * f64::from(dpi),
            desk,
            fallback,
            format!("drop:{index}:{drop:?}"),
        ));
    }
    if fetch.toys_out()
        && let Some(toy) = fetch.toy_monitor(desk, settings, pet_at).copied().or(Some(fallback))
    {
        surfaces.push(YardSurface {
            role: "toys",
            left: toy.x,
            top: toy.y,
            width: toy.w.ceil().max(8.0) as usize,
            height: toy.h.ceil().max(8.0) as usize,
            key: format!("toys:{}", fetch.toy_mark()),
        });
    }
    surfaces
}

fn clip_yard(layout: (f64, f64, usize, usize), screen: crate::desk::Screen) -> (f64, f64, usize, usize) {
    let (left, top, width, height) = layout;
    let right = (left + width as f64).min(screen.x + screen.w);
    let bottom = (top + height as f64).min(screen.y + screen.h);
    let left = left.max(screen.x);
    let top = top.max(screen.y);
    let width = (right - left).ceil().max(8.0) as usize;
    let height = (bottom - top).ceil().max(8.0) as usize;
    (left, top, width, height)
}

fn fetch_scale(settings: &Settings, dpi: f32, pet_px: f32) -> f32 {
    dpi * settings.toy_size.max(0.8) * (pet_px / 96.0).clamp(0.45, 7.5)
}

fn yard_pad(settings: &Settings, pet_px: f32, dpi: f32) -> f64 {
    let home = pitterpat_core::homes::bed_scale_for(pet_px) * dpi;
    let tall = if settings.shown_home().is_some() {
        pitterpat_core::homes::reach(settings.home_style, home).max(pitterpat_core::homes::half_wide(home))
    } else {
        48.0 * dpi
    };
    f64::from((tall + 72.0 * dpi).max(160.0 * dpi))
}

fn latest(fresh: &Settings, settings: &Settings) -> Settings {
    let mut kept = fresh.clone();
    kept.needs = settings.needs;
    kept.play = settings.play;
    kept.food_fill = settings.food_fill;
    kept.water_fill = settings.water_fill;
    kept.hoard = settings.hoard.clone();
    kept.session_started = settings.session_started.max(fresh.session_started);
    kept.checkpoint_at = settings.checkpoint_at.max(fresh.checkpoint_at);
    kept.session_open = settings.session_open || fresh.session_open;
    kept
}

fn keep(settings: &Settings, seen: &mut Option<SystemTime>) {
    if let Err(e) = settings.save() {
        eprintln!("pitterpat: could not save settings: {e}");
    }
    *seen = Settings::changed_at();
}

fn see_through(pixels: &mut [u32], percent: f32) {
    let keep = ((100.0 - percent.clamp(0.0, 80.0)) * 2.55).round() as u32;
    if keep >= 255 {
        return;
    }
    for pixel in pixels {
        let scale = |shift: u32| (((*pixel >> shift) & 255) * keep / 255) << shift;
        *pixel = scale(0) | scale(8) | scale(16) | scale(24);
    }
}

fn yard_layout(spots: &[(f64, f64)], pad: f64) -> (f64, f64, usize, usize) {
    let left = (spots.iter().map(|p| p.0).fold(f64::MAX, f64::min) - pad).floor();
    let top = (spots.iter().map(|p| p.1).fold(f64::MAX, f64::min) - pad).floor();
    let right = spots.iter().map(|p| p.0).fold(f64::MIN, f64::max) + pad;
    let bottom = spots.iter().map(|p| p.1).fold(f64::MIN, f64::max) + pad;
    let width = (right - left).ceil().max(8.0) as usize;
    let height = (bottom - top).ceil().max(8.0) as usize;
    (left, top, width, height)
}

fn pace_fps(wanted: f32, pet_px: f32, max_fps: f32) -> f32 {
    let capped = if pet_px >= 480.0 && wanted >= 60.0 { 30.0 } else { wanted };
    capped.min(max_fps)
}

fn temper(s: &Settings) -> Temper {
    Temper { speed: s.speed, nap_after: s.nap_after }
}

fn adopt(pet: &mut Pet, old: &Settings, new: &Settings, seed: u32) {
    if old.look.species != new.look.species {
        *pet = hatch(new, seed);
    } else if (old.look.coat, old.look.accessory, old.outfit)
        != (new.look.coat, new.look.accessory, new.outfit)
    {
        pet.outfit = new.outfit;
        pet.dress(new.look.coat, new.look.accessory);
    }
    pet.called = new.name.clone();
    pet.temper = temper(new);
}

fn beside(desk: &Desk, p: (f64, f64)) -> (f64, f64) {
    let near = (p.0 + 160.0, p.1 + 80.0);
    desk.at(p.0, p.1).map_or(near, |i| desk.screens[i].nearest(near.0, near.1))
}

fn start(desk: &Desk, pointer: Option<(f64, f64)>) -> (f64, f64) {
    let home = desk.screens.first().map_or((400.0, 400.0), |s| (s.x + s.w * 0.5, s.y + s.h * 0.6));
    match pointer {
        Some(p) => beside(desk, p),
        None => home,
    }
}

fn refresh_tray(stage: &mut dyn Stage, s: &Settings) {
    stage.tray(menu::build(s), menu::icon(s.look, ICON), ICON);
}

fn status(s: &Settings) -> Status {
    Status { settings: s.clone(), starts: autostart::enabled(), cursors: pointer::SUPPORTED }
}

fn open_settings(status: Status, focus: Option<&str>) -> Option<Link> {
    match Link::open(status) {
        Ok(link) => {
            let mut page = link.page();
            if let Some(focus) = focus {
                page.push_str("&focus=");
                page.push_str(focus);
            }
            if let Err(e) = crate::platform::browse(&page) {
                eprintln!("pitterpat: could not open the settings page: {e}");
            }
            Some(link)
        }
        Err(e) => {
            eprintln!("pitterpat: could not open the settings page: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    fn yard_origin(spots: &[(f64, f64)]) -> (f64, f64) {
        let (left, top, _, _) = super::yard_layout(spots, 128.0);
        (left, top)
    }

    fn on_screen(spot: (f64, f64), origin: (f64, f64)) -> (f64, f64) {
        let local = ((spot.0 - origin.0) as f32, (spot.1 - origin.1) as f32);
        (origin.0 + local.0 as f64, origin.1 + local.1 as f64)
    }

    fn same(a: (f64, f64), b: (f64, f64)) -> bool {
        (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4
    }

    #[test]
    fn home_and_bowls_keep_their_screen_place_while_the_pet_walks() {
        let home = (412.37, 288.61);
        let food = (380.2, 310.4);
        let water = (444.8, 310.9);
        let pets = [(100.1, 200.2), (250.7, 180.3), (412.0, 288.0), (500.9, 400.1), (-40.25, 90.8)];
        for pet in pets {
            let origin = yard_origin(&[pet, home, food, water]);
            assert!(same(on_screen(home, origin), home));
            assert!(same(on_screen(food, origin), food));
            assert!(same(on_screen(water, origin), water));
        }
        let first = yard_origin(&[pets[0], home, food, water]);
        let later = yard_origin(&[pets[3], home, food, water]);
        assert!(same(on_screen(home, first), on_screen(home, later)));
        assert!(same(on_screen(food, first), on_screen(food, later)));
        assert!(same(on_screen(water, first), on_screen(water, later)));
    }

    #[test]
    fn paw_prints_stay_capped_and_fade_out() {
        let mut prints: Vec<(f64, f64, u8, f32, f32)> = Vec::new();
        for n in 0..20 {
            prints.push((n as f64, 0.0, 1, 0.0, 0.0));
            if prints.len() > super::PRINT_CAP {
                prints.remove(0);
            }
        }
        assert_eq!(prints.len(), super::PRINT_CAP);
        for print in &mut prints {
            print.4 += super::PRINT_LIFE;
        }
        prints.retain(|print| print.4 < super::PRINT_LIFE);
        assert!(prints.is_empty());
        assert_eq!(super::PRINT_LIFE, 8.0);
        assert_eq!(super::PRINT_CAP, 6);
        let text = crate::settings::Settings::default().render();
        assert!(!text.contains("print_at"));
        let src = include_str!("run.rs");
        let yard = src.split("fn show_yard").nth(1).unwrap().split("fn clip_yard").next().unwrap();
        assert!(yard.contains("track_turned"), "{yard}");
        assert!(!yard.contains("yard::emote"), "{yard}");
        let frame = src.split("pet.draw").nth(1).unwrap().split("show_yard").next().unwrap();
        assert!(!frame.contains("track_turned"), "{frame}");
    }

    #[test]
    fn a_nap_keeps_the_chosen_pet_scale() {
        assert_eq!(super::pet_picture_scale(320.0, 1.0), 320.0);
        assert_eq!(super::pet_picture_scale(96.0, 1.25), 120.0);
    }

    #[test]
    fn the_yard_pad_stays_near_the_things_it_draws() {
        let settings = crate::settings::Settings::default();
        let pad = super::yard_pad(&settings, 96.0, 1.0);
        assert!(pad < 200.0, "{pad}");
        assert!(pad >= 80.0, "{pad}");
        let mut home = settings.clone();
        home.show_home = true;
        home.home = Some((100.0, 100.0));
        let wide = f64::from(pitterpat_core::homes::half_wide(pitterpat_core::homes::bed_scale_for(680.0)));
        assert!(super::yard_pad(&home, 680.0, 1.0) > wide);
        let (_, _, width, height) = super::yard_layout(&[(100.0, 100.0)], pad);
        assert!(width < 500 && height < 500, "{width}x{height}");
    }

    #[test]
    fn the_two_biggest_pets_walk_at_thirty_frames() {
        assert_eq!(super::pace_fps(60.0, 480.0, 60.0), 30.0);
        assert_eq!(super::pace_fps(60.0, 680.0, 60.0), 30.0);
        assert_eq!(super::pace_fps(60.0, 320.0, 60.0), 60.0);
        assert_eq!(super::pace_fps(24.0, 680.0, 60.0), 24.0);
        assert_eq!(super::pace_fps(60.0, 680.0, 20.0), 20.0);
    }

    #[test]
    fn overlays_are_drawn_only_on_the_pet_window() {
        let src = include_str!("run.rs");
        let yard = src.split("fn show_yard").nth(1).unwrap().split("fn clip_yard").next().unwrap();
        assert!(!yard.contains("yard::emote"), "{yard}");
        assert!(!yard.contains("yard::plate"), "{yard}");
        let frame = src.split("pet.draw").nth(1).unwrap().split("show_yard").next().unwrap();
        assert!(!frame.contains("yard::emote"), "{frame}");
        assert!(frame.contains("yard::plate"), "{frame}");
        assert!(frame.contains("cover_pet"), "{frame}");
    }

    #[test]
    fn toys_on_other_monitors_keep_each_yard_on_its_own_screen() {
        let screens = [
            crate::desk::Screen { x: -1920.0, y: 0.0, w: 1920.0, h: 1080.0, scale: 1.0, density: 1.0 },
            crate::desk::Screen { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0, scale: 1.0, density: 1.0 },
            crate::desk::Screen { x: 1920.0, y: 0.0, w: 1080.0, h: 1920.0, scale: 1.0, density: 1.0 },
        ];
        let desk = crate::desk::Desk::new(screens.to_vec());
        let spots = [(-960.0, 540.0), (960.0, 620.0), (2460.0, 960.0)];
        let union = super::yard_layout(&spots, 180.0);
        assert!(union.2 > 3000 && union.3 > 700, "{union:?}");
        for (index, screen) in screens.iter().copied().enumerate() {
            let here: Vec<_> = spots.iter().copied().filter(|p| desk.at(p.0, p.1) == Some(index)).collect();
            let laid = super::clip_yard(super::yard_layout(&here, 180.0), screen);
            assert!(laid.2 < 800 && laid.3 < 800, "{laid:?}");
            assert!(laid.2 * laid.3 * 4 < 2_000_000, "{laid:?}");
        }
    }

    #[test]
    fn a_far_toy_gets_its_own_yard_pane_instead_of_one_monitor_wide_pane() {
        let screen = crate::desk::Screen { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0, scale: 1.0, density: 1.0 };
        let desk = crate::desk::Desk::new(vec![screen]);
        let mut settings = crate::settings::Settings {
            home: Some((240.0, 720.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            ..crate::settings::Settings::default()
        };
        let mut fetch = crate::fetch::Fetch::new();
        let mut pet = pitterpat_core::pet::Pet::new(
            pitterpat_core::look::Look::default().species,
            0,
            pitterpat_core::wear::Accessory::None,
            1,
        );
        fetch.tick(&mut settings, &mut pet, (240.0, 720.0), None, false, 0.05, 96.0, Some(&desk));
        let toy = fetch.toy_centre(1);
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 720.0),
            Some((f64::from(toy.0), f64::from(toy.1))),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 720.0),
            Some((1500.0, 240.0)),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 720.0),
            Some((1500.0, 240.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        let play = crate::play::Play::new(1);
        let surfaces =
            super::yard_surfaces(&settings, (240.0, 720.0), &[], &play, &fetch, &desk, screen, 96.0, 1.0);
        assert_eq!(surfaces.len(), 2, "expected a bed window and one toy layer");
        assert_eq!(surfaces[0].role, "bed");
        assert_eq!(surfaces[1].role, "toys");
        assert_eq!((surfaces[1].width, surfaces[1].height), (1920, 1080));
        assert!(surfaces[0].width < 900 && surfaces[0].height < 700, "{:?}", surfaces[0].width);
        settings.toys_out = 0;
        fetch.tick(&mut settings, &mut pet, (240.0, 720.0), None, false, 0.05, 96.0, Some(&desk));
        let hidden =
            super::yard_surfaces(&settings, (240.0, 720.0), &[], &play, &fetch, &desk, screen, 96.0, 1.0);
        assert_eq!(hidden.len(), 1);
        assert_eq!(hidden[0].role, "bed");
        let far = [(1500.0, 240.0, 1, 0.0, 0.0), (200.0, 900.0, 1, 0.0, 1.0)];
        let walked =
            super::yard_surfaces(&settings, (240.0, 720.0), &far, &play, &fetch, &desk, screen, 96.0, 1.0);
        assert_eq!((walked[0].width, walked[0].height), (hidden[0].width, hidden[0].height));
        assert!(walked[0].width < 900 && walked[0].height < 700);
    }

    #[test]
    fn bowls_on_separate_monitors_get_small_separate_windows() {
        let screens = [
            crate::desk::Screen { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0, scale: 1.0, density: 1.0 },
            crate::desk::Screen { x: 1920.0, y: 0.0, w: 1080.0, h: 1920.0, scale: 1.0, density: 1.0 },
        ];
        let desk = crate::desk::Desk::new(screens.to_vec());
        let settings = crate::settings::Settings {
            home: Some((240.0, 720.0)),
            show_home: true,
            food: Some((400.0, 760.0)),
            water: Some((2100.0, 800.0)),
            show_bowls: true,
            gacha: false,
            toys_out: 0,
            ..crate::settings::Settings::default()
        };
        let fetch = crate::fetch::Fetch::new();
        let play = crate::play::Play::new(1);
        let surfaces =
            super::yard_surfaces(&settings, (240.0, 720.0), &[], &play, &fetch, &desk, screens[0], 96.0, 1.0);
        assert_eq!(surfaces.iter().map(|surface| surface.role).collect::<Vec<_>>(), ["bed", "food", "water"]);
        for surface in &surfaces {
            assert!(
                surface.width < 700 && surface.height < 700,
                "{} {}x{}",
                surface.role,
                surface.width,
                surface.height
            );
        }
        assert!(surfaces[1].left < 1920.0);
        assert!(surfaces[2].left >= 1920.0);
        let src = include_str!("platform/windows.rs");
        let order =
            src.split("fn order_pet_over_yard").nth(1).unwrap().split("fn ensure_yards").next().unwrap();
        assert!(order.contains("self.yards.iter().rev()"), "{order}");
        let show = src.split("fn show_yards").nth(1).unwrap().split("fn hide_yard").next().unwrap();
        assert!(show.contains("if restack"), "{show}");
    }

    #[test]
    fn a_toy_on_the_bed_is_drawn_only_on_the_toy_layer() {
        let screen = crate::desk::Screen { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0, scale: 1.0, density: 1.0 };
        let desk = crate::desk::Desk::new(vec![screen]);
        let mut settings = crate::settings::Settings {
            home: Some((420.0, 640.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            playtime: false,
            ..crate::settings::Settings::default()
        };
        let mut fetch = crate::fetch::Fetch::new();
        let mut pet = pitterpat_core::pet::Pet::new(
            pitterpat_core::look::Look::default().species,
            0,
            pitterpat_core::wear::Accessory::None,
            1,
        );
        fetch.tick(&mut settings, &mut pet, (420.0, 640.0), None, false, 0.05, 96.0, Some(&desk));
        let toy = fetch.toy_centre(1);
        fetch.tick(
            &mut settings,
            &mut pet,
            (420.0, 640.0),
            Some((f64::from(toy.0), f64::from(toy.1))),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        for step in 0..6 {
            let x = 420.0 + step as f64 * 8.0;
            fetch.tick(
                &mut settings,
                &mut pet,
                (420.0, 640.0),
                Some((x, 640.0)),
                true,
                0.05,
                96.0,
                Some(&desk),
            );
            let mut home = pitterpat_core::yard::Layer::new(8, 8);
            home.fit(640, 420);
            let bed = pitterpat_core::glam::vec2(220.0, 180.0);
            pitterpat_core::yard::home(&mut home, bed, 96.0, settings.home_style);
            let mut home_again = pitterpat_core::yard::Layer::new(8, 8);
            home_again.fit(640, 420);
            pitterpat_core::yard::home(&mut home_again, bed, 96.0, settings.home_style);
            assert_eq!(home.pixels, home_again.pixels, "the home window drew the toy");
            let mut toys = pitterpat_core::yard::Layer::new(8, 8);
            toys.fit(1920, 1080);
            fetch.draw_toys(&mut toys, &settings, (0.0, 0.0));
            let at = fetch.toy_centre(1);
            let px = toys.pixels[at.1 as usize * 1920 + at.0 as usize];
            assert_ne!(px, 0, "toy missing from the toy layer at {at:?}");
            assert!((at.0 - 420.0).abs() < 80.0 && (at.1 - 640.0).abs() < 40.0, "toy left the bed at {at:?}");
        }
    }

    #[test]
    fn a_size_change_redraws_resting_toys_without_a_click() {
        let screen = crate::desk::Screen { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0, scale: 1.0, density: 1.0 };
        let desk = crate::desk::Desk::new(vec![screen]);
        let mut settings = crate::settings::Settings {
            home: Some((420.0, 640.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            playtime: false,
            ..crate::settings::Settings::default()
        };
        let mut fetch = crate::fetch::Fetch::new();
        let mut pet = pitterpat_core::pet::Pet::new(
            pitterpat_core::look::Look::default().species,
            0,
            pitterpat_core::wear::Accessory::None,
            1,
        );
        let play = crate::play::Play::new(1);
        fetch.tick(&mut settings, &mut pet, (420.0, 640.0), None, false, 0.05, 680.0, Some(&desk));
        let big =
            super::yard_surfaces(&settings, (420.0, 640.0), &[], &play, &fetch, &desk, screen, 680.0, 1.0);
        let before = fetch.toy_centre(1);
        fetch.tick(&mut settings, &mut pet, (420.0, 640.0), None, false, 0.05, 36.0, Some(&desk));
        let small =
            super::yard_surfaces(&settings, (420.0, 640.0), &[], &play, &fetch, &desk, screen, 36.0, 1.0);
        assert_eq!(fetch.toy_centre(1), before, "a resting toy moved when the size changed");
        let big_key = &big.iter().find(|surface| surface.role == "toys").unwrap().key;
        let small_key = &small.iter().find(|surface| surface.role == "toys").unwrap().key;
        assert_ne!(big_key, small_key);
    }

    fn resident_kb() -> usize {
        std::fs::read_to_string("/proc/self/statm")
            .ok()
            .and_then(|text| text.split_whitespace().nth(1)?.parse::<usize>().ok())
            .map(|pages| pages * 4)
            .unwrap_or(0)
    }

    fn open_handles() -> usize {
        std::fs::read_dir("/proc/self/fd").map(|dir| dir.count()).unwrap_or(0)
    }

    #[test]
    fn toy_surfaces_stay_flat_across_sizes_throws_modes_and_a_soak() {
        let screens = [
            crate::desk::Screen { x: 0.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
            crate::desk::Screen { x: 800.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
        ];
        let desk = crate::desk::Desk::new(screens.to_vec());
        let mut settings = crate::settings::Settings {
            home: Some((240.0, 320.0)),
            show_home: true,
            gacha: false,
            toys_out: 7,
            playtime: false,
            roam: crate::settings::MoveMode::Stay,
            ..crate::settings::Settings::default()
        };
        let mut fetch = crate::fetch::Fetch::new();
        let mut pet = pitterpat_core::pet::Pet::new(
            pitterpat_core::look::Look::default().species,
            0,
            pitterpat_core::wear::Accessory::None,
            1,
        );
        let play = crate::play::Play::new(1);
        let sizes = [36.0, 48.0, 64.0, 80.0, 96.0, 128.0, 176.0, 320.0, 352.0, 480.0, 680.0];
        let mut peak_surfaces = 0usize;
        let mut peak_bytes = 0usize;
        fetch.tick(&mut settings, &mut pet, (240.0, 320.0), None, false, 0.05, 96.0, Some(&desk));
        let start_handles = open_handles();
        let start_kb = resident_kb();
        for size in sizes {
            settings.look.size = size as u32;
            fetch.tick(&mut settings, &mut pet, (240.0, 320.0), None, false, 0.05, size, Some(&desk));
            let surfaces = super::yard_surfaces(
                &settings,
                (240.0, 320.0),
                &[],
                &play,
                &fetch,
                &desk,
                screens[0],
                size as f32,
                1.0,
            );
            peak_surfaces = peak_surfaces.max(surfaces.len());
            peak_bytes =
                peak_bytes.max(surfaces.iter().map(|surface| surface.width * surface.height * 4).sum());
            assert!(surfaces.len() <= 3, "size {size} opened {} surfaces", surfaces.len());
            assert!(surfaces.iter().any(|surface| surface.role == "toys" && surface.width == 800));
        }
        let ball = fetch.toy_centre(0);
        for n in 0..24 {
            let on = (f64::from(ball.0), f64::from(ball.1));
            fetch.tick(&mut settings, &mut pet, (240.0, 320.0), Some(on), true, 0.016, 96.0, Some(&desk));
            fetch.tick(
                &mut settings,
                &mut pet,
                (240.0, 320.0),
                Some((on.0 + 20.0 + n as f64, on.1 - 30.0)),
                true,
                0.016,
                96.0,
                Some(&desk),
            );
            fetch.tick(
                &mut settings,
                &mut pet,
                (240.0, 320.0),
                Some((on.0 + 40.0, on.1 - 50.0)),
                false,
                0.016,
                96.0,
                Some(&desk),
            );
        }
        let toy = fetch.toy_centre(1);
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 320.0),
            Some((f64::from(toy.0), f64::from(toy.1))),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 320.0),
            Some((980.0, 300.0)),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 320.0),
            Some((980.0, 300.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        for roam in [
            crate::settings::MoveMode::Follow,
            crate::settings::MoveMode::Stay,
            crate::settings::MoveMode::Focus,
        ] {
            settings.roam = roam;
            fetch.tick(&mut settings, &mut pet, (240.0, 320.0), None, false, 0.05, 96.0, Some(&desk));
        }
        let flying = fetch.toy_centre(0);
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 320.0),
            Some((f64::from(flying.0), f64::from(flying.1))),
            true,
            0.016,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 320.0),
            Some((300.0, 200.0)),
            false,
            0.016,
            96.0,
            Some(&desk),
        );
        settings.look.size = 36;
        fetch.tick(&mut settings, &mut pet, (240.0, 320.0), None, false, 0.016, 36.0, Some(&desk));
        settings.look.size = 680;
        fetch.tick(&mut settings, &mut pet, (240.0, 320.0), None, false, 0.016, 680.0, Some(&desk));
        for _ in 0..1200 {
            fetch.tick(&mut settings, &mut pet, (240.0, 320.0), None, false, 0.05, 680.0, Some(&desk));
            let surfaces = super::yard_surfaces(
                &settings,
                (240.0, 320.0),
                &[],
                &play,
                &fetch,
                &desk,
                screens[0],
                680.0,
                1.0,
            );
            peak_surfaces = peak_surfaces.max(surfaces.len());
            peak_bytes =
                peak_bytes.max(surfaces.iter().map(|surface| surface.width * surface.height * 4).sum());
            assert!(surfaces.len() <= 3, "soak opened {} surfaces", surfaces.len());
        }
        let end_handles = open_handles();
        let end_kb = resident_kb();
        eprintln!(
            "stress surfaces_peak={peak_surfaces} bytes_peak={peak_bytes} handles {start_handles}->{end_handles} rss_kb {start_kb}->{end_kb}"
        );
        assert!(end_handles <= start_handles + 2, "handles grew from {start_handles} to {end_handles}");
        assert!(peak_surfaces <= 3);
    }
}
