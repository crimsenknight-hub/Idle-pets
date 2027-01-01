use crate::settings::Settings;
use pitterpat_core::gacha::{self, Find, Item, Pull};
use pitterpat_core::glam::Vec2;
use pitterpat_core::loot;
use pitterpat_core::moves::Mood;
use pitterpat_core::pet::Pet;
use pitterpat_core::wardrobe::Slot;
use pitterpat_core::yard::Layer;

#[derive(Clone, Copy, Debug)]
struct Drop {
    at: (f64, f64),
    kind: Find,
    age: f32,
}

#[derive(Clone, Debug)]
struct Reveal {
    items: Vec<Item>,
    fresh: Vec<bool>,
    age: f32,
}

pub struct Play {
    dice: u32,
    wait: f32,
    drops: Vec<Drop>,
    chest: Option<(f64, f64)>,
    stage: Option<(f64, f64)>,
    opening: f32,
    reveal: Option<Reveal>,
    sleep_bank: f32,
    seek_age: f32,
    dirty: bool,
    acted: bool,
    hold_chest: bool,
    owner: String,
    dpi: f32,
    pet_px: f32,
}

pub struct Tick<'a> {
    pub settings: &'a mut Settings,
    pub pet: &'a mut Pet,
    pub pet_at: (f64, f64),
    pub pointer: Option<(f64, f64)>,
    pub clicked: bool,
    pub elapsed: f32,
    pub reach: f64,
}

impl Play {
    pub fn new(seed: u32) -> Play {
        Play {
            dice: seed | 1,
            wait: gacha::spawn_wait(seed),
            drops: Vec::new(),
            chest: None,
            stage: None,
            opening: 0.0,
            reveal: None,
            sleep_bank: 0.0,
            seek_age: 0.0,
            dirty: false,
            acted: false,
            hold_chest: false,
            owner: String::new(),
            dpi: 1.0,
            pet_px: 96.0,
        }
    }

    pub fn set_dpi(&mut self, dpi: f32) {
        self.dpi = if dpi.is_finite() && dpi > 0.0 { dpi.clamp(0.5, 8.0) } else { 1.0 };
    }

    pub fn set_pet_px(&mut self, px: f32) {
        self.pet_px = if px.is_finite() && px > 0.0 { px } else { 96.0 };
    }

    pub fn dirty(&self) -> bool {
        self.dirty
    }

    pub fn acted(&self) -> bool {
        self.acted
    }

    pub fn saved(&mut self) {
        self.dirty = false;
        self.acted = false;
    }

    pub fn ask_chest(&mut self, settings: &mut Settings, pet_at: (f64, f64)) {
        if !settings.gacha || self.reveal.is_some() || self.opening > 0.0 || !settings.hoard.can_pull() {
            return;
        }
        if settings.shown_home().is_none() {
            let pet = settings.look.species.id().to_string();
            if settings.hoard.open(&pet, self.roll()).is_some() {
                self.acted = true;
            }
            return;
        }
        if self.chest.is_none() {
            self.spawn_chest(settings, pet_at);
        }
        self.opening = 0.01;
        self.seek_age = 0.0;
        self.hold_chest = true;
        self.owner = settings.look.species.id().to_string();
    }

    pub fn wear_gift(&mut self, settings: &mut Settings, slot: Slot, design: u8) {
        if settings.hoard.unlocked(settings.gacha, settings.look.species.id(), slot, design) {
            settings.outfit.set(slot, design);
        }
    }

    pub fn blocks_click(&self, settings: &Settings, pointer: Option<(f64, f64)>) -> bool {
        if !settings.gacha || settings.paused {
            return false;
        }
        let Some(p) = pointer else {
            return false;
        };
        if settings.shown_home().is_some()
            && self.chest.is_some_and(|at| loot::near(at, p, gacha::CHEST_REACH * self.dpi))
        {
            return true;
        }
        self.gift_at(p).is_some()
    }

