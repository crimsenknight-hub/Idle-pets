pub const AUTO_REFILL: bool = true;
pub const BOWL_MEAL: f32 = 0.34;
pub const BOWL_LOW: f32 = 0.36;

pub fn tend_bowl(fill: f32) -> f32 {
    let fill = if fill.is_finite() { fill.clamp(0.0, 1.0) } else { 1.0 };
    if AUTO_REFILL && fill < BOWL_LOW { 1.0 } else { fill }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Needs {
    pub hunger: f32,
    pub thirst: f32,
    pub energy: f32,
    pub clean: f32,
    pub joy: f32,
}

impl Default for Needs {
    fn default() -> Self {
        Needs { hunger: 0.82, thirst: 0.84, energy: 0.78, clean: 0.88, joy: 0.8 }
    }
}

impl Needs {
    pub fn drift(&mut self, seconds: f32) {
        let hours = seconds / 3600.0;
        self.hunger = (self.hunger - hours * 0.18).max(0.18);
        self.thirst = (self.thirst - hours * 0.22).max(0.18);
        self.energy = (self.energy - hours * 0.12).max(0.22);
        self.clean = (self.clean - hours * 0.08).max(0.28);
        self.joy = (self.joy - hours * 0.10).max(0.24);
    }

    pub fn feed(&mut self) {
        self.hunger = (self.hunger + 0.34).min(1.0);
        self.joy = (self.joy + 0.06).min(1.0);
    }

    pub fn drink(&mut self) {
        self.thirst = (self.thirst + 0.38).min(1.0);
    }

    pub fn treat(&mut self) {
        self.hunger = (self.hunger + 0.12).min(1.0);
        self.joy = (self.joy + 0.16).min(1.0);
    }

    pub fn brush(&mut self, seconds: f32) {
        self.clean = (self.clean + seconds * 0.08).min(1.0);
        self.joy = (self.joy + seconds * 0.05).min(1.0);
    }

    pub fn bathe(&mut self) {
        self.clean = 1.0;
        self.joy = (self.joy + 0.08).min(1.0);
    }

    pub fn pet(&mut self) {
        self.joy = (self.joy + 0.10).min(1.0);
    }

    pub fn rest(&mut self, seconds: f32) {
        self.energy = (self.energy + seconds * 0.01).min(1.0);
    }

    pub fn mood(&self) -> f32 {
        (self.hunger + self.thirst + self.energy + self.clean + self.joy) / 5.0
    }

    pub fn lowest(&self) -> f32 {
        self.hunger.min(self.thirst).min(self.energy).min(self.clean).min(self.joy)
    }

    pub fn render(&self) -> String {
        format!(
            "hunger = {:.3}\nthirst = {:.3}\nenergy = {:.3}\nclean = {:.3}\njoy = {:.3}\n",
            self.hunger, self.thirst, self.energy, self.clean, self.joy
        )
    }

    pub fn parse(text: &str) -> Needs {
        let mut needs = Needs::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let Ok(v) = value.trim().parse::<f32>() else { continue };
            if !v.is_finite() {
                continue;
            }
            let v = v.clamp(0.18, 1.0);
            match key.trim() {
                "hunger" => needs.hunger = v,
                "thirst" => needs.thirst = v,
                "energy" => needs.energy = v,
                "clean" => needs.clean = v,
                "joy" => needs.joy = v,
                _ => {}
            }
        }
        needs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_drift_slowly_and_never_empty() {
        let mut needs = Needs::default();
        needs.drift(6.0 * 3600.0);
        assert!(needs.lowest() >= 0.18);
        assert!(needs.hunger < 0.82);
        needs.feed();
        needs.drink();
        needs.treat();
        needs.brush(4.0);
        needs.bathe();
        needs.pet();
        assert!(needs.hunger <= 1.0 && needs.joy <= 1.0);
    }

    #[test]
    fn needs_round_trip() {
        let needs = Needs { hunger: 0.4, thirst: 0.5, energy: 0.6, clean: 0.7, joy: 0.55 };
        assert_eq!(Needs::parse(&needs.render()), needs);
    }

    #[test]
    fn bowls_refill_before_they_run_low_when_auto_refill_is_on() {
        const { assert!(AUTO_REFILL) };
        const { assert!(BOWL_LOW > BOWL_MEAL) };
        assert_eq!(tend_bowl(1.0), 1.0);
        assert_eq!(tend_bowl(0.66), 0.66);
        assert_eq!(tend_bowl(BOWL_LOW), BOWL_LOW);
        assert_eq!(tend_bowl(BOWL_LOW - 0.01), 1.0);
        assert_eq!(tend_bowl(0.0), 1.0);
        assert_eq!(tend_bowl(f32::NAN), 1.0);
        let after_meal = tend_bowl((1.0 - BOWL_MEAL).max(0.0));
        assert!(after_meal > 0.05);
        let after_two = tend_bowl((after_meal - BOWL_MEAL).max(0.0));
        assert_eq!(after_two, 1.0);
    }
}
