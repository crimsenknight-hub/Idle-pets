use crate::anatomy::*;

#[path = "wardrobe_clothes.rs"]
mod wardrobe_clothes;
#[path = "wardrobe_collars.rs"]
mod wardrobe_collars;
#[path = "wardrobe_hats.rs"]
mod wardrobe_hats;
#[path = "wardrobe_wear2.rs"]
mod wear2;

pub const SLOTS: usize = 7;
pub const DESIGNS: usize = 10;
pub const COLLAR_DESIGNS: usize = 21;
pub const CHARM_DESIGNS: usize = 36;
pub const TAG_DESIGNS: usize = 25;
pub const OLD_CHARMS: u8 = 11;
pub const HAT_DESIGNS: usize = 41;
pub const CLOTH_DESIGNS: usize = 70;
pub const EXTRA_DESIGNS: usize = 11;
pub const BORDER_DESIGNS: usize = 15;
pub const HOME_STYLES: usize = 20;
pub const CRIMSON: u32 = 0x8E0E1E;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Outfit {
    pub collar: u8,
    pub charm_left: u8,
    pub charm_right: u8,
    pub hat: u8,
    pub clothes: u8,
    pub extra: u8,
    pub border: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Collar,
    CharmLeft,
    CharmRight,
    Hat,
    Clothes,
    Extra,
    Border,
}

impl Slot {
    pub const ALL: [Slot; SLOTS] = [
        Slot::Collar,
        Slot::CharmLeft,
        Slot::CharmRight,
        Slot::Hat,
        Slot::Clothes,
        Slot::Extra,
        Slot::Border,
    ];

    pub const ITEMS: [Slot; 6] =
        [Slot::Collar, Slot::CharmLeft, Slot::Hat, Slot::Clothes, Slot::Extra, Slot::Border];

    pub fn id(self) -> &'static str {
        match self {
            Slot::Collar => "collar",
            Slot::CharmLeft => "charm-left",
            Slot::CharmRight => "charm-right",
            Slot::Hat => "hat",
            Slot::Clothes => "outfit",
            Slot::Extra => "extra",
            Slot::Border => "border",
        }
    }

    pub fn item_id(self) -> &'static str {
        match self {
            Slot::CharmLeft | Slot::CharmRight => "charm",
            other => other.id(),
        }
    }

    pub fn most(self) -> u8 {
        match self {
            Slot::Collar => COLLAR_DESIGNS as u8,
            Slot::CharmLeft | Slot::CharmRight => CHARM_DESIGNS as u8,
            Slot::Hat => HAT_DESIGNS as u8,
            Slot::Clothes => CLOTH_DESIGNS as u8,
            Slot::Extra => EXTRA_DESIGNS as u8,
            Slot::Border => BORDER_DESIGNS as u8,
        }
    }
}