    pub fn tick(&mut self, tick: Tick<'_>) {
        self.dirty = false;
        let Tick { settings, pet, pet_at, pointer, clicked, elapsed, reach } = tick;
        let dt = elapsed.max(0.0);
        if let Some(reveal) = &mut self.reveal {
            reveal.age += dt;
            if reveal.age >= gacha::REVEAL_FOR {
                self.reveal = None;
                self.hold_chest = true;
            }
        }
        if !settings.gacha {
            self.clear_stage(pet);
            return;
        }
        if settings.paused || pet.hidden() {
            pet.go_for(None);
            return;
        }
        self.welcome(settings);
        let napping = pet.mood() == Some(Mood::Nap);
        if napping {
            self.sleep_bank += gacha::sleep_rate() * dt;
            let whole = self.sleep_bank.floor() as u32;
            if whole > 0 {
                settings.hoard.bowl = settings.hoard.bowl.saturating_add(whole);
                self.sleep_bank -= whole as f32;
                self.dirty = true;
            }
            pet.go_for(None);
        } else {
            self.wait -= dt;
            if self.wait <= 0.0 && self.drops.len() < 3 {
                let spot = self.roll();
                let kind = self.roll();
                let wait = self.roll();
                self.drops.push(Drop {
                    at: scaled_from(pet_at, loot::find_spot(pet_at, spot), self.dpi),
                    kind: gacha::roll_find(kind),
                    age: 0.0,
                });
                self.wait = gacha::spawn_wait(wait);
            }
            for drop in &mut self.drops {
                drop.age += dt;
            }
        }
        if self.hold_chest && self.reveal.is_none() && self.opening <= 0.0 {
            self.hold_chest = false;
        }
        if settings.shown_home().is_none() && self.opening <= 0.0 && self.reveal.is_none() {
            self.chest = None;
        }
        if self.chest.is_none()
            && self.reveal.is_none()
            && self.opening <= 0.0
            && !self.hold_chest
            && settings.shown_home().is_some()
            && (settings.hoard.chest || settings.hoard.can_pull())
        {
            self.spawn_chest(settings, pet_at);
        }
        if (self.opening > 0.0 || settings.hoard.bowl > 0 || !self.drops.is_empty())
            && pet.mood() == Some(Mood::Nap)
        {
            pet.start(Mood::Wake);
        }
        if clicked
            && let Some(p) = pointer
            && settings.shown_home().is_some()
            && self.chest.is_some_and(|at| loot::near(at, p, gacha::CHEST_REACH * self.dpi))
            && self.opening <= 0.0
            && self.reveal.is_none()
            && !self.hold_chest
        {
            self.opening = 0.01;
            self.seek_age = 0.0;
            self.hold_chest = true;
            self.owner = settings.look.species.id().to_string();
        }
        if clicked
            && let Some(p) = pointer
            && let Some((slot, design)) = self.gift_at(p)
        {
            self.wear_gift(settings, slot, design);
            self.acted = true;
            self.reveal = None;
            self.hold_chest = true;
        }
        if self.opening > 0.0 {
            self.open_chest(settings, pet, pet_at, reach, dt);
            return;
        }
        let busy = pet.occupied();
        if busy {
            pet.go_for(None);
            self.seek_age = 0.0;
            return;
        }
        if pet.mood() == Some(Mood::Nap) {
            return;
        }
        if settings.hoard.bowl > 0 {
            let bowl = bowl_at(settings, pet_at, self.dpi);
            self.seek_age += dt;
            if close(pet_at, bowl, reach) || self.seek_age > gacha::FALLBACK {
                if settings.hoard.take_bowl() > 0 {
                    pet.start(Mood::Eat);
                    self.dirty = true;
                }
                self.seek_age = 0.0;
                pet.go_for(None);
            } else {
                pet.go_for(Some(ground(bowl, pet_at, reach)));
            }
            return;
        }
        if let Some(i) = self.nearest_drop(pet_at) {
            let at = self.drops[i].at;
            self.seek_age += dt;
            if close(pet_at, at, reach) || self.seek_age > gacha::FALLBACK {
                let worth = self.drops.remove(i).kind.worth();
                settings.hoard.add(worth);
                pet.start(Mood::Tap);
                self.dirty = true;
                self.seek_age = 0.0;
                pet.go_for(None);
            } else {
                pet.go_for(Some(ground(at, pet_at, reach)));
            }
        } else {
            self.seek_age = 0.0;
            pet.go_for(None);
        }
    }

