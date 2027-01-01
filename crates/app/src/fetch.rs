use crate::desk::Desk;
use crate::settings::Settings;
use pitterpat_core::loot;
use pitterpat_core::moves::Mood;
use pitterpat_core::pet::Pet;
use pitterpat_core::yard::Layer;

const GRAB: f32 = 28.0;
const BOX: f32 = 36.0;
const REACH: f64 = 42.0;
const FETCH_LIMIT: f32 = 22.0;
const SLOW: f64 = 18.0;

#[derive(Clone, Debug)]
pub struct Fetch {
    ball: Option<(f64, f64)>,
    vel: (f64, f64),
    toys: [pitterpat_core::toys::Body; pitterpat_core::toys::COUNT],
    live: u16,
    held: bool,
    last: Option<(f64, f64)>,
    from: Option<(f64, f64)>,
    age: f32,
    carrying: bool,
    stored: bool,
    dpi: f32,
    pet_px: f32,
    press_from: Option<(f64, f64)>,
}

impl Fetch {
    pub fn new() -> Fetch {
        Fetch {
            ball: None,
            vel: (0.0, 0.0),
            toys: [pitterpat_core::toys::Body::spawn(1, pitterpat_core::glam::Vec2::ZERO);
                pitterpat_core::toys::COUNT],
            live: 0,
            held: false,
            last: None,
            from: None,
            age: 0.0,
            carrying: false,
            stored: true,
            dpi: 1.0,
            pet_px: 96.0,
            press_from: None,
        }
    }

    pub fn set_dpi(&mut self, dpi: f32) {
        self.dpi = if dpi.is_finite() && dpi > 0.0 { dpi.clamp(0.5, 8.0) } else { 1.0 };
    }

    #[cfg(test)]
    pub fn busy(&self) -> bool {
        !self.stored || self.held || self.carrying
    }

    pub fn blocks_click(&self, settings: &Settings, pointer: Option<(f64, f64)>) -> bool {
        if !settings.toy_box || settings.paused {
            return false;
        }
        let Some(p) = pointer else {
            return false;
        };
        self.ball_at(settings).is_some_and(|ball| loot::near(ball, p, GRAB * self.dpi))
            || box_at(settings, self.dpi).is_some_and(|at| loot::near(at, p, BOX * self.dpi))
    }

    pub fn spots(&self, settings: &Settings, pet_at: (f64, f64)) -> Vec<(f64, f64)> {
        if !settings.toy_box || settings.paused {
            return Vec::new();
        }
        let mut spots = Vec::new();
        if let Some(at) = box_at(settings, self.dpi).or(settings.shown_home()) {
            let side = 30.0 * f64::from(self.dpi);
            spots.push(at);
            spots.push((at.0 - side, at.1));
            spots.push((at.0 + side, at.1));
        }
        if let Some(ball) = self.ball_at(settings) {
            spots.push(ball);
        }
        for i in 0..pitterpat_core::toys::COUNT {
            if self.live & (1 << i) != 0 {
                let at = self.toys[i].centre();
                let reach = f64::from(self.toys[i].radius(self.toy_scale(settings)) + 10.0);
                spots.push((f64::from(at.x), f64::from(at.y)));
                spots.push((f64::from(at.x) - reach, f64::from(at.y) - reach));
                spots.push((f64::from(at.x) + reach, f64::from(at.y) + reach));
            }
        }
        let _ = pet_at;
        spots
    }