pub const COLLARS: [&str; COLLAR_DESIGNS] = [
    "Blush Ribbon",
    "Sky Gingham",
    "Mint Candy",
    "Lavender Velvet",
    "Buttercup Daisy",
    "Peach Polka",
    "Berry Lace",
    "Honey Braid",
    "Starry Night",
    "Royal Gold",
    "Pearl Strand",
    "Candy Beads",
    "Buckle Leather",
    "Soft Spikes",
    "Silver Chain",
    "Cream Ruffle",
    "Bead Choker",
    "Bow Collar",
    "Cloud Fluff",
    "Rose Cameo",
    "Crimson Band",
];
pub const CHARMS: [&str; CHARM_DESIGNS] = [
    "Golden Bell",
    "Pink Strawberry",
    "Baby Carrot",
    "Yarn Ball",
    "Pastel Butterfly",
    "Silk Bow",
    "Mini Rainbow",
    "Frosted Donut",
    "Twin Cherries",
    "Star Crystal",
    "Crimson Heart",
    "Sweet Heart",
    "Puppy Bone",
    "Little Fishy",
    "Twinkle Star",
    "Fluffy Cloud",
    "Tiny Paw",
    "Crescent Moon",
    "Lucky Clover",
    "Daisy Bloom",
    "Royal Crest",
    "Tiny Apple",
    "Honey Bee",
    "Little Bell",
    "Little Pumpkin",
    "Rain Drop",
    "Candy Corn",
    "Bow Tie Tag",
    "Sleepy Moon",
    "Lucky Bean",
    "Tiny Cupcake",
    "Blue Gem",
    "Acorn Cap",
    "Bubble Wand",
    "Kitty Face",
    "Crimson Tag",
];
pub const HATS: [&str; HAT_DESIGNS] = [
    "Cream Beret",
    "Little Crown",
    "Daisy Crown",
    "Cozy Beanie",
    "Sun Straw Hat",
    "Starry Wizard",
    "Froggy Bucket",
    "Tiny Chef Hat",
    "Birthday Cone",
    "Big Ribbon Bow",
    "Mushroom Cap",
    "Bunny Ears",
    "Nightcap",
    "Cowboy Hat",
    "Pumpkin Cap",
    "Halo",
    "Pirate Hat",
    "Ice Cream",
    "Leaf Crown",
    "Cloud Puff",
    "Top Hat",
    "Sailor Cap",
    "Graduation Cap",
    "Blossom Clip",
    "Tiny Headphones",
    "Little Tiara",
    "Sun Visor",
    "Rain Hood",
    "Avocado Cap",
    "Ice Pop",
    "Bear Ears",
    "Unicorn Horn",
    "Propeller Cap",
    "Santa Hat",
    "Witch Hat",
    "Pancake Stack",
    "Bowler Hat",
    "Flower Bonnet",
    "Dumpling Hat",
    "Heart Antennae",
    "Crimson Cap",
];
pub const CLOTHES: [&str; CLOTH_DESIGNS] = [
    "Strawberry Bandana",
    "Dapper Bowtie",
    "Knitted Scarf",
    "Magical Cape",
    "Sailor Collar",
    "Lace Collar Bib",
    "Pastel Denim Vest",
    "Cozy Cowl",
    "Starry Cloak",
    "Flower Garland",
    "Cloud Hoodie",
    "Ballet Tutu",
    "Yellow Raincoat",
    "Tiny Overalls",
    "Silk Kimono",
    "Hero Cape",
    "Knit Sweater",
    "Tuxedo Front",
    "Picnic Poncho",
    "Star Pajamas",
    "Honey Cardigan",
    "Mint Pullover",
    "Berry Hoodie",
    "Cloud Onesie",
    "Peach Sundress",
    "Lavender Tunic",
    "Cocoa Parka",
    "Snow Puffer",
    "Picnic Apron",
    "Baker Coat",
    "Nurse Smock",
    "Sailor Suit",
    "Scout Vest",
    "Chef Apron",
    "Starlight Robe",
    "Moon Cloak",
    "Fairy Tutu",
    "Scale Vest",
    "Pumpkin Poncho",
    "Holly Sweater",
    "Snowflake Cape",
    "Blossom Kimono",
    "Cherry Yukata",
    "Meadow Overalls",
    "Daisy Pinafore",
    "Stripe Tee",
    "Heart Pocket Tee",
    "Polka Dot Dress",
    "Gingham Dress",
    "Velvet Bolero",
    "Quilted Vest",
    "Cable Knit",
    "Turtleneck",
    "Cropped Jacket",
    "Rain Poncho",
    "Life Vest",
    "Swim Shirt",
    "Bee Costume",
    "Ladybug Shell",
    "Frog Hoodie",
    "Bunny Suit",
    "Bear Onesie",
    "Penguin Front",
    "Crimson Mantle",
    "Wizard Robe",
    "Knight Tabard",
    "Corsair Vest",
    "Ranch Vest",
    "Star Suit",
    "Nightgown",
];
pub const EXTRAS: [&str; EXTRA_DESIGNS] = [
    "Round Glasses",
    "Sun Shades",
    "Heart Glasses",
    "Star Glasses",
    "Side Bow",
    "Fairy Wings",
    "Angel Wings",
    "Tiny Backpack",
    "Little Satchel",
    "Butterfly Wings",
    "Crimson Bow",
];
pub const BORDERS: [&str; BORDER_DESIGNS] = [
    "Heart",
    "Paw",
    "Cloud",
    "Flower",
    "Star",
    "Bone",
    "Rounded Rectangle",
    "Ribbon",
    "Oval",
    "Cat Face",
    "Shield",
    "Leaf",
    "Ticket",
    "Butterfly",
    "Gem",
];
pub const HOMES: [&str; HOME_STYLES] = [
    "Plush Donut",
    "Cloud",
    "Cat Cave",
    "Wicker Basket with Checkered Blanket",
    "Teacup with Saucer",
    "Strawberry",
    "Watermelon Slice",
    "Bread Loaf",
    "Lily Pad with Flower",
    "Clam Shell with Pearl",
    "Mini Sofa",
    "Pumpkin",
    "Mushroom",
    "Crescent Moon with Stars",
    "Heart Pillow",
    "Sushi Roll",
    "Cardboard Box with Blanket",
    "Gift Box with Bow",
    "Tiny Teepee Tent",
    "Shag Rug with Paw Print",
];

