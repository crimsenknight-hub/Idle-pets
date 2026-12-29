use pitterpat_core::gacha::{self, Pace};

fn main() {
    for (name, pace) in [("light", gacha::light()), ("typical", gacha::typical()), ("heavy", gacha::heavy())]
    {
        let runs: Vec<_> = (1..12).map(|seed| gacha::simulate(pace, 12, seed * 31)).collect();
        let mean = runs.iter().map(|s| s.days).sum::<f32>() / runs.len() as f32;
        let min = runs.iter().map(|s| s.days).fold(f32::MAX, f32::min);
        let max = runs.iter().map(|s| s.days).fold(0.0, f32::max);
        let pulls = runs.iter().map(|s| s.pulls as f32).sum::<f32>() / runs.len() as f32;
        println!(
            "{name}: {:.1}h awake + {:.1}h asleep, {:.1} pulls/day, finish {mean:.2} days (min {min:.2}, max {max:.2}), {pulls:.0} pulls, catalog {}",
            pace.awake_hours,
            pace.asleep_hours,
            pace.pulls_per_day(),
            gacha::catalog().len()
        );
        let _ = Pace { awake_hours: 0.0, asleep_hours: 0.0 };
    }
}