    #[cfg(test)]
    pub fn spots(&self, settings: &Settings, pet_at: (f64, f64)) -> Vec<(f64, f64)> {
        if !settings.gacha || settings.paused {
            return Vec::new();
        }
        let mut spots = Vec::new();
        if settings.shown_home().is_some() {
            spots.extend(self.drops.iter().map(|d| d.at));
        }
        if settings.shown_home().is_some()
            && let Some(chest) = self.chest
        {
            let dpi = f64::from(self.dpi);
            spots.push(chest);
            spots.push((chest.0, chest.1 - 36.0 * dpi));
            spots.push((chest.0 - 26.0 * dpi, chest.1 + 18.0 * dpi));
            spots.push((chest.0 + 26.0 * dpi, chest.1 + 18.0 * dpi));
            spots.push((chest.0 + 40.0 * dpi, chest.1 - 12.0 * dpi));
        }
        if settings.shown_home().is_some() {
            if settings.hoard.bowl > 0 {
                spots.push(bowl_at(settings, pet_at, self.dpi));
            }
            let counter = loot::beside_home(settings.shown_home(), pet_at, home_scale(self.pet_px, self.dpi));
            let half = f64::from(loot::counter_half(settings.hoard.coins) * self.dpi);
            spots.push(counter);
            spots.push((counter.0 - half, counter.1));
            spots.push((counter.0 + half, counter.1));
            spots.push((counter.0, counter.1 + 12.0 * f64::from(self.dpi)));
        }
        if settings.shown_home().is_some()
            && let Some(reveal) = &self.reveal
        {
            let origin = self.stage.unwrap_or(pet_at);
            for i in 0..reveal.items.len() {
                let gift = gift_spot(origin, i, self.dpi);
                spots.push(gift);
                spots.push((gift.0, gift.1 + 22.0 * f64::from(self.dpi)));
                spots.push((gift.0 - 30.0 * f64::from(self.dpi), gift.1));
                spots.push((gift.0 + 30.0 * f64::from(self.dpi), gift.1));
            }
        }
        spots
    }

    pub fn coins_at(&self, settings: &Settings, pet_at: (f64, f64)) -> Option<(f64, f64)> {
        settings
            .shown_home()
            .map(|_| loot::beside_home(settings.shown_home(), pet_at, home_scale(self.pet_px, self.dpi)))
    }

    pub fn chest_at(&self) -> Option<(f64, f64)> {
        self.chest
    }

    pub fn drop_spots(&self) -> Vec<(f64, f64)> {
        self.drops.iter().map(|drop| drop.at).collect()
    }

    pub fn draw(&self, layer: &mut Layer, settings: &Settings, pet_at: (f64, f64), origin: (f64, f64)) {
        if !settings.gacha || settings.paused {
            return;
        }
        let at = |p: (f64, f64)| Vec2::new((p.0 - origin.0) as f32, (p.1 - origin.1) as f32);
        if settings.shown_home().is_some() {
            for drop in &self.drops {
                loot::coin(layer, at(drop.at), self.dpi, drop.kind, loot::bob(drop.age) * self.dpi);
            }
            if settings.hoard.bowl > 0 {
                loot::pile(layer, at(bowl_at(settings, pet_at, self.dpi)), self.dpi, settings.hoard.bowl);
            }
        }
        if settings.shown_home().is_some()
            && let Some(chest) = self.chest
        {
            let open = if self.opening > 0.0 { (self.opening / gacha::OPEN_FOR).min(1.0) } else { 0.0 };
            loot::chest_ready(layer, at(chest), self.dpi, open, settings.hoard.pulls_ready());
        }
        if settings.shown_home().is_some()
            && let Some(reveal) = &self.reveal
        {
            let origin_gift = self.stage.unwrap_or(pet_at);
            for (i, item) in reveal.items.iter().enumerate() {
                loot::gift(layer, at(gift_spot(origin_gift, i, self.dpi)), self.dpi, *item, reveal.fresh[i]);
            }
        }
        if settings.shown_home().is_some() {
            loot::counter(
                layer,
                at(loot::beside_home(settings.shown_home(), pet_at, home_scale(self.pet_px, self.dpi))),
                self.dpi,
                settings.hoard.coins,
            );
        }
    }