const COLLAR_HEX: [u32; COLLAR_DESIGNS] = [
    0xF4B6C2, 0xA9D4F5, 0xB7E4C7, 0xCDB4F0, 0xF6E27A, 0xF6C7A8, 0xE7A0C0, 0xE8C98A, 0x6E78B8, 0xE6C35C,
    0xF7F1EA, 0xF6C7D4, 0xC4A574, 0xE7A0C0, 0x8E9BAA, 0xF3E0C4, 0xE8C98A, 0xF2A0B8, 0xE8EEF6, 0xE7A0C0,
    CRIMSON,
];
const HAT_HEX: [u32; HAT_DESIGNS] = [
    0xF3E0C4, 0xF0D36A, 0xF7D6E4, 0xB9A7E6, 0xE8D39A, 0x8E7AD6, 0x9ED0A0, 0xF7F4EE, 0xF6B7C8, 0xF2A0B8,
    0xE4576A, 0xF7D6E4, 0xA9C8F0, 0xC4A574, 0xF0A45A, 0xF6E27A, 0x5A4638, 0xF6C7D4, 0x9ED0A0, 0xE8EEF6,
    0x41335A, 0xA9C8F0, 0x5A4638, 0xF7D6E4, 0xCDB4F0, 0xF0D36A, 0xF6E27A, 0xA9D4F5, 0xB7E4C7, 0xF6C7D4,
    0xC4A574, 0xF7F1EA, 0xF2A0B8, 0xE4576A, 0x6E78B8, 0xE8C98A, 0x5A4638, 0xF7D6E4, 0xFFF6EA, 0xF4B6C2,
    CRIMSON,
];
const CLOTH_HEX: [u32; CLOTH_DESIGNS] = [
    0xE4576A, 0x3E6B62, 0xC45A78, 0x7A62C4, 0x3E6FA8, 0xF4E6D4, 0x4F7FB5, 0xC4A070, 0x4A3F8C, 0xE7A0B4,
    0x6AA7D8, 0xF0B7C8, 0xE0B423, 0x5C7FA6, 0xC45A8A, 0xC4334A, 0x6FA882, 0x2C3148, 0xD9896A, 0x8E78C8,
    0xC4924A, 0x7EBEA0, 0xD46A8C, 0xD5DEE8, 0xE09A78, 0x9A7EC4, 0x8A6844, 0xC5D0DC, 0xC47A62, 0xEFE8DC,
    0xF3EBE3, 0x3E4E96, 0x5E9A68, 0xF7F2EA, 0x6A58B0, 0x3D4F8A, 0xE8B7C8, 0x6E9A62, 0xD47832, 0xB83A4A,
    0x7EB4D8, 0xE8C4B0, 0xC45A72, 0x6AAA78, 0xE8A0B0, 0xD46A86, 0xC45A78, 0xE090A4, 0x5E8FBE, 0x8A6BB8,
    0xB89268, 0x6EAE8C, 0xA88862, 0x4E78A4, 0x5A9EC4, 0xD4843A, 0x4E92B8, 0xD4B43A, 0xC4333A, 0x5E9A62,
    0xE8C8D0, 0x8A6848, 0x2A3144, 0x8E0E1E, 0x5E4EA8, 0x3E6A9A, 0x3A2E28, 0x8A6844, 0xE8EEF4, 0x9A78C4,
];
const EXTRA_HEX: [u32; EXTRA_DESIGNS] = [
    0x5A4638, 0x41335A, 0xF4B6C2, 0xF0D36A, 0xF2A0B8, 0xCDB4F0, 0xF7F1EA, 0xA9C8F0, 0xE8C98A, 0xF6C7D4,
    CRIMSON,
];

