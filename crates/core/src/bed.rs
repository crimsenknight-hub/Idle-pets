use crate::animals::Species;
use crate::homes;
use crate::moves::Mood;
use glam::Vec2;

pub const AWAY_NAP: f32 = 300.0;
pub const WALK_LIMIT: f32 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trip {
    None,
    Waking,
    Stretching,
    Walking { age: f32 },
    Circling { age: f32 },
    Settled,
}

pub const CIRCLE: f32 = 2.8;

pub fn stretch_mood(species: Species) -> Mood {
    let habits = species.habits();
    if let Some(found) = habits.moves.iter().find(|m| {
        let label = m.label.to_ascii_lowercase();
        label.contains("stretch") || label.contains("yawn")
    }) {
        return found.mood;
    }
    Mood::Yawn
}

pub fn bed_spot(home: Option<Vec2>, style: u8) -> Option<Vec2> {
    home.map(|at| at + homes::sleep_ground(style))
}

pub fn at_bed(here: Vec2, bed: Vec2) -> bool {
    here.distance(bed) <= homes::bed_near()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;

    #[test]
    fn stretch_uses_a_known_move_or_yawn() {
        for species in Species::ALL {
            let mood = stretch_mood(species);
            assert!(species.habits().known(mood).is_some() || mood == Mood::Yawn, "{}", species.id());
        }
        assert_eq!(AWAY_NAP, 300.0);
    }
}