    fn spawn_chest(&mut self, settings: &mut Settings, pet_at: (f64, f64)) {
        let at = loot::chest_spot(settings.shown_home(), pet_at, home_scale(self.pet_px, self.dpi));
        let at = (at.0.floor(), at.1.floor());
        self.chest = Some(at);
        self.stage = Some(at);
        if !settings.hoard.chest {
            settings.hoard.chest = true;
            self.dirty = true;
        }
    }

    fn open_chest(
        &mut self,
        settings: &mut Settings,
        pet: &mut Pet,
        pet_at: (f64, f64),
        reach: f64,
        dt: f32,
    ) {
        let Some(chest) = self.chest else {
            self.opening = 0.0;
            return;
        };
        let _ = chest;
        let _ = pet_at;
        let _ = reach;
        pet.go_for(None);
        if self.opening < gacha::OPEN_FOR {
            if self.opening < 0.05 {
                pet.start(if pet.species.habits().known(Mood::Leap).is_some() {
                    Mood::Leap
                } else {
                    Mood::Tap
                });
            }
            self.opening += dt;
            return;
        }
        let pet =
            if self.owner.is_empty() { settings.look.species.id().to_string() } else { self.owner.clone() };
        if let Some(pull) = settings.hoard.open(&pet, self.roll()) {
            self.show(pull);
            self.acted = true;
        }
        self.chest = None;
        self.opening = 0.0;
        self.seek_age = 0.0;
        self.owner.clear();
    }

    fn show(&mut self, pull: Pull) {
        self.reveal = Some(Reveal { items: pull.items, fresh: pull.fresh, age: 0.0 });
    }

    fn gift_at(&self, pointer: (f64, f64)) -> Option<(Slot, u8)> {
        let reveal = self.reveal.as_ref()?;
        let origin = self.stage.or(self.chest).unwrap_or(pointer);
        reveal.items.iter().enumerate().find_map(|(i, item)| {
            loot::near(gift_spot(origin, i, self.dpi), pointer, loot::gift_reach() * self.dpi)
                .then_some((item.slot, item.design))
        })
    }

    fn nearest_drop(&self, pet_at: (f64, f64)) -> Option<usize> {
        self.drops
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let da = (a.at.0 - pet_at.0).hypot(a.at.1 - pet_at.1);
                let db = (b.at.0 - pet_at.0).hypot(b.at.1 - pet_at.1);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
    }

    fn welcome(&mut self, settings: &mut Settings) {
        let id = settings.look.species.id();
        let outfit = settings.outfit;
        let kept = settings.hoard.welcome(id, outfit);
        if kept != settings.outfit {
            settings.outfit = kept;
            self.acted = true;
        }
        if settings.hoard.starter(id).is_some() {
            self.acted |= kept != outfit;
        }
    }

    fn clear_stage(&mut self, pet: &mut Pet) {
        self.drops.clear();
        self.chest = None;
        self.stage = None;
        self.opening = 0.0;
        self.reveal = None;
        self.hold_chest = false;
        self.owner.clear();
        pet.go_for(None);
    }

    fn roll(&mut self) -> u32 {
        self.dice = self.dice.wrapping_mul(1664525).wrapping_add(1013904223);
        self.dice
    }
}

fn gift_spot(origin: (f64, f64), i: usize, dpi: f32) -> (f64, f64) {
    let dpi = f64::from(dpi);
    (origin.0 - 58.0 * dpi + i as f64 * 58.0 * dpi, origin.1 - 52.0 * dpi)
}

fn scaled_from(origin: (f64, f64), spot: (f64, f64), dpi: f32) -> (f64, f64) {
    let dpi = f64::from(dpi);
    (origin.0 + (spot.0 - origin.0) * dpi, origin.1 + (spot.1 - origin.1) * dpi)
}