impl Outfit {
    pub const NONE: Outfit =
        Outfit { collar: 0, charm_left: 0, charm_right: 0, hat: 0, clothes: 0, extra: 0, border: 0 };

    pub fn get(self, slot: Slot) -> u8 {
        match slot {
            Slot::Collar => self.collar,
            Slot::CharmLeft => self.charm_left,
            Slot::CharmRight => self.charm_right,
            Slot::Hat => self.hat,
            Slot::Clothes => self.clothes,
            Slot::Extra => self.extra,
            Slot::Border => self.border,
        }
    }

    pub fn set(&mut self, slot: Slot, design: u8) {
        let design = design.min(slot.most());
        match slot {
            Slot::Collar => self.collar = design,
            Slot::CharmLeft => self.charm_left = design,
            Slot::CharmRight => self.charm_right = design,
            Slot::Hat => self.hat = design,
            Slot::Clothes => self.clothes = design,
            Slot::Extra => self.extra = design,
            Slot::Border => self.border = design,
        }
    }

    pub fn names(slot: Slot) -> &'static [&'static str] {
        match slot {
            Slot::Collar => &COLLARS,
            Slot::CharmLeft | Slot::CharmRight => &CHARMS,
            Slot::Hat => &HATS,
            Slot::Clothes => &CLOTHES,
            Slot::Extra => &EXTRAS,
            Slot::Border => &BORDERS,
        }
    }

    pub fn cloth_parts(self, b: &Blueprint) -> Vec<Part> {
        let mut parts = Vec::new();
        if self.clothes > 0 {
            clothes(
                &mut parts,
                b,
                self.clothes,
                CLOTH_HEX[(self.clothes as usize - 1).min(CLOTH_DESIGNS - 1)],
            );
        }
        parts
    }

    pub fn parts(self, b: &Blueprint) -> Vec<Part> {
        let mut parts = Vec::new();
        if self.collar > 0 {
            collar(
                &mut parts,
                b,
                self.collar,
                COLLAR_HEX[(self.collar as usize - 1).min(COLLAR_DESIGNS - 1)],
            );
        }
        if self.hat > 0 {
            hat(&mut parts, b, self.hat, HAT_HEX[(self.hat as usize - 1).min(HAT_DESIGNS - 1)]);
        }
        if self.clothes > 0 {
            clothes(
                &mut parts,
                b,
                self.clothes,
                CLOTH_HEX[(self.clothes as usize - 1).min(CLOTH_DESIGNS - 1)],
            );
        }
        if self.extra > 0 {
            extra(&mut parts, b, self.extra, EXTRA_HEX[(self.extra as usize - 1).min(EXTRA_DESIGNS - 1)]);
        }
        if self.charm_left > 0 {
            charm_part(&mut parts, b, self.charm_left, 1.0);
        }
        if self.charm_right > 0 {
            charm_part(&mut parts, b, self.charm_right, -1.0);
        }
        parts
    }

    pub fn code(self) -> String {
        format!(
            "{}.{}.{}.{}.{}.{}.{}",
            self.collar, self.charm_left, self.charm_right, self.hat, self.clothes, self.extra, self.border
        )
    }

    pub fn random(seed: u32) -> Outfit {
        let mut n = seed | 1;
        let mut next = |most: u8| {
            n = n.wrapping_mul(1664525).wrapping_add(1013904223);
            1 + (n % u32::from(most)) as u8
        };
        Outfit {
            collar: next(COLLAR_DESIGNS as u8),
            charm_left: next(CHARM_DESIGNS as u8),
            charm_right: next(CHARM_DESIGNS as u8),
            hat: next(HAT_DESIGNS as u8),
            clothes: next(CLOTH_DESIGNS as u8),
            extra: next(EXTRA_DESIGNS as u8),
            border: next(BORDER_DESIGNS as u8),
        }
    }

    pub fn parse(text: &str) -> Outfit {
        let mut outfit = Outfit::NONE;
        let mut bits = text.split('.').filter_map(|w| w.parse::<u8>().ok());
        outfit.collar = bits.next().unwrap_or(0).min(COLLAR_DESIGNS as u8);
        outfit.charm_left = bits.next().unwrap_or(0).min(CHARM_DESIGNS as u8);
        outfit.charm_right = bits.next().unwrap_or(0).min(CHARM_DESIGNS as u8);
        outfit.hat = bits.next().unwrap_or(0).min(HAT_DESIGNS as u8);
        outfit.clothes = bits.next().unwrap_or(0).min(CLOTH_DESIGNS as u8);
        outfit.extra = bits.next().unwrap_or(0).min(EXTRA_DESIGNS as u8);
        outfit.border = bits.next().unwrap_or(0).min(BORDER_DESIGNS as u8);
        outfit
    }

    pub fn parse_legacy(text: &str) -> Outfit {
        let mut outfit = Outfit::NONE;
        let mut bits = text.split('.').filter_map(|w| w.parse::<u8>().ok());
        outfit.collar = bits.next().unwrap_or(0).min(COLLAR_DESIGNS as u8);
        outfit.charm_left = bits.next().unwrap_or(0).min(OLD_CHARMS);
        let tag = bits.next().unwrap_or(0).min(TAG_DESIGNS as u8);
        outfit.charm_right = if tag == 0 { 0 } else { tag + OLD_CHARMS };
        outfit.hat = bits.next().unwrap_or(0).min(HAT_DESIGNS as u8);
        outfit.clothes = bits.next().unwrap_or(0).min(CLOTH_DESIGNS as u8);
        outfit.extra = bits.next().unwrap_or(0).min(EXTRA_DESIGNS as u8);
        outfit.border = bits.next().unwrap_or(0).min(BORDER_DESIGNS as u8);
        outfit
    }
}

