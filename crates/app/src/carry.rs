use crate::settings::Settings;

const GAP: f32 = 0.45;
const SLIP: f64 = 28.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Home,
    Food,
    Water,
    Box,
}

#[derive(Clone, Debug, Default)]
pub struct Carry {
    piece: Option<Piece>,
    from: Option<(f64, f64)>,
    ready: bool,
    last: Option<(f32, (f64, f64))>,
    age: f32,
    placed: bool,
}

impl Carry {
    pub fn holding(&self) -> bool {
        self.piece.is_some()
    }

    pub fn placed(&mut self) -> bool {
        std::mem::take(&mut self.placed)
    }

    pub fn cancel(&mut self, settings: &mut Settings) {
        if let (Some(piece), Some(from)) = (self.piece, self.from) {
            put(settings, piece, from);
        }
        self.piece = None;
        self.from = None;
        self.ready = false;
        self.last = None;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        settings: &mut Settings,
        pointer: Option<(f64, f64)>,
        clicked: bool,
        held: bool,
        elapsed: f32,
        dpi: f32,
        hidden: bool,
        pet_px: f32,
    ) -> bool {
        self.age += elapsed.max(0.0);
        if hidden || !still_there(settings, self.piece) {
            self.cancel(settings);
            return false;
        }
        if let Some(piece) = self.piece {
            if let Some(p) = pointer {
                put(settings, piece, p);
            }
            if !held {
                self.ready = true;
            }
            if clicked && self.ready {
                if let Some(p) = pointer {
                    put(settings, piece, p);
                }
                self.piece = None;
                self.from = None;
                self.ready = false;
                self.last = None;
                self.placed = true;
                return true;
            }
            return clicked;
        }
        if !clicked {
            return false;
        }
        let Some(p) = pointer else {
            return false;
        };
        let twice = self.last.is_some_and(|(when, at)| {
            self.age - when <= GAP && (at.0 - p.0).hypot(at.1 - p.1) <= SLIP * f64::from(dpi)
        });
        self.last = Some((self.age, p));
        if !twice {
            return false;
        }
        let Some(piece) = hit(settings, p, dpi, pet_px) else {
            return false;
        };
        if piece == Piece::Home && settings.toy_box && settings.toy_box_at.is_none() {
            settings.toy_box_at = crate::fetch::box_at(settings, dpi);
        }
        self.piece = Some(piece);
        self.from = spot(settings, piece, dpi);
        self.ready = false;
        self.last = None;
        put(settings, piece, p);
        true
    }
}

fn still_there(settings: &Settings, piece: Option<Piece>) -> bool {
    match piece {
        Some(Piece::Home) => settings.shown_home().is_some(),
        Some(Piece::Food) => settings.shown_food().is_some(),
        Some(Piece::Water) => settings.shown_water().is_some(),
        Some(Piece::Box) => {
            settings.toy_box && !settings.paused && crate::fetch::box_at(settings, 1.0).is_some()
        }
        None => true,
    }
}

fn spot(settings: &Settings, piece: Piece, dpi: f32) -> Option<(f64, f64)> {
    match piece {
        Piece::Home => settings.home,
        Piece::Food => settings.food,
        Piece::Water => settings.water,
        Piece::Box => crate::fetch::box_at(settings, dpi),
    }
}

fn put(settings: &mut Settings, piece: Piece, at: (f64, f64)) {
    match piece {
        Piece::Home => settings.home = Some(at),
        Piece::Food => settings.food = Some(at),
        Piece::Water => settings.water = Some(at),
        Piece::Box => settings.toy_box_at = Some(at),
    }
}