fn bowl_at(settings: &Settings, pet_at: (f64, f64), dpi: f32) -> (f64, f64) {
    if let Some(food) = settings.shown_food() {
        food
    } else if let Some(home) = settings.shown_home() {
        (home.0 - 48.0 * f64::from(dpi), home.1 + 22.0 * f64::from(dpi))
    } else {
        (pet_at.0 - 40.0 * f64::from(dpi), pet_at.1 + 24.0 * f64::from(dpi))
    }
}

fn close(pet: (f64, f64), spot: (f64, f64), reach: f64) -> bool {
    (pet.0 - spot.0).hypot(pet.1 - spot.1) < (reach * 0.7).max(28.0)
}

fn ground(spot: (f64, f64), pet_at: (f64, f64), reach: f64) -> Vec2 {
    pitterpat_core::raster::screen_to_ground(Vec2::new(
        ((spot.0 - pet_at.0) / reach) as f32,
        ((spot.1 - pet_at.1) / reach) as f32,
    ))
}

fn home_scale(pet_px: f32, dpi: f32) -> f32 {
    pitterpat_core::homes::scale_for(pet_px) * dpi
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::look::Look;

    #[test]
    fn charging_happens_when_the_chest_opens() {
        let mut settings =
            Settings { gacha: true, show_home: true, home: Some((200.0, 200.0)), ..Settings::default() };
        settings.hoard.coins = gacha::PULL_COST;
        let mut play = Play::new(3);
        play.ask_chest(&mut settings, (200.0, 200.0));
        assert!(play.chest.is_some());
        assert_eq!(settings.hoard.coins, gacha::PULL_COST);
        play.ask_chest(&mut settings, (200.0, 200.0));
        assert_eq!(settings.hoard.coins, gacha::PULL_COST);
        let pull = settings.hoard.open("mainecoon", 4).unwrap();
        assert_eq!(pull.items.len(), 3);
        assert!(settings.hoard.coins < gacha::PULL_COST + pull.refund);
        assert!(settings.hoard.open("mainecoon", 5).is_none());
    }

    #[test]
    fn turning_gacha_off_leaves_the_hoard_alone() {
        let mut settings = Settings { gacha: true, ..Settings::default() };
        settings.hoard.coins = 77;
        settings.gacha = false;
        let outfit = settings.hoard.keep_worn(false, "mainecoon", settings.outfit);
        assert_eq!(outfit, settings.outfit);
        assert_eq!(settings.hoard.coins, 77);
        let _ = Look::default();
    }

    #[test]
    fn hiding_home_hides_coin_art_without_losing_the_balance() {
        let mut settings = Settings { show_home: true, home: Some((200.0, 200.0)), ..Settings::default() };
        settings.hoard.coins = 30;
        settings.hoard.bowl = 10;
        let mut play = Play::new(1);
        play.drops.push(Drop { at: (180.0, 180.0), kind: gacha::roll_find(1), age: 0.0 });
        let mut layer = Layer::new(400, 400);
        play.draw(&mut layer, &settings, (200.0, 200.0), (0.0, 0.0));
        assert!(layer.pixels.iter().any(|&p| p != 0));
        settings.show_home = false;
        layer.clear();
        play.draw(&mut layer, &settings, (200.0, 200.0), (0.0, 0.0));
        assert!(layer.pixels.iter().all(|&p| p == 0));
        assert!(play.spots(&settings, (200.0, 200.0)).is_empty());
        assert_eq!(settings.hoard.coins, 30);
        assert_eq!(settings.hoard.bowl, 10);
        assert_eq!(play.drops.len(), 1);
    }

    #[test]
    fn a_chest_stays_hidden_when_the_home_is_hidden() {
        let mut settings =
            Settings { gacha: true, show_home: false, home: Some((200.0, 200.0)), ..Settings::default() };
        settings.hoard.coins = gacha::PULL_COST;
        let mut play = Play::new(3);
        play.ask_chest(&mut settings, (80.0, 90.0));
        assert!(play.chest.is_none());
        assert!(settings.hoard.coins < gacha::PULL_COST + 20);
        assert!(!settings.hoard.bag("mainecoon").is_empty());
        let mut layer = Layer::new(400, 400);
        play.draw(&mut layer, &settings, (80.0, 90.0), (0.0, 0.0));
        assert!(layer.pixels.iter().all(|&p| p == 0));
        assert!(play.spots(&settings, (80.0, 90.0)).is_empty());
    }

    #[test]
    fn exactly_fifty_coins_opens_a_chest() {
        let mut settings =
            Settings { gacha: true, show_home: true, home: Some((200.0, 200.0)), ..Settings::default() };
        settings.hoard.coins = 50;
        assert!(settings.hoard.can_pull());
        let mut play = Play::new(3);
        play.ask_chest(&mut settings, (200.0, 200.0));
        assert!(play.chest.is_some());
        assert_eq!(settings.hoard.coins, 50);
        let mut pet = Pet::new(Look::default().species, 0, pitterpat_core::wear::Accessory::None, 1);
        for _ in 0..20 {
            play.tick(Tick {
                settings: &mut settings,
                pet: &mut pet,
                pet_at: (200.0, 200.0),
                pointer: None,
                clicked: false,
                elapsed: 0.1,
                reach: 96.0,
            });
        }
        assert!(play.chest.is_none());
        assert!(play.reveal.is_some());
        assert!(settings.hoard.coins < 70);
        settings.hoard.coins = 49;
        play.reveal = None;
        play.ask_chest(&mut settings, (200.0, 200.0));
        assert!(play.chest.is_none());
        assert_eq!(settings.hoard.coins, 49);
    }

    #[test]
    fn a_lift_or_a_wide_click_opens_the_desktop_chest() {
        let mut settings =
            Settings { gacha: true, show_home: true, home: Some((200.0, 200.0)), ..Settings::default() };
        settings.hoard.coins = 50;
        let mut play = Play::new(5);
        let mut pet = Pet::new(Look::default().species, 0, pitterpat_core::wear::Accessory::None, 1);
        play.tick(Tick {
            settings: &mut settings,
            pet: &mut pet,
            pet_at: (200.0, 200.0),
            pointer: None,
            clicked: false,
            elapsed: 0.1,
            reach: 96.0,
        });
        let chest = play.chest.expect("chest");
        play.tick(Tick {
            settings: &mut settings,
            pet: &mut pet,
            pet_at: (200.0, 200.0),
            pointer: Some((chest.0 + 70.0, chest.1)),
            clicked: true,
            elapsed: 0.1,
            reach: 96.0,
        });
        assert!(play.opening > 0.0);
    }

    #[test]
    fn reward_cards_leave_after_five_seconds() {
        let mut settings =
            Settings { gacha: true, show_home: true, home: Some((200.0, 200.0)), ..Settings::default() };
        settings.hoard.coins = 50;
        let mut play = Play::new(3);
        let mut pet = Pet::new(Look::default().species, 0, pitterpat_core::wear::Accessory::None, 1);
        play.ask_chest(&mut settings, (200.0, 200.0));
        for _ in 0..20 {
            play.tick(Tick {
                settings: &mut settings,
                pet: &mut pet,
                pet_at: (200.0, 200.0),
                pointer: None,
                clicked: false,
                elapsed: 0.1,
                reach: 96.0,
            });
            if play.reveal.is_some() {
                break;
            }
        }
        assert!(play.reveal.is_some());
        pet.hide();
        let hover = play.stage.unwrap_or((200.0, 200.0));
        play.tick(Tick {
            settings: &mut settings,
            pet: &mut pet,
            pet_at: (200.0, 200.0),
            pointer: Some(hover),
            clicked: false,
            elapsed: 4.9,
            reach: 96.0,
        });
        assert!(play.reveal.is_some());
        play.tick(Tick {
            settings: &mut settings,
            pet: &mut pet,
            pet_at: (200.0, 200.0),
            pointer: Some(hover),
            clicked: false,
            elapsed: 0.2,
            reach: 96.0,
        });
        assert!(play.reveal.is_none());
        assert_eq!(gacha::REVEAL_FOR, 5.0);
    }

    #[test]
    fn hide_me_does_not_spend_coins_or_drop_the_hoard() {
        let mut settings = Settings { gacha: true, paused: true, ..Settings::default() };
        settings.hoard.coins = 80;
        settings.hoard.bowl = 4;
        let mut play = Play::new(9);
        let mut pet = Pet::new(Look::default().species, 0, pitterpat_core::wear::Accessory::None, 1);
        play.tick(Tick {
            settings: &mut settings,
            pet: &mut pet,
            pet_at: (10.0, 10.0),
            pointer: Some((10.0, 10.0)),
            clicked: true,
            elapsed: 0.2,
            reach: 96.0,
        });
        assert_eq!(settings.hoard.coins, 80);
        assert_eq!(settings.hoard.bowl, 4);
        assert!(play.chest.is_none());
    }

    #[test]
    fn a_chest_opens_promptly_even_if_the_pet_is_far_away() {
        let mut settings =
            Settings { gacha: true, show_home: true, home: Some((200.0, 200.0)), ..Settings::default() };
        settings.hoard.coins = gacha::PULL_COST;
        let mut play = Play::new(3);
        play.ask_chest(&mut settings, (20.0, 20.0));
        play.ask_chest(&mut settings, (20.0, 20.0));
        assert!(play.opening > 0.0);
        let mut pet = Pet::new(Look::default().species, 0, pitterpat_core::wear::Accessory::None, 1);
        for _ in 0..20 {
            play.tick(Tick {
                settings: &mut settings,
                pet: &mut pet,
                pet_at: (20.0, 20.0),
                pointer: None,
                clicked: false,
                elapsed: 0.1,
                reach: 96.0,
            });
        }
        assert!(play.chest.is_none());
        assert!(play.reveal.is_some());
        assert!(settings.hoard.coins < gacha::PULL_COST + 20);
    }

    #[test]
    fn a_chest_on_a_hidpi_screen_is_drawn_and_clicked_at_the_larger_size() {
        let mut play = Play::new(3);
        play.set_dpi(2.0);
        let mut settings =
            Settings { gacha: true, show_home: true, home: Some((200.0, 200.0)), ..Settings::default() };
        settings.hoard.coins = gacha::PULL_COST;
        play.ask_chest(&mut settings, (200.0, 200.0));
        let chest = play.chest.expect("a chest");
        let far = (chest.0 + 180.0, chest.1);
        assert!(!play.blocks_click(&settings, Some(far)));
        play.set_dpi(1.0);
        assert!(!play.blocks_click(&settings, Some((chest.0 + 100.0, chest.1))));
        play.set_dpi(2.0);
        assert!(play.blocks_click(&settings, Some((chest.0 + 100.0, chest.1))));
    }

    #[test]
    fn switching_pets_while_a_chest_opens_keeps_the_gift_with_the_first_pet() {
        let mut settings =
            Settings { gacha: true, show_home: true, home: Some((200.0, 200.0)), ..Settings::default() };
        settings.hoard.coins = gacha::PULL_COST;
        let mut play = Play::new(9);
        let mut pet = Pet::new(settings.look.species, 0, pitterpat_core::wear::Accessory::None, 1);
        play.ask_chest(&mut settings, (200.0, 200.0));
        settings.look.species = pitterpat_core::animals::Species::Fox;
        for _ in 0..20 {
            play.open_chest(&mut settings, &mut pet, (200.0, 200.0), 40.0, 0.1);
        }
        assert!(play.reveal.is_some());
        assert!(!settings.hoard.bag("mainecoon").is_empty());
        assert!(settings.hoard.bag("fox").is_empty());
        assert!(settings.hoard.coins < gacha::PULL_COST + 20);
        let kept = settings.hoard.coins;
        let bag = settings.hoard.bag("mainecoon").len();
        play.open_chest(&mut settings, &mut pet, (200.0, 200.0), 40.0, 0.1);
        assert_eq!(settings.hoard.coins, kept);
        assert_eq!(settings.hoard.bag("mainecoon").len(), bag);
        assert!(settings.hoard.bag("fox").is_empty());
    }
}