fn collar(parts: &mut Vec<Part>, b: &Blueprint, design: u8, hex: u32) {
    wardrobe_collars::dress(parts, b, design, hex);
}

fn hat(parts: &mut Vec<Part>, b: &Blueprint, design: u8, hex: u32) {
    wardrobe_hats::dress(parts, b, design, hex);
}

fn clothes(parts: &mut Vec<Part>, b: &Blueprint, design: u8, hex: u32) {
    wardrobe_clothes::clothes(parts, b, design, hex);
}

pub fn cloth_covers_torso(design: u8) -> bool {
    wardrobe_clothes::covers_torso(design)
}

pub fn cloth_cover_kind(design: u8) -> u8 {
    wardrobe_clothes::cover_kind(design)
}

fn extra(parts: &mut Vec<Part>, b: &Blueprint, design: u8, hex: u32) {
    wear2::extra(parts, b, design, hex);
}

fn charm_part(parts: &mut Vec<Part>, b: &Blueprint, design: u8, side: f32) {
    crate::collars::charm(parts, b, design, side);
}

pub fn charm_colour(design: u8) -> u32 {
    const HEX: [u32; CHARM_DESIGNS] = [
        0xF0D36A, 0xF2A0B0, 0xF0A45A, 0xCDB4F0, 0xF6D48A, 0xF4B6C2, 0xB7E4C7, 0xF6C7D4, 0xE4576A, 0xC9B6F0,
        CRIMSON, 0xF4B6C2, 0xF3E0C4, 0xE4574A, 0xF6E27A, 0xE8EEF6, 0xF6C7A8, 0xCDB4F0, 0xB7E4C7, 0xF7D6E4,
        0xE6C35C, 0xE4576A, 0xF0D36A, 0xE6C35C, 0xF0A45A, 0x7EB6D9, 0xF6E27A, 0xF4B6C2, 0xCDB4F0, 0xB7E4C7,
        0xF6C7D4, 0x6EB4E8, 0xC4A574, 0xA9D4F5, 0xF7D6E4, CRIMSON,
    ];
    HEX[(design.max(1) as usize - 1).min(CHARM_DESIGNS - 1)]
}

