use pitterpat_core::cursor::Cursor;
use pitterpat_core::den::Kind;
use pitterpat_core::look::Look;
use pitterpat_core::raster::Outline;
use pitterpat_core::wear::Accessory;

pub fn hiding(kind: Kind) -> &'static str {
    match kind {
        Kind::Box => "Hide in a box",
        Kind::Burrow => "Dig in and hide",
        Kind::Pond => "Dive out of sight",
        Kind::Ice => "Slip under the ice",
        Kind::Hay => "Hide in the hay",
        Kind::Mud => "Sink into the mud",
        Kind::Leaves => "Hide in the leaves",
        Kind::Weed => "Hide in the seaweed",
        Kind::Anemone => "Hide in the anemone",
    }
}

pub struct System {
    pub id: &'static str,
    pub how: &'static str,
    pub command: &'static str,
    pub file: &'static str,
}

pub const SYSTEMS: [System; 3] = [
    System {
        id: "windows",
        how: "This copy is already on this computer. Run the program you were given. It needs no administrator rights.",
        command: "pitterpat",
        file: "pitterpat-windows-x64.exe",
    },
    System {
        id: "mac",
        how: "This copy is already on this computer. Run the program you were given.",
        command: "pitterpat",
        file: "pitterpat",
    },
    System {
        id: "linux",
        how: "This copy is already on this computer. GNOME asks you to log out and in once, so the pet can see the cursor.",
        command: "pitterpat",
        file: "pitterpat",
    },
];

pub const STAGES: [&str; 5] = ["Round 0", "Round 130", "Round 433", "Round 1,300", "Round 2,600"];

pub const SIZES: [(&str, u32); 11] = [
    ("Microscopic", 36),
    ("Very Tiny", 48),
    ("Tiny", 64),
    ("Small", 80),
    ("Medium", 96),
    ("Large", 128),
    ("Huge", 176),
    ("Absolute Unit", 320),
    ("Chonkzilla", 352),
    ("Landlord, may lag", 480),
    ("Eats The Taskbar, may lag", 680),
];

pub fn label(id: &str) -> String {
    let words = id.replace('-', " ");
    let mut letters = words.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

pub fn short_code(look: Look) -> String {
    let usual = Look::default();
    let mut code = format!("{}.{}", look.species.id(), look.coat_name());
    if look.accessory != Accessory::None {
        code += &format!(".{}", look.accessory.id());
    }
    if look.size != usual.size {
        code += &format!(".{}", look.size);
    }
    if look.outline != Outline::default() {
        code += &format!(".{}", look.outline.id());
    }
    code
}

pub fn wear_command(look: Look, cursor: Option<Cursor>) -> String {
    let wear = format!("pitterpat wear {}", short_code(look));
    cursor.map_or(wear.clone(), |c| format!("{wear}; pitterpat cursor {}", c.code()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::animals::Species;

    #[test]
    fn short_codes_mean_the_same_as_the_full_look() {
        for species in Species::ALL {
            for accessory in Accessory::ALL {
                for outline in Outline::ALL {
                    for (_, size) in SIZES {
                        let look = Look { species, coat: 1, accessory, size, outline };
                        assert_eq!(Look::parse(&short_code(look)), Ok(look));
                    }
                }
            }
        }
    }

    #[test]
    fn labels_start_with_a_capital() {
        assert_eq!(label("party-hat"), "Party hat");
    }
}
