#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub scale: f64,
    pub density: f64,
}

impl Screen {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }

    pub fn nearest(&self, x: f64, y: f64) -> (f64, f64) {
        (x.clamp(self.x, self.x + self.w - 1.0), y.clamp(self.y, self.y + self.h - 1.0))
    }

    fn distance(&self, x: f64, y: f64) -> f64 {
        let (nx, ny) = self.nearest(x, y);
        (nx - x).hypot(ny - y)
    }
}

fn sane(scale: f64) -> f64 {
    if scale.is_finite() && scale > 0.0 { scale.clamp(0.5, 8.0) } else { 1.0 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desk {
    pub screens: Vec<Screen>,
}

impl Desk {
    pub fn new(screens: Vec<Screen>) -> Desk {
        Desk {
            screens: screens
                .into_iter()
                .filter(|s| s.w >= 1.0 && s.h >= 1.0)
                .map(|s| Screen { scale: sane(s.scale), density: sane(s.density), ..s })
                .collect(),
        }
    }

    pub fn at(&self, x: f64, y: f64) -> Option<usize> {
        self.screens.iter().position(|s| s.contains(x, y)).or_else(|| {
            (0..self.screens.len())
                .min_by(|a, b| self.screens[*a].distance(x, y).total_cmp(&self.screens[*b].distance(x, y)))
        })
    }

    pub fn settle(&self, x: f64, y: f64) -> (f64, f64) {
        match self.at(x, y) {
            Some(i) => self.screens[i].nearest(x, y),
            None => (x, y),
        }
    }

    pub fn walk(&self, from: (f64, f64), step: (f64, f64), goal: Option<(f64, f64)>) -> (f64, f64) {
        let to = (from.0 + step.0, from.1 + step.1);
        if self.screens.is_empty() || self.screens.iter().any(|s| s.contains(to.0, to.1)) {
            return to;
        }
        let stopped = self.settle(to.0, to.1);
        let Some(goal) = goal else {
            return stopped;
        };
        let (Some(here), Some(there)) = (self.at(from.0, from.1), self.at(goal.0, goal.1)) else {
            return stopped;
        };
        if here == there {
            return stopped;
        }
        let length = step.0.hypot(step.1);
        let door = self.door(here, there, from);
        let (dx, dy) = (door.0 - from.0, door.1 - from.1);
        let left = dx.hypot(dy);
        if left <= length.max(2.0) {
            return self.landing(here, there, from);
        }
        self.settle(from.0 + dx / left * length, from.1 + dy / left * length)
    }

    fn next_screen(&self, here: usize, there: usize) -> usize {
        let n = self.screens.len();
        let mut via = vec![usize::MAX; n];
        let mut cost = vec![f64::MAX; n];
        let mut done = vec![false; n];
        cost[there] = 0.0;
        via[there] = there;
        for _ in 0..n {
            let Some(i) = (0..n)
                .filter(|i| !done[*i] && cost[*i] < f64::MAX)
                .min_by(|a, b| cost[*a].total_cmp(&cost[*b]))
            else {
                break;
            };
            done[i] = true;
            for j in 0..n {
                let hop = cost[i] + 1.0 + self.gap(i, j) * 10.0;
                if hop < cost[j] {
                    cost[j] = hop;
                    via[j] = i;
                }
            }
        }
        via[here]
    }

    fn gap(&self, a: usize, b: usize) -> f64 {
        let (a, b) = (self.screens[a], self.screens[b]);
        let dx = (b.x - (a.x + a.w)).max(a.x - (b.x + b.w)).max(0.0);
        let dy = (b.y - (a.y + a.h)).max(a.y - (b.y + b.h)).max(0.0);
        dx.hypot(dy)
    }

    fn landing(&self, here: usize, there: usize, from: (f64, f64)) -> (f64, f64) {
        let next = self.screens[self.next_screen(here, there)];
        next.nearest(from.0, from.1)
    }

    fn door(&self, here: usize, there: usize, from: (f64, f64)) -> (f64, f64) {
        let landing = self.landing(here, there, from);
        self.screens[here].nearest(landing.0, landing.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(x: f64, y: f64, w: f64, h: f64, scale: f64) -> Screen {
        Screen { x, y, w, h, scale, density: 1.0 }
    }

    fn journey(desk: &Desk, from: (f64, f64), goal: (f64, f64)) -> (f64, f64) {
        let mut at = from;
        for _ in 0..6000 {
            let (dx, dy) = (goal.0 - at.0, goal.1 - at.1);
            let d = dx.hypot(dy);
            if d < 6.0 {
                break;
            }
            at = desk.walk(at, (dx / d * 5.0, dy / d * 5.0), Some(goal));
            assert!(desk.screens.iter().any(|s| s.contains(at.0, at.1)), "walked off every screen at {at:?}");
        }
        at
    }

    fn assert_connected(desk: &Desk) {
        for a in &desk.screens {
            for b in &desk.screens {
                for (fx, fy) in [(0.03, 0.03), (0.97, 0.03), (0.03, 0.97), (0.97, 0.97), (0.5, 0.5)] {
                    let from = (a.x + a.w * 0.5, a.y + a.h * 0.5);
                    let goal = (b.x + b.w * fx, b.y + b.h * fy);
                    let end = journey(desk, from, goal);
                    assert!(
                        (end.0 - goal.0).hypot(end.1 - goal.1) < 12.0,
                        "stuck at {end:?} on the way from {from:?} to {goal:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn side_by_side_with_different_heights_and_scales() {
        assert_connected(&Desk::new(vec![
            screen(0.0, 0.0, 3840.0, 2160.0, 2.0),
            screen(3840.0, 900.0, 1920.0, 1080.0, 1.0),
        ]));
    }

    #[test]
    fn screens_left_of_and_above_the_origin() {
        assert_connected(&Desk::new(vec![
            screen(0.0, 0.0, 1920.0, 1080.0, 1.0),
            screen(-2560.0, -300.0, 2560.0, 1440.0, 1.25),
            screen(200.0, -1080.0, 1920.0, 1080.0, 1.5),
        ]));
    }

    #[test]
    fn portrait_neighbours_and_an_l_shape() {
        assert_connected(&Desk::new(vec![
            screen(0.0, 0.0, 1080.0, 1920.0, 1.0),
            screen(1080.0, 1500.0, 2560.0, 1440.0, 1.0),
            screen(3640.0, 0.0, 1080.0, 1920.0, 1.0),
        ]));
    }

    #[test]
    fn screens_touching_only_at_a_corner_or_not_at_all() {
        assert_connected(&Desk::new(vec![
            screen(0.0, 0.0, 1920.0, 1080.0, 1.0),
            screen(1920.0, 1080.0, 1920.0, 1080.0, 1.0),
            screen(4100.0, 0.0, 1280.0, 800.0, 1.0),
        ]));
    }

    #[test]
    fn a_pet_on_an_unplugged_screen_moves_to_the_nearest_one() {
        let desk = Desk::new(vec![screen(0.0, 0.0, 1920.0, 1080.0, 1.0)]);
        assert_eq!(desk.settle(3000.0, 500.0), (1919.0, 500.0));
        assert_eq!(desk.settle(-50.0, 9000.0), (0.0, 1079.0));
    }

    #[test]
    fn mirrored_screens_do_not_confuse_it() {
        let s = screen(0.0, 0.0, 1920.0, 1080.0, 1.0);
        assert_connected(&Desk::new(vec![s, s]));
    }

    #[test]
    fn nonsense_screens_are_ignored() {
        let desk = Desk::new(vec![screen(0.0, 0.0, 0.0, 0.0, 1.0), screen(0.0, 0.0, 800.0, 600.0, f64::NAN)]);
        assert_eq!(desk.screens.len(), 1);
        assert_eq!(desk.screens[0].scale, 1.0);
    }

    #[test]
    fn no_screens_at_all_is_survivable() {
        let desk = Desk::default();
        assert_eq!(desk.walk((5.0, 5.0), (1.0, 0.0), Some((9.0, 9.0))), (6.0, 5.0));
        assert_eq!(desk.at(0.0, 0.0), None);
    }
}
