use crate::desk::Desk;
use crate::settings::Settings;
use pitterpat_core::loot;
use pitterpat_core::moves::Mood;
use pitterpat_core::pet::Pet;
use pitterpat_core::yard::{Layer, Toy};

const GRAB: f32 = 28.0;
const BOX: f32 = 36.0;
const REACH: f64 = 42.0;
const FETCH_LIMIT: f32 = 22.0;
const SLOW: f64 = 18.0;

#[derive(Clone, Debug)]
pub struct Fetch {
    ball: Option<(f64, f64)>,
    vel: (f64, f64),
    held: bool,
    last: Option<(f64, f64)>,
    from: Option<(f64, f64)>,
    age: f32,
    carrying: bool,
    stored: bool,
    dpi: f32,
    press_from: Option<(f64, f64)>,
}

impl Fetch {
    pub fn new() -> Fetch {
        Fetch {
            ball: None,
            vel: (0.0, 0.0),
            held: false,
            last: None,
            from: None,
            age: 0.0,
            carrying: false,
            stored: true,
            dpi: 1.0,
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
            pitterpat_core::yard::toy(
                layer,
                local(at) + pitterpat_core::glam::vec2(0.0, -10.0 * self.dpi),
                self.dpi,
                Toy::Ball,
                0.85,
            );
        } else if let Some(ball) = self.ball {
            pitterpat_core::yard::toy(layer, local(ball), self.dpi, Toy::Ball, settings.toy_size.max(0.8));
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
        if !self.held
            && !self.stored
            && !self.carrying
            && let Some(ball) = self.ball.as_mut()
        {
            ball.0 += self.vel.0 * dt;
            ball.1 += self.vel.1 * dt;
            self.vel.0 *= 0.92;
            self.vel.1 *= 0.92;
            if let Some(desk) = desk {
                *ball = keep_on(desk, *ball, 16.0 * f64::from(self.dpi));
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

    fn store(&mut self, settings: &Settings) {
        self.stored = true;
        self.held = false;
        self.carrying = false;
        self.vel = (0.0, 0.0);
        self.age = 0.0;
        self.ball = box_at(settings, self.dpi).map(|at| (at.0, at.1 - 10.0 * f64::from(self.dpi)));
    }

    #[cfg(test)]
    pub fn loose_at(&self) -> Option<(f64, f64)> {
        if self.held || self.stored { None } else { self.ball }
    }
}

pub fn box_at(settings: &Settings, dpi: f32) -> Option<(f64, f64)> {
    settings.toy_box_at.or_else(|| {
        settings.shown_home().map(|home| (home.0 - 156.0 * f64::from(dpi), home.1 + 52.0 * f64::from(dpi)))
    })
}

fn keep_on(desk: &Desk, ball: (f64, f64), margin: f64) -> (f64, f64) {
    let Some(i) = desk.at(ball.0, ball.1) else {
        return ball;
    };
    let screen = desk.screens[i];
    let inset = margin.min(screen.w * 0.25).min(screen.h * 0.25);
    (
        ball.0.clamp(screen.x + inset, screen.x + screen.w - inset),
        ball.1.clamp(screen.y + inset, screen.y + screen.h - inset),
    )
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
        for _ in 0..80 {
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