fn hit(settings: &Settings, p: (f64, f64), dpi: f32, pet_px: f32) -> Option<Piece> {
    let near =
        |at: Option<(f64, f64)>, radius: f64| at.is_some_and(|s| (s.0 - p.0).hypot(s.1 - p.1) <= radius);
    let scale = f64::from(dpi);
    let home = settings.shown_home();
    let home_scale = pitterpat_core::homes::bed_scale_for(pet_px) * dpi;
    let home_radius = f64::from(pitterpat_core::homes::half_wide(home_scale).max(72.0 * dpi));
    let choices = [
        (Piece::Box, settings.toy_box.then(|| crate::fetch::box_at(settings, dpi)).flatten(), 64.0 * scale),
        (Piece::Food, settings.shown_food(), 64.0 * scale),
        (Piece::Water, settings.shown_water(), 64.0 * scale),
        (Piece::Home, home, home_radius),
    ];
    choices
        .into_iter()
        .filter(|(_, at, radius)| near(*at, *radius))
        .min_by(|a, b| {
            let da = a.1.map_or(f64::MAX, |s| (s.0 - p.0).hypot(s.1 - p.1));
            let db = b.1.map_or(f64::MAX, |s| (s.0 - p.0).hypot(s.1 - p.1));
            da.total_cmp(&db)
        })
        .map(|(piece, _, _)| piece)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(carry: &mut Carry, settings: &mut Settings, at: (f64, f64), held_after: bool) -> bool {
        let took = carry.tick(settings, Some(at), true, true, 0.05, 1.0, false, 96.0);
        if !held_after {
            carry.tick(settings, Some(at), false, false, 0.05, 1.0, false, 96.0);
        }
        took
    }

    #[test]
    fn a_double_click_picks_up_the_toy_box_and_the_next_click_places_it() {
        let mut settings = Settings {
            toy_box: true,
            toy_box_at: Some((120.0, 220.0)),
            home: Some((200.0, 200.0)),
            ..Settings::default()
        };
        let mut carry = Carry::default();
        assert!(!click(&mut carry, &mut settings, (120.0, 220.0), false));
        assert!(click(&mut carry, &mut settings, (124.0, 218.0), true));
        assert!(carry.holding());
        carry.tick(&mut settings, Some((180.0, 260.0)), false, true, 0.05, 1.0, false, 96.0);
        assert_eq!(settings.toy_box_at, Some((180.0, 260.0)));
        carry.tick(&mut settings, Some((180.0, 260.0)), false, false, 0.05, 1.0, false, 96.0);
        carry.tick(&mut settings, Some((300.0, 310.0)), false, false, 0.05, 1.0, false, 96.0);
        assert_eq!(settings.toy_box_at, Some((300.0, 310.0)));
        assert!(carry.tick(&mut settings, Some((300.0, 310.0)), true, true, 0.05, 1.0, false, 96.0));
        assert!(!carry.holding());
        assert!(carry.placed());
        assert_eq!(settings.toy_box_at, Some((300.0, 310.0)));
    }

    #[test]
    fn the_default_toy_box_can_be_picked_up_and_stays_put_when_the_home_moves() {
        let mut settings =
            Settings { toy_box: true, home: Some((200.0, 200.0)), show_home: true, ..Settings::default() };
        let spot = crate::fetch::box_at(&settings, 1.0).expect("default box");
        let mut carry = Carry::default();
        click(&mut carry, &mut settings, spot, false);
        assert!(click(&mut carry, &mut settings, spot, false));
        assert!(carry.holding());
        carry.cancel(&mut settings);
        let mut carry = Carry::default();
        click(&mut carry, &mut settings, (200.0, 200.0), false);
        assert!(click(&mut carry, &mut settings, (200.0, 200.0), false));
        assert_eq!(settings.toy_box_at, Some(spot));
        carry.tick(&mut settings, Some((260.0, 240.0)), false, false, 0.05, 1.0, false, 96.0);
        assert_eq!(settings.home, Some((260.0, 240.0)));
        assert_eq!(crate::fetch::box_at(&settings, 1.0), Some(spot));
    }

    #[test]
    fn hide_me_puts_a_carried_bowl_back() {
        let mut settings = Settings { food: Some((40.0, 50.0)), show_bowls: true, ..Settings::default() };
        let mut carry = Carry::default();
        click(&mut carry, &mut settings, (40.0, 50.0), false);
        click(&mut carry, &mut settings, (42.0, 51.0), false);
        carry.tick(&mut settings, Some((90.0, 90.0)), false, false, 0.05, 1.0, false, 96.0);
        assert_eq!(settings.food, Some((90.0, 90.0)));
        carry.tick(&mut settings, Some((90.0, 90.0)), false, false, 0.05, 1.0, true, 96.0);
        assert!(!carry.holding());
        assert_eq!(settings.food, Some((40.0, 50.0)));
    }
}