    pub fn draw(&self, layer: &mut Layer, settings: &Settings, origin: (f64, f64)) {
        if !settings.toy_box || settings.paused {
            return;
        }
        let Some(at) = box_at(settings, self.dpi).or(settings.shown_home()) else {
            return;
        };
        let local =
            |p: (f64, f64)| pitterpat_core::glam::vec2((p.0 - origin.0) as f32, (p.1 - origin.1) as f32);
        pitterpat_core::toybox::paint(
            layer,
            local(at),
            self.dpi,
            settings.toy_box_style,
            settings.toy_box_colour,
        );
        if self.stored && !self.held {
            pitterpat_core::toys::Body::spawn(
                1,
                local(at) + pitterpat_core::glam::vec2(0.0, -10.0 * self.dpi),
            )
            .paint(layer, self.toy_scale(settings) * 0.85);
        }
        for i in 0..pitterpat_core::toys::COUNT {
            if self.live & (1 << i) != 0 {
                let mut shown = self.toys[i];
                let centre = shown.centre();
                let shift = local((f64::from(centre.x), f64::from(centre.y))) - centre;
                for blob in &mut shown.blobs {
                    *blob += shift;
                }
                shown.paint(layer, self.toy_scale(settings));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        settings: &mut Settings,
        pet: &mut Pet,
        pet_at: (f64, f64),
        pointer: Option<(f64, f64)>,
        held: bool,
        elapsed: f32,
        reach: f64,
        desk: Option<&Desk>,
    ) {
        if !settings.toy_box || settings.paused || pet.hidden() {
            self.held = false;
            self.carrying = false;
            if !self.stored {
                self.store(settings);
            }
            pet.go_for(None);
            return;
        }
        if settings.toy_box_at.is_none() {
            settings.toy_box_at = box_at(settings, self.dpi)
                .or(settings.shown_home())
                .or(Some((pet_at.0 - 80.0, pet_at.1 + 40.0)));
        }
        let dt = elapsed.max(0.0) as f64;
        self.pet_px = if reach.is_finite() && reach > 1.0 { reach as f32 } else { 96.0 };
        self.sync_toys(settings);
        self.settle_toys(settings, pet_at, desk, dt as f32);
        if held && let Some(p) = pointer {
            let on_box = box_at(settings, self.dpi).is_some_and(|at| loot::near(at, p, BOX * self.dpi * 1.8));
            if on_box && self.press_from.is_none() {
                self.press_from = Some(p);
            }
            let dragged = !on_box
                || self
                    .press_from
                    .is_none_or(|start| (start.0 - p.0).hypot(start.1 - p.1) >= 10.0 * f64::from(self.dpi));
            let grab_at = self.press_from.unwrap_or(p);
            if !self.held
                && dragged
                && self.ball_at(settings).is_some_and(|ball| loot::near(ball, grab_at, GRAB * self.dpi))
            {
                self.held = true;
                self.stored = false;
                self.carrying = false;
                self.ball = Some(p);
                self.vel = (0.0, 0.0);
                self.from = Some(p);
                self.age = 0.0;
            }
            if self.held {
                if let Some(prev) = self.last {
                    self.vel = ((p.0 - prev.0) / dt.max(0.008), (p.1 - prev.1) / dt.max(0.008));
                }
                self.ball = Some(p);
                self.live |= 1;
                self.toys[0] =
                    pitterpat_core::toys::Body::spawn(1, pitterpat_core::glam::vec2(p.0 as f32, p.1 as f32));
            }
        } else {
            self.press_from = None;
        }
        if !held && self.held {
            self.held = false;
            self.age = 0.0;
            let speed = self.vel.0.hypot(self.vel.1);
            if speed < 40.0 {
                self.vel = (0.0, 0.0);
            } else {
                let cap = 900.0;
                if speed > cap {
                    self.vel = (self.vel.0 * cap / speed, self.vel.1 * cap / speed);
                }
            }
        }
        self.last = pointer;
        let toy_scale = self.toy_scale(settings);
        if !self.held
            && !self.stored
            && !self.carrying
            && let Some(ball) = self.ball.as_mut()
        {
            if self.live & 1 == 0 {
                self.live |= 1;
                self.toys[0] = pitterpat_core::toys::Body::spawn(
                    1,
                    pitterpat_core::glam::vec2(ball.0 as f32, ball.1 as f32),
                );
            }
            self.toys[0].vel[0] = pitterpat_core::glam::vec2(self.vel.0 as f32, self.vel.1 as f32);
            let floor = desk
                .and_then(|desk| desk.at(ball.0, ball.1).map(|i| desk.screens[i]))
                .map(|screen| (screen.y + screen.h - 8.0) as f32)
                .unwrap_or(pet_at.1 as f32);
            self.toys[0].step(dt as f32, floor, toy_scale);
            if let Some(desk) = desk
                && let Some(bounds) = desk_bounds(desk)
            {
                self.toys[0].keep_in(bounds.0, bounds.1, bounds.2, bounds.3, toy_scale);
            }
            let at = self.toys[0].centre();
            *ball = (f64::from(at.x), f64::from(at.y));
            self.vel = (f64::from(self.toys[0].vel[0].x), f64::from(self.toys[0].vel[0].y));
        }
        if let (Some(p), Some(prev)) = (pointer, self.last)
            && !held
        {
            let flick = ((p.0 - prev.0) / dt.max(0.008), (p.1 - prev.1) / dt.max(0.008));
            if flick.0.hypot(flick.1) > 80.0 {
                for i in 0..pitterpat_core::toys::COUNT {
                    if self.live & (1 << i) != 0 {
                        self.toys[i].shove(
                            pitterpat_core::glam::vec2(p.0 as f32, p.1 as f32),
                            pitterpat_core::glam::vec2(flick.0 as f32, flick.1 as f32),
                            toy_scale,
                        );
                    }
                }
            }
        }
        if self.held || self.stored {
            return;
        }
        let Some(ball) = self.ball else {
            return;
        };
        if box_at(settings, self.dpi).is_some_and(|at| loot::near(ball, at, BOX * self.dpi))
            && self.vel.0.hypot(self.vel.1) < SLOW
        {
            self.store(settings);
            pet.go_for(None);
            return;
        }
        let still = self.vel.0.hypot(self.vel.1) < SLOW;
        if !still && !self.carrying {
            return;
        }
        self.age += elapsed.max(0.0);
        if self.age > FETCH_LIMIT {
            self.store(settings);
            pet.go_for(None);
            return;
        }
        if pet.occupied() {
            return;
        }
        if pet.mood() == Some(Mood::Nap) {
            pet.start(Mood::Wake);
        }
        if !self.carrying {
            if loot::near(pet_at, ball, REACH as f32 * self.dpi) {
                self.carrying = true;
            } else {
                pet.go_for(Some(ground(ball, pet_at, reach)));
                return;
            }
        }
        self.ball = Some((pet_at.0 + 10.0 * f64::from(self.dpi), pet_at.1 + 8.0 * f64::from(self.dpi)));
        let drop = self.drop_spot(settings);
        if loot::near(pet_at, drop, REACH as f32 * self.dpi) {
            self.carrying = false;
            self.ball = Some(drop);
            self.vel = (0.0, 0.0);
            pet.go_for(None);
            if box_at(settings, self.dpi).is_some_and(|at| loot::near(drop, at, BOX * self.dpi)) {
                self.store(settings);
            }
        } else {
            pet.go_for(Some(ground(drop, pet_at, reach)));
        }
    }

    fn ball_at(&self, settings: &Settings) -> Option<(f64, f64)> {
        if self.stored && !self.held {
            box_at(settings, self.dpi).map(|at| (at.0, at.1 - 10.0 * f64::from(self.dpi)))
        } else {
            self.ball
        }
    }

    fn drop_spot(&self, settings: &Settings) -> (f64, f64) {
        if let Some(from) = self.from {
            from
        } else if let Some(at) = box_at(settings, self.dpi) {
            (at.0 + 28.0 * f64::from(self.dpi), at.1 + 8.0 * f64::from(self.dpi))
        } else {
            self.ball.unwrap_or((0.0, 0.0))
        }
    }

    fn sync_toys(&mut self, settings: &Settings) {
        let pet = settings.look.species.id();
        let mut want = 0u16;
        for kind in 1..=pitterpat_core::toys::COUNT as u8 {
            let owned = !settings.gacha || settings.hoard.owns_toy(pet, kind);
            if owned && settings.toys_out & (1 << (kind - 1)) != 0 {
                want |= 1 << (kind - 1);
            }
        }
        if want == 0 {
            want = 1;
        }
        let home = box_at(settings, self.dpi).unwrap_or((0.0, 0.0));
        for i in 0..pitterpat_core::toys::COUNT {
            let bit = 1 << i;
            if want & bit != 0 && self.live & bit == 0 {
                let at =
                    pitterpat_core::glam::vec2((home.0 + 18.0 * i as f64) as f32, (home.1 - 12.0) as f32);
                self.toys[i] = pitterpat_core::toys::Body::spawn(i as u8 + 1, at);
                self.live |= bit;
            } else if want & bit == 0 {
                self.live &= !bit;
            }
        }
    }

    fn toy_scale(&self, settings: &Settings) -> f32 {
        self.dpi * settings.toy_size.max(0.8) * (self.pet_px / 96.0).clamp(0.45, 7.5)
    }

    fn settle_toys(&mut self, settings: &Settings, pet_at: (f64, f64), desk: Option<&Desk>, dt: f32) {
        let scale = self.toy_scale(settings);
        let floor = desk
            .and_then(|desk| desk.at(pet_at.0, pet_at.1).map(|i| desk.screens[i]))
            .map(|screen| (screen.y + screen.h - 8.0) as f32)
            .unwrap_or(pet_at.1 as f32 + 40.0);
        let bounds = desk.and_then(desk_bounds);
        for i in 0..pitterpat_core::toys::COUNT {
            if self.live & (1 << i) == 0 || (i == 0 && (!self.stored || self.held)) {
                continue;
            }
            self.toys[i].step(dt, floor, scale);
            if let Some(bounds) = bounds {
                self.toys[i].keep_in(bounds.0, bounds.1, bounds.2, bounds.3, scale);
            }
        }
    }

    fn store(&mut self, settings: &Settings) {
        self.stored = true;
        self.held = false;
        self.carrying = false;
        self.vel = (0.0, 0.0);
        self.age = 0.0;
        self.ball = box_at(settings, self.dpi).map(|at| (at.0, at.1 - 10.0 * f64::from(self.dpi)));
    }
}

pub fn box_at(settings: &Settings, dpi: f32) -> Option<(f64, f64)> {
    settings.toy_box_at.or_else(|| {
        settings.shown_home().map(|home| (home.0 - 156.0 * f64::from(dpi), home.1 + 52.0 * f64::from(dpi)))
    })
}

fn desk_bounds(desk: &Desk) -> Option<(f32, f32, f32, f32)> {
    let first = desk.screens.first()?;
    let mut left = first.x;
    let mut top = first.y;
    let mut right = first.x + first.w;
    let mut bottom = first.y + first.h;
    for screen in &desk.screens {
        left = left.min(screen.x);
        top = top.min(screen.y);
        right = right.max(screen.x + screen.w);
        bottom = bottom.max(screen.y + screen.h);
    }
    Some((left as f32, top as f32, right as f32, bottom as f32))
}

fn ground(spot: (f64, f64), pet_at: (f64, f64), reach: f64) -> pitterpat_core::glam::Vec2 {
    pitterpat_core::raster::screen_to_ground(pitterpat_core::glam::vec2(
        ((spot.0 - pet_at.0) / reach) as f32,
        ((spot.1 - pet_at.1) / reach) as f32,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::look::Look;

    fn pet() -> Pet {
        Pet::new(Look::default().species, 0, pitterpat_core::wear::Accessory::None, 1)
    }

    #[test]
    fn a_thrown_ball_is_fetched_and_brought_back() {
        let mut settings = Settings {
            home: Some((200.0, 200.0)),
            toy_box: true,
            toy_box_at: Some((120.0, 220.0)),
            roam: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((120.0, 210.0)), true, 0.05, 96.0, None);
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((180.0, 160.0)), true, 0.05, 96.0, None);
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((260.0, 140.0)), false, 0.05, 96.0, None);
        assert!(fetch.busy());
        for _ in 0..240 {
            let ball = fetch.ball.unwrap_or((260.0, 140.0));
            fetch.tick(&mut settings, &mut pet, ball, None, false, 0.05, 96.0, None);
            if fetch.carrying {
                break;
            }
        }
        assert!(fetch.carrying || fetch.stored);
        for _ in 0..40 {
            let drop = fetch.from.unwrap_or((120.0, 220.0));
            fetch.tick(&mut settings, &mut pet, drop, None, false, 0.05, 96.0, None);
        }
        assert!(!fetch.carrying);
        assert!(fetch.ball.is_some());
    }

    #[test]
    fn hide_me_puts_the_ball_away_and_hidden_home_still_keeps_a_box() {
        let mut settings = Settings {
            home: Some((200.0, 200.0)),
            toy_box: true,
            toy_box_at: Some((120.0, 220.0)),
            paused: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((120.0, 210.0)), true, 0.05, 96.0, None);
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((260.0, 140.0)), false, 0.05, 96.0, None);
        assert!(fetch.stored);
        assert!(!fetch.busy());
        let bare =
            Settings { show_home: false, home: Some((200.0, 200.0)), toy_box: true, ..Settings::default() };
        assert_eq!(box_at(&bare, 1.0), None);
        let mut placed = bare;
        let mut fetch = Fetch::new();
        fetch.tick(&mut placed, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, None);
        assert!(placed.toy_box_at.is_some());
        assert!(box_at(&placed, 1.0).is_some());
    }

    #[test]
    fn a_thrown_ball_can_land_on_the_next_screen() {
        let desk = Desk::new(vec![
            crate::desk::Screen { x: 0.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
            crate::desk::Screen { x: 800.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
        ]);
        let mut settings = Settings {
            home: Some((200.0, 200.0)),
            toy_box: true,
            toy_box_at: Some((120.0, 220.0)),
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 200.0),
            Some((120.0, 210.0)),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 200.0),
            Some((400.0, 210.0)),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 200.0),
            Some((780.0, 210.0)),
            true,
            0.02,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 200.0),
            Some((980.0, 210.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        for _ in 0..20 {
            fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, Some(&desk));
        }
        let ball = fetch.ball.expect("the ball is out");
        assert!(ball.0 > 820.0, "the ball stayed on the first screen at {ball:?}");
    }

    #[test]
    fn dropping_the_ball_on_the_box_puts_it_away() {
        let mut settings = Settings {
            home: Some((200.0, 200.0)),
            toy_box: true,
            toy_box_at: Some((120.0, 220.0)),
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((120.0, 210.0)), true, 0.05, 96.0, None);
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((124.0, 218.0)), false, 0.05, 96.0, None);
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, None);
        assert!(fetch.stored);
        assert!(!fetch.busy());
    }
}
