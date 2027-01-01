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
    let mut yard_back: Vec<Layer> = Vec::new();
    let mut yard_key = String::new();
    let mut yard_holds: Vec<Option<YardHold>> = Vec::new();
    let mut yard_still: Vec<Layer> = Vec::new();
    let mut yard_still_key: Vec<String> = Vec::new();
    let mut yard_bytes = 0usize;
    let mut bubble_glide = yard::BubbleGlide::default();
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
            report_memory(&canvas, &yard, &yard_back, &yard_still, &bed_lip, yard_bytes, true);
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
                4 => kept.toy_box_at = Some(p),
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
        if clicked && !loot_click {
            pet.note_click(on_pet);
        }
        play.tick(play::Tick {
            settings: &mut kept,
            pet: &mut pet,
            pet_at: at,
            pointer,
            clicked: chest_click,
            elapsed,
            reach,
        });
        fetch.hear_click(clicked);
        fetch.tick(&mut kept, &mut pet, at, pointer, held, elapsed, reach, Some(&desk));
        stage.catch_yard(fetch.catches_pointer(&kept, pointer));
        let felt = Input {
            pointer: toward,
            clicked: clicked && !loot_click,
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
            || kept.toy_box != settings.toy_box
            || kept.toy_box_at != settings.toy_box_at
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

        let mut scale = (reach * screen.density) as f32;
        let mut draw_at = at;
        let home_scale = pitterpat_core::homes::bed_scale_for(scale / screen.density as f32);
        let near_bed = settings
            .shown_home()
            .is_some_and(|home| (home.0 - at.0).hypot(home.1 - at.1) < 56.0 * home_scale as f64);
        if pet.settled_on_bed() && near_bed {
            scale *= pitterpat_core::homes::sleep_fit(settings.home_style);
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
            emote: settings.mood_bubbles.then(|| pet.emote()).flatten(),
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
                pitterpat_core::homes::cover_pet(
                    &mut canvas.pixels,
                    canvas.width,
                    canvas.height,
                    lip,
                    home_scale * screen.density as f32,
                    settings.home_style,
                    &mut bed_lip,
                );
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
            if settings.mood_bubbles
                && let Some(mark) = pet.emote()
            {
                let local =
                    emote_local(&pet, &canvas, screen.density, dpi, pet_px, elapsed, &mut bubble_glide);
                let held = yard::emote_clamp(local, dpi, canvas.width, canvas.height);
                let mut plate = Layer {
                    width: canvas.width,
                    height: canvas.height,
                    pixels: std::mem::take(&mut canvas.pixels),
                };
                yard::emote(&mut plate, held, dpi, mark);
                canvas.pixels = plate.pixels;
            } else {
                bubble_glide.rest();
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
            yard_holds.clear();
            yard_still_key.clear();
            yard.clear();
            yard_back.clear();
            yard_still.clear();
            bubble_glide.rest();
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
                &mut yard_back,
                &mut yard_key,
                &mut yard_holds,
                &mut yard_still,
                &mut yard_still_key,
                &mut bubble_glide,
                &mut yard_bytes,
            )?;
            report_memory(&canvas, &yard, &yard_back, &yard_still, &bed_lip, yard_bytes, false);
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
    emote: Option<char>,
    carrying: bool,
}

impl Picture {
    fn differs(&self, from: &Picture) -> bool {
        self.puffs
            || from.puffs
            || self.emote != from.emote
            || self.carrying
            || from.carrying
            || (self.look, self.outfit, self.scale) != (from.look, from.outfit, from.scale)
            || self.name != from.name
            || (self.left - from.left).abs() + (self.top - from.top).abs() > 0.1
            || self.pose.apart(&from.pose) * self.scale > VISIBLE_PIXELS
    }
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

fn report_memory(
    canvas: &Canvas,
    yard: &[Layer],
    back: &[Layer],
    still: &[Layer],
    lip: &Layer,
    windows: usize,
    force: bool,
) {
    if std::env::var_os("PITTERPAT_STATS").is_none() {
        return;
    }
    static LAST: AtomicU64 = AtomicU64::new(0);
    let yard_len = yard.iter().map(|layer| layer.pixels.len() as u64).sum::<u64>();
    let now = windows as u64 ^ (yard_len << 8) ^ (canvas.pixels.len() as u64);
    if !force && LAST.swap(now, Ordering::Relaxed) == now {
        return;
    }
    eprintln!(
        "pitterpat: pet canvas {} yard {} back {} still {} lip {} yard windows {} beds {} font 0",
        canvas.held_bytes(),
        layers_bytes(yard),
        layers_bytes(back),
        layers_bytes(still),
        layer_bytes(lip),
        windows,
        pitterpat_core::homes::cache_bytes()
    );
}

#[allow(clippy::too_many_arguments)]
fn show_yard(
    stage: &mut dyn Stage,
    settings: &Settings,
    pet: &Pet,
    pet_at: (f64, f64),
    _draw_at: (f64, f64),
    _canvas: &Canvas,
    _density: f64,
    prints: &[(f64, f64, u8, f32, f32)],
    play: &Play,
    fetch: &Fetch,
    dpi: f32,
    pet_px: f32,
    seconds: f32,
    screen: crate::desk::Screen,
    desk: &crate::desk::Desk,
    layers: &mut Vec<Layer>,
    backs: &mut Vec<Layer>,
    yard_key: &mut String,
    yard_holds: &mut Vec<Option<YardHold>>,
    _stills: &mut Vec<Layer>,
    _still_keys: &mut Vec<String>,
    _bubble_glide: &mut yard::BubbleGlide,
    yard_bytes: &mut usize,
) -> Result<(), Failure> {
    let clusters = yard_clusters(settings, pet_at, prints, play, fetch, desk, screen);
    if clusters.is_empty() {
        stage.hide_yard();
        yard_key.clear();
        return Ok(());
    }
    let spots: Vec<(f64, f64)> = clusters.iter().flat_map(|cluster| cluster.spots.iter().copied()).collect();
    let key = yard_mark(settings, pet, pet_at, prints, &spots, dpi, pet_px);
    if key == *yard_key {
        return Ok(());
    }
    *yard_key = key;
    let pad = yard_pad(settings, pet_px, dpi);
    yard_holds.resize(clusters.len(), None);
    layers.resize_with(clusters.len(), || Layer::new(8, 8));
    backs.resize_with(clusters.len(), || Layer::new(8, 8));
    _stills.clear();
    _still_keys.clear();
    let mut views = Vec::new();
    let mut shown = Vec::new();
    *yard_bytes = 0;
    for (index, cluster) in clusters.iter().enumerate() {
        let pane = cluster.screen;
        let here = &cluster.spots;
        let (left, top, width, height) =
            stick_yard(&mut yard_holds[index], clip_yard(yard_layout(here, pad), pane), pane, here, seconds);
        let back = &mut backs[index];
        back.fit(width, height);
        if back.pixels.capacity() > width.saturating_mul(height).saturating_mul(2) {
            back.pixels.shrink_to_fit();
        }
        back.clear();
        let at = |p: (f64, f64)| vec2((p.0 - left) as f32, (p.1 - top) as f32);
        if cluster.home {
            if let Some(home) =
                settings.shown_home().filter(|p| overlay_on_pane(*p, left, top, width, height))
            {
                let home_scale = pitterpat_core::homes::bed_scale_for(pet_px) * dpi;
                yard::home(back, at(home), home_scale, settings.home_style);
            }
            if let Some(food) =
                settings.shown_food().filter(|p| overlay_on_pane(*p, left, top, width, height))
            {
                yard::bowl_look(
                    back,
                    at(food),
                    dpi,
                    settings.food_fill,
                    false,
                    settings.bowl_skin,
                    settings.bowl_colour,
                );
            }
            if let Some(water) =
                settings.shown_water().filter(|p| overlay_on_pane(*p, left, top, width, height))
            {
                yard::bowl_look(
                    back,
                    at(water),
                    dpi,
                    settings.water_fill,
                    true,
                    settings.bowl_skin,
                    settings.bowl_colour,
                );
            }
            YARD_FULL_REDRAWS.fetch_add(1, Ordering::Relaxed);
        }
        for (i, print) in prints.iter().enumerate() {
            if !overlay_near_pane((print.0, print.1), left, top, width, height, 24.0) {
                continue;
            }
            let fade =
                (1.0 - print.4 / PRINT_LIFE).clamp(0.0, 1.0) * (i + 1) as f32 / prints.len().max(1) as f32;
            yard::track_turned(
                back,
                at((print.0, print.1)),
                dpi * (pet_px / 96.0).max(0.45),
                fade,
                print.2,
                settings.print_ink,
                print.3,
            );
        }
        play.draw(back, settings, pet_at, (left, top));
        fetch.draw(back, settings, (left, top));
        if settings.see_through > 0.0 {
            see_through(&mut back.pixels, settings.see_through);
        }
        YARD_REDRAWS.fetch_add(1, Ordering::Relaxed);
        *yard_bytes += back.pixels.len() * 4;
        std::mem::swap(&mut layers[index], back);
        if layers[index].pixels.capacity() > layers[index].pixels.len().saturating_mul(2) {
            layers[index].pixels.shrink_to_fit();
        }
        shown.push((index, left as i32, top as i32));
    }
    for (index, left, top) in shown {
        let layer = &layers[index];
        views.push(YardView { pixels: &layer.pixels, width: layer.width, height: layer.height, left, top });
    }
    if views.is_empty() {
        stage.hide_yard();
        yard_key.clear();
        return Ok(());
    }
    stage.show_yards(&views)?;
    Ok(())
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

const YARD_STEP: usize = 256;
const YARD_SHRINK: f32 = 3.0;

#[derive(Clone, Copy, Debug)]
struct YardHold {
    left: f64,
    top: f64,
    width: usize,
    height: usize,
    idle: f32,
}

impl YardHold {
    fn rect(self) -> (f64, f64, usize, usize) {
        (self.left, self.top, self.width, self.height)
    }
}

fn overlay_on_pane(spot: (f64, f64), left: f64, top: f64, width: usize, height: usize) -> bool {
    overlay_near_pane(spot, left, top, width, height, 0.0)
}

fn overlay_near_pane(spot: (f64, f64), left: f64, top: f64, width: usize, height: usize, pad: f64) -> bool {
    spot.0 >= left - pad
        && spot.1 >= top - pad
        && spot.0 < left + width as f64 + pad
        && spot.1 < top + height as f64 + pad
}

fn pane_holds(hold: YardHold, layout: (f64, f64, usize, usize)) -> bool {
    let (left, top, width, height) = layout;
    left >= hold.left
        && top >= hold.top
        && left + width as f64 <= hold.left + hold.width as f64
        && top + height as f64 <= hold.top + hold.height as f64
}

fn snap_pane(n: usize) -> usize {
    n.div_ceil(YARD_STEP).saturating_mul(YARD_STEP).max(YARD_STEP)
}

fn bucket_pane(layout: (f64, f64, usize, usize), screen: crate::desk::Screen) -> (f64, f64, usize, usize) {
    let (mut left, mut top, width, height) = layout;
    let screen_w = screen.w.ceil().max(8.0) as usize;
    let screen_h = screen.h.ceil().max(8.0) as usize;
    let width = snap_pane(width).min(screen_w);
    let height = snap_pane(height).min(screen_h);
    if left + width as f64 > screen.x + screen.w {
        left = screen.x + screen.w - width as f64;
    }
    if top + height as f64 > screen.y + screen.h {
        top = screen.y + screen.h - height as f64;
    }
    clip_yard((left.max(screen.x), top.max(screen.y), width, height), screen)
}

fn union_pane(a: (f64, f64, usize, usize), b: (f64, f64, usize, usize)) -> (f64, f64, usize, usize) {
    let left = a.0.min(b.0);
    let top = a.1.min(b.1);
    let right = (a.0 + a.2 as f64).max(b.0 + b.2 as f64);
    let bottom = (a.1 + a.3 as f64).max(b.1 + b.3 as f64);
    (left, top, (right - left).ceil().max(8.0) as usize, (bottom - top).ceil().max(8.0) as usize)
}

fn stick_yard(
    held: &mut Option<YardHold>,
    layout: (f64, f64, usize, usize),
    screen: crate::desk::Screen,
    _spots: &[(f64, f64)],
    seconds: f32,
) -> (f64, f64, usize, usize) {
    let (left, top, width, height) = layout;
    if let Some(hold) = held.as_mut()
        && pane_holds(*hold, layout)
    {
        hold.idle += seconds.max(0.0);
        let tight = bucket_pane(layout, screen);
        if hold.idle >= YARD_SHRINK
            && (hold.width > tight.2 || hold.height > tight.3 || hold.left != tight.0 || hold.top != tight.1)
        {
            *hold = YardHold { left: tight.0, top: tight.1, width: tight.2, height: tight.3, idle: 0.0 };
            return tight;
        }
        return hold.rect();
    }
    let slack = 48.0;
    let next_left = (left - slack).floor();
    let next_top = (top - slack).floor();
    let next_w = width + (slack * 2.0) as usize;
    let next_h = height + (slack * 2.0) as usize;
    let grown = if let Some(hold) = *held {
        union_pane(hold.rect(), (next_left, next_top, next_w, next_h))
    } else {
        (next_left, next_top, next_w, next_h)
    };
    let clipped = bucket_pane(clip_yard(grown, screen), screen);
    *held =
        Some(YardHold { left: clipped.0, top: clipped.1, width: clipped.2, height: clipped.3, idle: 0.0 });
    clipped
}

#[allow(clippy::too_many_arguments)]
fn emote_spot(
    pet: &Pet,
    canvas: &Canvas,
    draw_at: (f64, f64),
    density: f64,
    dpi: f32,
    pet_px: f32,
    seconds: f32,
    glide: &mut yard::BubbleGlide,
) -> (f64, f64) {
    let pose = pet.pose();
    let blueprint = &pet.model.blueprint;
    let bones = pose.bones(blueprint);
    let unit = pet_px * dpi;
    let head = canvas.anchor
        + ground_to_screen(bones[pitterpat_core::anatomy::HEAD].transform_point3(blueprint.head_centre))
            * unit;
    let neck_at = blueprint.head_centre - pitterpat_core::glam::Vec3::Z * blueprint.head_radius.z;
    let neck = canvas.anchor
        + ground_to_screen(bones[pitterpat_core::anatomy::HEAD].transform_point3(neck_at)) * unit;
    let ears = [pitterpat_core::anatomy::EAR_L, pitterpat_core::anatomy::EAR_R]
        .map(|bone| canvas.anchor + ground_to_screen(bones[bone].transform_point3(blueprint.ear)) * unit);
    let tail: Vec<_> =
        pose.rope.iter().map(|point| canvas.anchor + ground_to_screen(*point) * unit).collect();
    let face = pose.rotation * pitterpat_core::glam::Vec3::X;
    let behind = if face.x >= 0.0 { -1.0 } else { 1.0 };
    let reach = blueprint.head_radius.x.max(blueprint.head_radius.y) * unit * 1.7;
    let tall = blueprint.head_radius.z * unit * 3.4;
    let bubble = dpi * density as f32;
    let marked = yard::head_mark(
        &canvas.pixels,
        canvas.width,
        canvas.height,
        &yard::HeadFrame { head, neck_y: neck.y, ears, tail: &tail, reach, tall, behind },
    );
    let (rear, crown, bounds) = match marked {
        Some((tip, bounds)) => {
            let (rear, crown) = yard::bubble_mark(tip, head, behind);
            (rear, crown, Some(bounds))
        }
        None => (blueprint.head_radius.x.max(blueprint.head_radius.y) * unit, head.y - tall * 0.35, None),
    };
    let placed =
        glide.place(yard::BubbleMark { head, rear, crown, behind, tall, scale: bubble, bounds }, seconds);
    let origin_x = draw_at.0 - f64::from(canvas.anchor.x) / density;
    let origin_y = draw_at.1 - f64::from(canvas.anchor.y) / density;
    (origin_x + f64::from(placed.x) / density, origin_y + f64::from(placed.y) / density)
}

fn emote_local(
    pet: &Pet,
    canvas: &Canvas,
    density: f64,
    dpi: f32,
    pet_px: f32,
    seconds: f32,
    glide: &mut yard::BubbleGlide,
) -> Vec2 {
    let screen = emote_spot(pet, canvas, (0.0, 0.0), density, dpi, pet_px, seconds, glide);
    vec2(
        (screen.0 * density + f64::from(canvas.anchor.x)) as f32,
        (screen.1 * density + f64::from(canvas.anchor.y)) as f32,
    )
}

struct YardCluster {
    screen: crate::desk::Screen,
    spots: Vec<(f64, f64)>,
    home: bool,
}

fn screen_of(desk: &crate::desk::Desk, fallback: crate::desk::Screen, at: (f64, f64)) -> crate::desk::Screen {
    desk.at(at.0, at.1).map(|i| desk.screens[i]).unwrap_or(fallback)
}

fn yard_clusters(
    settings: &Settings,
    pet_at: (f64, f64),
    prints: &[(f64, f64, u8, f32, f32)],
    play: &Play,
    fetch: &Fetch,
    desk: &crate::desk::Desk,
    fallback: crate::desk::Screen,
) -> Vec<YardCluster> {
    let mut clusters = Vec::new();
    let mut home_spots = Vec::new();
    home_spots.extend(settings.shown_home());
    home_spots.extend(settings.shown_food());
    home_spots.extend(settings.shown_water());
    home_spots.extend(play.spots(settings, pet_at));
    if settings.toy_box
        && let Some(chest) = settings.toy_box_at.or(settings.shown_home())
    {
        home_spots.push(chest);
    }
    let screens = if desk.screens.is_empty() { vec![fallback] } else { desk.screens.clone() };
    for screen in screens {
        let spots: Vec<_> = home_spots.iter().copied().filter(|p| screen.contains(p.0, p.1)).collect();
        if !spots.is_empty() {
            clusters.push(YardCluster { screen, spots, home: true });
        }
    }
    for spot in fetch.toy_spots(settings) {
        let screen = screen_of(desk, fallback, spot);
        if let Some(cluster) = clusters.iter_mut().find(|cluster| {
            !cluster.home
                && cluster.screen.x == screen.x
                && cluster.spots.iter().any(|held| (held.0 - spot.0).hypot(held.1 - spot.1) < 80.0)
        }) {
            cluster.spots.push(spot);
        } else if !clusters.iter().any(|cluster| {
            cluster.home
                && cluster.screen.x == screen.x
                && cluster.spots.iter().any(|held| (held.0 - spot.0).hypot(held.1 - spot.1) < 220.0)
        }) {
            clusters.push(YardCluster { screen, spots: vec![spot], home: false });
        } else if let Some(cluster) =
            clusters.iter_mut().find(|cluster| cluster.home && cluster.screen.x == screen.x)
        {
            cluster.spots.push(spot);
        }
    }
    for print in prints {
        let spot = (print.0, print.1);
        let screen = screen_of(desk, fallback, spot);
        clusters.push(YardCluster { screen, spots: vec![spot], home: false });
    }
    clusters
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

#[allow(clippy::too_many_arguments)]
fn yard_mark(
    settings: &Settings,
    pet: &Pet,
    pet_at: (f64, f64),
    prints: &[(f64, f64, u8, f32, f32)],
    spots: &[(f64, f64)],
    dpi: f32,
    pet_px: f32,
) -> String {
    let fade = prints.iter().map(|p| (p.4 * 4.0) as i32).sum::<i32>();
    let pet_px_at = (pet_at.0.round() as i32, pet_at.1.round() as i32);
    let spot_px: Vec<(i32, i32)> = spots.iter().map(|p| (p.0.round() as i32, p.1.round() as i32)).collect();
    format!(
        "{pet_px_at:?}|{spot_px:?}|{fade}|{}|{}|{}|{}|{:?}|{dpi}|{pet_px}|{}|{}|{}|{}",
        settings.name,
        settings.home_style,
        settings.see_through,
        settings.print_ink,
        pet.emote(),
        settings.food_fill,
        settings.water_fill,
        settings.outfit.border,
        settings.mood_bubbles
    )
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
        assert!(frame.contains("yard::emote"), "{frame}");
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
    fn a_mood_bubble_stays_clear_of_the_pet_at_every_size_and_mood() {
        use pitterpat_core::animals::Species;
        use pitterpat_core::moves::Mood;
        use pitterpat_core::pet::{Input, Pet};
        use pitterpat_core::raster::Canvas;
        use pitterpat_core::wardrobe::Outfit;
        use pitterpat_core::wear::Accessory;
        let sizes = [36.0, 96.0, 320.0, 680.0];
        let moods = [Mood::Idle, Mood::Nap, Mood::Scratch, Mood::Yawn, Mood::Leap];
        for hat in [0, 12] {
            for mood in moods {
                for size in sizes {
                    for turn in [0.0, std::f32::consts::PI] {
                        let mut pet = Pet::new(Species::MaineCoon, 0, Accessory::None, 1);
                        pet.outfit = Outfit { hat, ..Outfit::NONE };
                        pet.dress(0, Accessory::None);
                        pet.start(mood);
                        for _ in 0..24 {
                            pet.update(1.0 / 60.0, Input::default());
                        }
                        let mut pose = pet.pose();
                        if turn != 0.0 {
                            pose = pose.turned(
                                &pet.model.blueprint,
                                pitterpat_core::glam::Quat::from_rotation_z(turn),
                            );
                        }
                        let mut canvas = Canvas::default();
                        canvas.draw(
                            &pet.model,
                            &pose,
                            &pitterpat_core::raster::Shot {
                                scale: size,
                                outline: pitterpat_core::raster::Outline::Sticker,
                                shadow: true,
                                fine: size < 280.0,
                            },
                        );
                        let blueprint = &pet.model.blueprint;
                        let bones = pose.bones(blueprint);
                        let head = canvas.anchor
                            + pitterpat_core::raster::ground_to_screen(
                                bones[pitterpat_core::anatomy::HEAD].transform_point3(blueprint.head_centre),
                            ) * size;
                        let neck_at =
                            blueprint.head_centre - pitterpat_core::glam::Vec3::Z * blueprint.head_radius.z;
                        let neck = canvas.anchor
                            + pitterpat_core::raster::ground_to_screen(
                                bones[pitterpat_core::anatomy::HEAD].transform_point3(neck_at),
                            ) * size;
                        let ears =
                            [pitterpat_core::anatomy::EAR_L, pitterpat_core::anatomy::EAR_R].map(|bone| {
                                canvas.anchor
                                    + pitterpat_core::raster::ground_to_screen(
                                        bones[bone].transform_point3(blueprint.ear),
                                    ) * size
                            });
                        let tail: Vec<_> = pose
                            .rope
                            .iter()
                            .map(|point| {
                                canvas.anchor + pitterpat_core::raster::ground_to_screen(*point) * size
                            })
                            .collect();
                        let face = pose.rotation * pitterpat_core::glam::Vec3::X;
                        let behind = if face.x >= 0.0 { -1.0 } else { 1.0 };
                        let reach = blueprint.head_radius.x.max(blueprint.head_radius.y) * size * 1.7;
                        let tall = blueprint.head_radius.z * size * 3.4;
                        let (tip, bounds) = pitterpat_core::yard::head_mark(
                            &canvas.pixels,
                            canvas.width,
                            canvas.height,
                            &pitterpat_core::yard::HeadFrame {
                                head,
                                neck_y: neck.y,
                                ears,
                                tail: &tail,
                                reach,
                                tall,
                                behind,
                            },
                        )
                        .expect("head");
                        let (rear, crown) = pitterpat_core::yard::bubble_mark(tip, head, behind);
                        let mut glide = pitterpat_core::yard::BubbleGlide::default();
                        let bubble = glide.place(
                            pitterpat_core::yard::BubbleMark {
                                head,
                                rear,
                                crown,
                                behind,
                                tall,
                                scale: 1.0,
                                bounds: Some(bounds),
                            },
                            1.0 / 60.0,
                        );
                        let radius = pitterpat_core::yard::emote_radius(1.0);
                        assert!(
                            !pitterpat_core::yard::emote_hits(bubble, bounds, 1.0),
                            "hat {hat} {mood:?} size {size} turn {turn}: {bubble:?} hits {bounds:?}"
                        );
                        let rear_edge = if behind >= 0.0 { bounds[2] } else { bounds[0] };
                        assert!(
                            (bubble.x - rear_edge).abs() < radius * 4.0 + size * 0.08,
                            "hat {hat} {mood:?} size {size}: bubble {bubble:?} drifted from rear edge {rear_edge} of {bounds:?}"
                        );
                        assert!(
                            bubble.distance(head) < reach * 1.6 + radius * 4.0,
                            "hat {hat} {mood:?} size {size}: bubble {bubble:?} left the head {head:?}"
                        );
                    }
                }
            }
        }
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
    fn a_yard_keeps_its_buffer_while_the_pet_steps_and_stays_on_a_small_screen() {
        let screen = crate::desk::Screen { x: 0.0, y: 0.0, w: 1280.0, h: 720.0, scale: 1.0, density: 1.0 };
        let mut held = None;
        let first = super::stick_yard(&mut held, (100.0, 80.0, 220, 180), screen, &[(140.0, 120.0)], 0.016);
        let stepped = super::stick_yard(&mut held, (108.0, 84.0, 220, 180), screen, &[(148.0, 124.0)], 0.016);
        assert_eq!(first, stepped);
        let huge =
            super::stick_yard(&mut held, (-400.0, -300.0, 2100, 1600), screen, &[(200.0, 200.0)], 0.016);
        assert_eq!(huge, (0.0, 0.0, 1280, 720));
        let held_small =
            super::stick_yard(&mut held, (100.0, 80.0, 220, 180), screen, &[(140.0, 120.0)], 0.016);
        assert_eq!(held_small, huge, "pane shrank before it had been idle");
        let mut waited = 0.0;
        let mut shrunk = held_small;
        while waited < super::YARD_SHRINK + 0.1 {
            shrunk = super::stick_yard(&mut held, (100.0, 80.0, 220, 180), screen, &[(140.0, 120.0)], 1.0);
            waited += 1.0;
        }
        assert!(shrunk.2 < 500 && shrunk.3 < 400, "{shrunk:?}");
        assert_eq!(shrunk.2 % super::YARD_STEP, 0);
        assert_eq!(shrunk.3 % super::YARD_STEP, 0);
    }

    #[test]
    fn a_mood_bubble_is_not_clamped_onto_a_neighbouring_pane() {
        let left = (-527.0, 258.0, 527, 822);
        let primary = (830.0, 475.0, 1090, 605);
        let bubble = (960.0, 500.0);
        let pet = (940.0, 620.0);
        assert!(!super::overlay_on_pane(bubble, left.0, left.1, left.2, left.3));
        assert!(super::overlay_on_pane(bubble, primary.0, primary.1, primary.2, primary.3));
        assert!(!super::overlay_on_pane(pet, left.0, left.1, left.2, left.3));
        assert!(super::overlay_on_pane(pet, primary.0, primary.1, primary.2, primary.3));
        let local = pitterpat_core::glam::vec2((bubble.0 - left.0) as f32, (bubble.1 - left.1) as f32);
        let clamped = pitterpat_core::yard::emote_clamp(local, 1.0, left.2, left.3);
        assert!(
            clamped.x > left.2 as f32 - 20.0,
            "the old clamp would pin the bubble to the left pane seam at {clamped}"
        );
        assert!(super::overlay_near_pane((-10.0, 500.0), left.0, left.1, left.2, left.3, 0.0));
        assert!(!super::overlay_on_pane((960.0, 656.0), left.0, left.1, left.2, left.3));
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
            toy_box: true,
            toy_box_at: Some((180.0, 760.0)),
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
        let clusters = super::yard_clusters(&settings, (240.0, 720.0), &[], &play, &fetch, &desk, screen);
        assert!(clusters.len() >= 2, "home and toy shared one pane: {}", clusters.len());
        for cluster in &clusters {
            let laid = super::clip_yard(super::yard_layout(&cluster.spots, 160.0), cluster.screen);
            assert!(laid.2 < 900 && laid.3 < 700, "{laid:?}");
        }
    }
}