pub fn tag_colour(design: u8) -> u32 {
    const HEX: [u32; TAG_DESIGNS] = [
        0xF4B6C2, 0xF3E0C4, 0xA9D4F5, 0xF6E27A, 0xE8EEF6, 0xF6C7A8, 0xCDB4F0, 0xB7E4C7, 0xF7D6E4, 0xE6C35C,
        0xE4576A, 0xF0D36A, 0xE6C35C, 0xF0A45A, 0x7EB6D9, 0xF6E27A, 0xF4B6C2, 0xCDB4F0, 0xB7E4C7, 0xF6C7D4,
        0x6EB4E8, 0xC4A574, 0xA9D4F5, 0xF7D6E4, CRIMSON,
    ];
    HEX[(design.max(1) as usize - 1).min(TAG_DESIGNS - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;
    use crate::model::field;
    use crate::sdf::Shape;
    use crate::wear::trunk;
    use glam::Vec3;

    fn sample(part: &Part) -> (Vec3, f32) {
        match part.shape {
            Shape::Ball { c, r, .. } => (c, r.min_element()),
            Shape::Cone { a, b, ra, rb, .. } => ((a + b) * 0.5, ra.min(rb)),
            Shape::Ring { c, major, minor, .. } => (c + Vec3::X * major, minor),
        }
    }

    fn visible(species: Species, outfit: Outfit, slot: &str) {
        let b = species.blueprint();
        let bare = trunk(&b);
        let parts = outfit.parts(&b);
        assert!(!parts.is_empty(), "{} {slot} has no shape", species.id());
        let seen = parts.iter().map(|part| field(&bare, sample(part).0)).fold(f32::MIN, f32::max);
        assert!(seen > -0.01, "{} {slot} {:?} stays inside by {seen}", species.id(), outfit);
    }

    #[test]
    fn every_design_has_a_name_and_can_be_worn() {
        assert_eq!(
            COLLARS.len() + CHARMS.len() + HATS.len() + CLOTHES.len() + EXTRAS.len() + BORDERS.len(),
            194
        );
        assert_eq!(HOMES.len(), HOME_STYLES);
        for slot in Slot::ALL {
            assert_eq!(Outfit::names(slot).len(), slot.most() as usize);
            for design in 1..=slot.most() {
                let mut outfit = Outfit::NONE;
                outfit.set(slot, design);
                assert_eq!(outfit.get(slot), design);
            }
        }
        let outfit = Outfit::parse("1.2.3.4.5");
        assert_eq!(outfit.code(), "1.2.3.4.5.0.0");
        assert_eq!(Outfit::parse("1.2.3.40.20.10").hat, 40);
        assert_eq!(Outfit::parse("1.2.3.40.20.10").clothes, 20);
        assert_eq!(Outfit::parse("1.2.3.40.20.10").extra, 10);
        assert_eq!(Outfit::parse("1.2.3.40.70.10").clothes, 70);
        assert_eq!(Outfit::parse("1.2.3.40.71.10").clothes, 70);
        assert_eq!(Outfit::parse("21.11.25.41.20.11.15").border, 15);
        assert_eq!(Outfit::parse_legacy("1.2.3.4.5.0.0").code(), "1.2.14.4.5.0.0");
        assert_eq!(Outfit::parse_legacy("nope").code(), "0.0.0.0.0.0.0");
        assert_eq!(Outfit::parse("20.2.3.4.5.6").collar, 20);
        assert_eq!(COLLARS[0], "Blush Ribbon");
        assert_eq!(COLLARS[9], "Royal Gold");
        assert_eq!(COLLARS[10], "Pearl Strand");
        assert_eq!(CLOTHES[0], "Strawberry Bandana");
        assert_eq!(CLOTHES[19], "Star Pajamas");
        assert_eq!(CLOTHES[63], "Crimson Mantle");
        assert_eq!(CLOTH_HEX[63], 0x8E0E1E);
        assert_eq!(CLOTHES[69], "Nightgown");
        assert_eq!(HATS[0], "Cream Beret");
        assert_eq!(HATS[9], "Big Ribbon Bow");
        let parts =
            Outfit { collar: 1, hat: 2, clothes: 3, ..Outfit::NONE }.parts(&Species::MaineCoon.blueprint());
        assert!(parts.len() > 8);
    }

    #[test]
    fn collars_wrap_the_neck_and_clothes_and_hats_sit_outside() {
        for species in Species::ALL {
            let b = species.blueprint();
            let bare = trunk(&b);
            let neck = b.spine.neck.lerp(b.spine.atlas, 0.32);
            let hang = crate::collars::hang(&b);
            for collar in 1..=COLLAR_DESIGNS as u8 {
                let loop_of = Outfit { collar, ..Outfit::NONE }.parts(&b);
                assert!(!loop_of.is_empty(), "{} collar {collar} has no shape", species.id());
                let seen = loop_of.iter().map(|part| field(&bare, sample(part).0)).fold(f32::MIN, f32::max);
                assert!(seen > -0.02, "{} collar {collar} stays inside by {seen}", species.id());
                let near =
                    loop_of.iter().any(|part| (sample(part).0 - neck).length() < b.neck_ring * 2.6 + 0.16);
                assert!(near, "{} collar {collar} misses the neck", species.id());
                let gap = loop_of.iter().map(|part| part.shape.distance(hang)).fold(f32::MAX, f32::min);
                assert!(gap > -0.05, "{} collar {collar} swallows the charm hang by {gap}", species.id());
            }
            for clothes in 1..=CLOTH_DESIGNS as u8 {
                visible(species, Outfit { clothes, ..Outfit::NONE }, "clothes");
            }
            for hat in 1..=HAT_DESIGNS as u8 {
                visible(species, Outfit { hat, ..Outfit::NONE }, "hat");
            }
            for extra in 1..=EXTRA_DESIGNS as u8 {
                visible(species, Outfit { extra, ..Outfit::NONE }, "extra");
            }
            for charm in 1..=CHARM_DESIGNS as u8 {
                visible(species, Outfit { charm_left: charm, ..Outfit::NONE }, "charm-left");
                visible(species, Outfit { charm_right: charm, ..Outfit::NONE }, "charm-right");
            }
        }
    }

    #[test]
    fn capes_hang_behind_the_body_and_tutus_flare_at_the_waist() {
        for species in [Species::MaineCoon, Species::Bunny, Species::Shiba, Species::Birb, Species::Cat] {
            let b = species.blueprint();
            let cape = Outfit { clothes: 4, ..Outfit::NONE }.parts(&b);
            let hanging: Vec<_> = cape.iter().filter(|p| p.bone >= DRAPE).collect();
            assert!(!hanging.is_empty(), "{} cape has no hanging cloth", species.id());
            assert!(cape.iter().any(|p| p.bone == NECK), "{} cape is missing its collar clasp", species.id());
            let back = hanging.iter().map(|p| sample(p).0.x).fold(f32::MAX, f32::min);
            assert!(
                back < b.spine.waist.x - b.neck_ring * 0.35,
                "{} cape sits at {back} instead of behind the waist",
                species.id()
            );
            let tutu = Outfit { clothes: 12, ..Outfit::NONE }.parts(&b);
            let wide = tutu.iter().map(|p| sample(p).0.y.abs()).fold(0.0, f32::max);
            assert!(wide > b.neck_ring * 0.85, "{} tutu only reaches {wide}", species.id());
            let model = crate::model::Model::dressed(
                species,
                0,
                crate::wear::Accessory::None,
                Outfit { clothes: 4, ..Outfit::NONE },
                0.03,
            );
            assert!(!model.drape.triangles.is_empty(), "{} cape drape mesh is empty", species.id());
        }
    }
}
