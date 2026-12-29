use super::*;

pub fn blueprint() -> Blueprint {
    mainecoon::kitten()
}

pub const HABITS: Habits = Habits {
    name: "Maine Coon kitten",
    ground: "#f0d7a8",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Leaves, wide: 0.28 },
    moves: mainecoon::HABITS.moves,
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    mainecoon::perform(mood, c, a);
    let hop = wave(c.t, 1.6);
    a.posture.lift += 0.03 * hop.max(0.0);
    a.posture.head_roll += 0.08 * hop;
    a.posture.tail_sway += 0.12;
    if mood == Mood::Idle {
        a.posture.ear_pitch = [0.12, -0.04];
    }
}
