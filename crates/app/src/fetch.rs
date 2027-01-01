use crate::desk::Desk;
use crate::settings::Settings;
use pitterpat_core::moves::Mood;
use pitterpat_core::pet::Pet;
use pitterpat_core::yard::Layer;

#[derive(Clone, Debug)]
pub struct Fetch {
    ball: Option<(f64, f64)>,
    vel: (f64, f64),
    toys: [pitterpat_core::toys::Body; pitterpat_core::toys::COUNT],
    live: u16,
    held: bool,
    last: Option<(f64, f64)>,
    carrying: bool,
    stored: bool,
    dpi: f32,
    pet_px: f32,
    scale_seen: f32,
    press_from: Option<(f64, f64)>,
    holding: Option<usize>,
    trail: [(f64, f64, f32); 8],
    trail_len: usize,
    still: f32,
    seed: u32,
    playing: Option<usize>,
    act: ToyPlay,
    bats_left: u8,
    carried: Option<usize>,
    session: bool,
    pause: f32,
    last_toy: Option<usize>,
    heard_click: bool,
    toy_screen: Option<usize>,
    toy_cool: [f32; pitterpat_core::toys::COUNT],
    session_left: f32,
    session_span: f32,
    nap_left: f32,
    nap_span: f32,
    home_nap: bool,
    home_walk: bool,
    click_gap: f32,
    armed_click: bool,
    doubled: bool,
    nap_after_watch: bool,
    throw_play: bool,
    home_after: bool,
    commit_in: f32,
    play_beat: f32,
    windup: f32,
    stuck_for: f32,
    best_gap: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToyPlay {
    Idle,
    Go,
    Bat,
    Hard,
    Pounce,
}

impl Fetch {
    pub fn new() -> Fetch {
        Fetch {
            ball: None,
            vel: (0.0, 0.0),
            toys: [pitterpat_core::toys::Body::spawn(1, pitterpat_core::glam::Vec2::ZERO);
                pitterpat_core::toys::COUNT],
            live: 0,
            held: false,
            last: None,
            carrying: false,
            stored: true,
            dpi: 1.0,
            pet_px: 96.0,
            scale_seen: 0.0,
            press_from: None,
            holding: None,
            trail: [(0.0, 0.0, 0.0); 8],
            trail_len: 0,
            still: 0.0,
            seed: 1,
            playing: None,
            act: ToyPlay::Idle,
            bats_left: 0,
            carried: None,
            session: false,
            pause: 0.0,
            last_toy: None,
            heard_click: false,
            toy_screen: None,
            toy_cool: [0.0; pitterpat_core::toys::COUNT],
            session_left: 0.0,
            session_span: 0.0,
            nap_left: 0.0,
            nap_span: 0.0,
            home_nap: false,
            home_walk: false,
            click_gap: 2.0,
            armed_click: false,
            doubled: false,
            nap_after_watch: false,
            throw_play: false,
            home_after: false,
            commit_in: 0.0,
            play_beat: 0.0,
            windup: 0.0,
            stuck_for: 0.0,
            best_gap: f32::MAX,
        }
    }

    pub fn hear_click(&mut self, clicked: bool, elapsed: f32) {
        self.heard_click = clicked;
        self.click_gap += elapsed.max(0.0);
        if clicked {
            self.doubled = self.armed_click && self.click_gap <= 1.0;
            self.armed_click = true;
            self.click_gap = 0.0;
        }
    }

    pub fn doubled_click(&self) -> bool {
        self.doubled
    }

    pub fn play_session(&self) -> bool {
        self.session
    }

    pub fn set_dpi(&mut self, dpi: f32) {
        self.dpi = if dpi.is_finite() && dpi > 0.0 { dpi.clamp(0.5, 8.0) } else { 1.0 };
    }

    pub fn set_pet_px(&mut self, reach: f64) {
        self.pet_px = if reach.is_finite() && reach > 1.0 { reach as f32 } else { 96.0 };
    }

    #[cfg(test)]
    pub fn busy(&self) -> bool {
        !self.stored || self.held || self.carrying
    }

    #[cfg(test)]
    pub fn toy_live(&self, index: usize) -> bool {
        self.live & (1 << index) != 0
    }

    #[cfg(test)]
    pub fn toy_asleep(&self, index: usize) -> bool {
        self.toys[index].asleep
    }

    #[cfg(test)]
    pub fn toy_centre(&self, index: usize) -> (f32, f32) {
        let at = self.toys[index].centre();
        (at.x, at.y)
    }

    pub fn toy_in_hand(&self) -> bool {
        self.holding.is_some() || self.held
    }

    pub fn blocks_click(&self, settings: &Settings, pointer: Option<(f64, f64)>) -> bool {
        if !toys_shown(settings) || settings.paused {
            return false;
        }
        let Some(p) = pointer else {
            return false;
        };
        self.holding.is_some() || self.held || self.hits_toy(settings, p)
    }

    pub fn catches_pointer(&self, settings: &Settings, pointer: Option<(f64, f64)>) -> bool {
        toys_shown(settings)
            && !settings.paused
            && (self.holding.is_some() || pointer.is_some_and(|p| self.hits_toy(settings, p)))
    }

    fn hits_toy(&self, settings: &Settings, pointer: (f64, f64)) -> bool {
        let scale = self.toy_scale(settings);
        let at = pitterpat_core::glam::vec2(pointer.0 as f32, pointer.1 as f32);
        (0..pitterpat_core::toys::COUNT).any(|i| self.live & (1 << i) != 0 && self.toys[i].covers(at, scale))
    }

    fn hits_ball(&self, settings: &Settings, pointer: (f64, f64)) -> bool {
        self.live & 1 != 0
            && self.toys[0].covers(
                pitterpat_core::glam::vec2(pointer.0 as f32, pointer.1 as f32),
                self.toy_scale(settings),
            )
    }

    pub fn draw_toys(&self, layer: &mut Layer, settings: &Settings, origin: (f64, f64)) {
        if !toys_shown(settings) || settings.paused {
            return;
        }
        let local =
            |p: (f64, f64)| pitterpat_core::glam::vec2((p.0 - origin.0) as f32, (p.1 - origin.1) as f32);
        for i in 0..pitterpat_core::toys::COUNT {
            if self.live & (1 << i) != 0 && self.carried != Some(i) {
                let mut shown = self.toys[i];
                let centre = shown.centre();
                let shift = local((f64::from(centre.x), f64::from(centre.y))) - centre;
                for blob in &mut shown.blobs {
                    *blob += shift;
                }
                shown.paint(layer, self.toy_scale(settings));
            }
        }
    }

    pub fn toys_out(&self) -> bool {
        self.live != 0
    }

    pub fn toy_mark(&self) -> String {
        let mut mark = format!("{:x}:{:.3}", self.live, self.scale_seen);
        for i in 0..pitterpat_core::toys::COUNT {
            if self.live & (1 << i) != 0 {
                let at = self.toys[i].centre();
                mark.push_str(&format!(":{:.0},{:.0}", at.x, at.y));
            }
        }
        mark
    }

    pub fn toy_monitor<'a>(
        &self,
        desk: &'a Desk,
        settings: &Settings,
        pet_at: (f64, f64),
    ) -> Option<&'a crate::desk::Screen> {
        let index = self.screen_index(desk, settings, pet_at);
        desk.screens.get(index)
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
        let clicked = self.heard_click;
        self.heard_click = false;
        if !toys_shown(settings) || settings.paused || pet.hidden() {
            self.held = false;
            self.holding = None;
            self.carrying = false;
            self.session = false;
            self.pause = 0.0;
            self.nap_left = 0.0;
            self.home_nap = false;
            self.home_walk = false;
            self.throw_play = false;
            self.home_after = false;
            if !self.stored {
                self.store(settings);
            }
            self.live = 0;
            pet.hold_for_play(false);
            pet.go_for(None);
            return;
        }
        let dt = elapsed.max(0.0) as f64;
        for cool in &mut self.toy_cool {
            *cool = (*cool - elapsed.max(0.0)).max(0.0);
        }
        self.set_pet_px(reach);
        let scale = self.toy_scale(settings);
        if self.scale_seen > 0.0 && (self.scale_seen - scale).abs() > 0.0001 {
            self.fit_scale(self.scale_seen, scale, desk);
        }
        self.scale_seen = scale;
        self.sync_toys(settings, pet_at, desk);
        if settings.toys_out & 1 != 0 && self.stored && self.live & 1 != 0 {
            let at = self.toys[0].centre();
            self.ball = Some((f64::from(at.x), f64::from(at.y)));
            self.stored = false;
        }
        self.keep_toy_screen(settings, pet_at, desk, pointer, held);
        if settings.toys_out & 1 == 0 {
            self.held = false;
            self.stored = true;
            self.carrying = false;
            self.ball = None;
        }
        self.note_pointer(pointer, elapsed);
        self.carry_toy(settings, pointer, held, dt as f32);
        self.settle_toys(settings, pet_at, desk, dt as f32);
        self.playtime(settings, pet, pet_at, pointer, clicked, reach, elapsed, desk);
        if held && let Some(p) = pointer {
            let grab_at = p;
            let dragged = true;
            if !self.held && dragged && self.hits_ball(settings, grab_at) {
                self.held = true;
                self.stored = false;
                self.carrying = false;
                self.ball = Some(p);
                self.vel = (0.0, 0.0);
            }
            if self.held {
                if let Some(prev) = self.last {
                    self.vel = ((p.0 - prev.0) / dt.max(0.008), (p.1 - prev.1) / dt.max(0.008));
                }
                self.ball = Some(p);
                self.live |= 1;
                self.toys[0] =
                    pitterpat_core::toys::Body::spawn(1, pitterpat_core::glam::vec2(p.0 as f32, p.1 as f32));
            }
        } else {
            self.press_from = None;
        }
        if !held && self.held {
            self.held = false;
            if let Some(p) = pointer {
                self.ball = Some(p);
                self.toys[0] =
                    pitterpat_core::toys::Body::spawn(1, pitterpat_core::glam::vec2(p.0 as f32, p.1 as f32));
            }
            self.begin_play(settings, 0);
            self.toys[0].wide = true;
            let speed = self.vel.0.hypot(self.vel.1);
            if speed < 40.0 {
                self.vel = (0.0, 0.0);
            } else {
                let cap = 900.0;
                if speed > cap {
                    self.vel = (self.vel.0 * cap / speed, self.vel.1 * cap / speed);
                }
            }
            self.toys[0].throw(pitterpat_core::glam::vec2(self.vel.0 as f32, self.vel.1 as f32));
        }
        self.keep_toy_screen(settings, pet_at, desk, pointer, held);
        self.last = pointer;
        let toy_scale = self.toy_scale(settings);
        let desk_panes = desk.map(panes_of).unwrap_or_default();
        let toy_panes = self.toy_walls(desk, settings, pet_at, &desk_panes);
        if settings.toys_out & 1 != 0
            && !self.held
            && !self.stored
            && !self.carrying
            && self.carried != Some(0)
            && let Some(ball) = self.ball.as_mut()
        {
            if self.live & 1 == 0 {
                self.live |= 1;
                self.toys[0] = pitterpat_core::toys::Body::spawn(
                    1,
                    pitterpat_core::glam::vec2(ball.0 as f32, ball.1 as f32),
                );
            }
            let floor = desk
                .and_then(|desk| desk.at(ball.0, ball.1).map(|i| desk.screens[i]))
                .map(|screen| (screen.y + screen.h - 8.0) as f32)
                .unwrap_or(pet_at.1 as f32);
            let panes = toy_panes.clone();
            if panes.is_empty() {
                self.toys[0].step(
                    dt as f32,
                    &[pitterpat_core::toys::Pane {
                        left: -4000.0,
                        top: -4000.0,
                        right: 8000.0,
                        bottom: floor,
                    }],
                    toy_scale,
                );
            } else {
                self.toys[0].step(dt as f32, &panes, toy_scale);
                self.toys[0].keep_in(&panes);
            }
            let at = self.toys[0].centre();
            *ball = (f64::from(at.x), f64::from(at.y));
            self.vel = (f64::from(self.toys[0].vel[0].x), f64::from(self.toys[0].vel[0].y));
        }
        if self.session && self.live & 1 != 0 {
            let at = self.toys[0].centre();
            self.ball = Some((f64::from(at.x), f64::from(at.y)));
        }
        if let (Some(p), Some(prev)) = (pointer, self.last)
            && !held
        {
            let flick = ((p.0 - prev.0) / dt.max(0.008), (p.1 - prev.1) / dt.max(0.008));
            if flick.0.hypot(flick.1) > 80.0 {
                for i in 0..pitterpat_core::toys::COUNT {
                    if self.live & (1 << i) != 0 {
                        self.toys[i].shove(
                            pitterpat_core::glam::vec2(p.0 as f32, p.1 as f32),
                            pitterpat_core::glam::vec2(flick.0 as f32, flick.1 as f32),
                            toy_scale,
                        );
                        self.toys[i].wide = true;
                    }
                }
            }
        }
    }

    fn sync_toys(&mut self, settings: &Settings, pet_at: (f64, f64), desk: Option<&Desk>) {
        let pet = settings.look.species.id();
        let mut want = 0u16;
        for kind in 1..=pitterpat_core::toys::COUNT as u8 {
            let owned = !settings.gacha || settings.hoard.owns_toy(pet, kind);
            if owned && settings.toys_out & (1 << (kind - 1)) != 0 {
                want |= 1 << (kind - 1);
            }
        }
        let home = nest(settings, pet_at);
        let panes = desk.map(panes_of).unwrap_or_default();
        let scale = self.toy_scale(settings);
        for i in 0..pitterpat_core::toys::COUNT {
            let bit = 1 << i;
            if want & bit != 0 && self.live & bit == 0 {
                let spread = 34.0 + 8.0 * i as f64;
                let angle = i as f64 * 0.9;
                let mut at = pitterpat_core::glam::vec2(
                    (home.0 + spread * angle.cos()) as f32,
                    (home.1 + 18.0 + spread * angle.sin() * 0.45) as f32,
                );
                let reach = pitterpat_core::toys::Body::spawn(i as u8 + 1, at).radius(scale) + 4.0;
                if let Some(pane) = panes.iter().find(|pane| pane.contains(at.x, at.y)).or(panes.first()) {
                    at.x = at.x.clamp(pane.left + reach, pane.right - reach);
                    at.y = at.y.clamp(pane.top + reach, pane.bottom - reach);
                }
                self.toys[i] = pitterpat_core::toys::Body::spawn(i as u8 + 1, at);
                self.toys[i].rest();
                self.live |= bit;
            } else if want & bit == 0 {
                self.live &= !bit;
                if self.holding == Some(i) {
                    self.holding = None;
                }
            }
        }
    }

    fn note_pointer(&mut self, pointer: Option<(f64, f64)>, elapsed: f32) {
        for sample in &mut self.trail {
            sample.2 += elapsed.max(0.0);
        }
        let Some(p) = pointer else {
            return;
        };
        if self.trail_len < self.trail.len() {
            self.trail_len += 1;
        }
        let last = self.trail.len() - 1;
        self.trail.copy_within(0..last, 1);
        self.trail[0] = (p.0, p.1, 0.0);
    }

    fn fling(&self) -> (f64, f64) {
        let mut recent: Vec<_> =
            self.trail.iter().copied().take(self.trail_len).filter(|sample| sample.2 <= 0.25).collect();
        if recent.len() < 2 {
            recent = self.trail.iter().copied().take(self.trail_len.min(2)).collect();
        }
        if recent.len() < 2 {
            return (0.0, 0.0);
        }
        let newest = recent[0];
        let oldest = recent[recent.len() - 1];
        let dt = (newest.2 - oldest.2).abs().max(0.016) as f64;
        let mut vel = ((newest.0 - oldest.0) / dt, (newest.1 - oldest.1) / dt);
        let speed = vel.0.hypot(vel.1);
        if speed > 1500.0 {
            vel = (vel.0 * 1500.0 / speed, vel.1 * 1500.0 / speed);
        }
        vel
    }

    pub fn toys_busy(&self) -> bool {
        self.holding.is_some()
            || self.held
            || self.carried.is_some()
            || (self.session && self.pause <= 0.0)
            || (0..pitterpat_core::toys::COUNT).any(|i| self.live & (1 << i) != 0 && !self.toys[i].asleep)
    }

    pub fn carried_toy(&self) -> Option<pitterpat_core::toys::Body> {
        self.carried.filter(|i| self.live & (1 << i) != 0).map(|i| self.toys[i])
    }

    #[cfg(test)]
    pub fn play_act(&self) -> &'static str {
        match self.act {
            ToyPlay::Idle => "idle",
            ToyPlay::Go => "go",
            ToyPlay::Bat => "bat",
            ToyPlay::Hard => "hard",
            ToyPlay::Pounce => "pounce",
        }
    }

    #[cfg(test)]
    pub fn in_session(&self) -> bool {
        self.session
    }

    #[cfg(test)]
    pub fn committed(&self) -> bool {
        matches!(self.act, ToyPlay::Go | ToyPlay::Bat | ToyPlay::Hard | ToyPlay::Pounce)
    }

    #[cfg(test)]
    pub fn session_span(&self) -> f32 {
        self.session_span
    }

    #[cfg(test)]
    pub fn nap_span(&self) -> f32 {
        self.nap_span
    }

    #[cfg(test)]
    pub fn set_session_left(&mut self, secs: f32) {
        self.session_left = secs;
    }

    #[cfg(test)]
    pub fn session_left(&self) -> f32 {
        self.session_left
    }

    fn roll(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed
    }

    fn carry_toy(&mut self, settings: &Settings, pointer: Option<(f64, f64)>, held: bool, dt: f32) {
        let Some(p) = pointer else {
            return;
        };
        if held && self.holding.is_none() && !self.held && self.hits_toy(settings, p) {
            let scale = self.toy_scale(settings);
            let at = pitterpat_core::glam::vec2(p.0 as f32, p.1 as f32);
            self.holding = (0..pitterpat_core::toys::COUNT)
                .rev()
                .find(|i| self.live & (1 << i) != 0 && self.toys[*i].covers(at, scale));
        }
        if let Some(i) = self.holding {
            if held {
                self.toys[i].drag_to(pitterpat_core::glam::vec2(p.0 as f32, p.1 as f32), dt.max(0.001));
            } else {
                let vel = self.fling();
                self.toys[i].throw(pitterpat_core::glam::vec2(vel.0 as f32, vel.1 as f32));
                self.begin_play(settings, i);
                self.holding = None;
            }
        }
    }

    fn begin_play(&mut self, settings: &Settings, index: usize) {
        if settings.roam == crate::settings::MoveMode::Focus {
            return;
        }
        self.last_toy = Some(index);
        self.carried = None;
        if self.session {
            return;
        }
        self.throw_play = true;
        self.home_after = false;
        self.session = true;
        self.session_span = self.span(10.0, 60.0);
        self.session_left = self.session_span;
        self.pause = 0.0;
        self.playing = Some(index);
        self.act = ToyPlay::Go;
        self.bats_left = 0;
        self.commit_in = 0.0;
        self.nap_left = 0.0;
        self.home_nap = false;
        self.home_walk = false;
        self.nap_after_watch = false;
    }

    fn choose_play(&mut self, settings: &Settings, index: usize) {
        self.roll();
        self.act = if self.toy_at_home(settings, index) {
            ToyPlay::Hard
        } else {
            match self.seed % 3 {
                0 => ToyPlay::Bat,
                1 => ToyPlay::Hard,
                _ => ToyPlay::Pounce,
            }
        };
        self.bats_left = if self.act == ToyPlay::Bat { 3 } else { 0 };
    }

    fn span(&mut self, low: f32, high: f32) -> f32 {
        self.roll();
        low + (self.seed % 1000) as f32 / 999.0 * (high - low)
    }

    fn toy_at_home(&self, settings: &Settings, index: usize) -> bool {
        let Some(home) = settings.shown_home() else {
            return false;
        };
        let at = self.toys[index].centre();
        let scale = pitterpat_core::homes::bed_scale_for(self.pet_px);
        let reach = f64::from(pitterpat_core::homes::reach(settings.home_style, scale));
        (f64::from(at.x) - home.0).hypot(f64::from(at.y) - home.1) < reach
    }

    fn hold_carried(&mut self, _pet: &Pet, _pet_at: (f64, f64)) {
        let Some(i) = self.carried else {
            return;
        };
        self.toys[i].vel = [pitterpat_core::glam::Vec2::ZERO; pitterpat_core::toys::BLOBS];
        self.toys[i].wide = true;
    }

    fn drop_carried(&mut self, at: (f64, f64)) {
        let Some(i) = self.carried.take() else {
            return;
        };
        let mouth = pitterpat_core::glam::vec2(at.0 as f32, at.1 as f32);
        let shift = mouth - self.toys[i].centre();
        for blob in &mut self.toys[i].blobs {
            *blob += shift;
        }
        self.toys[i].vel = [pitterpat_core::glam::Vec2::ZERO; pitterpat_core::toys::BLOBS];
        self.toys[i].asleep = true;
        self.toys[i].wide = false;
        if i == 0 {
            self.ball = Some(at);
            self.vel = (0.0, 0.0);
        }
        self.toy_cool[i] = 4.0;
    }

    fn end_session(&mut self, pet: &mut Pet, pet_at: (f64, f64)) {
        if self.carried.is_some() {
            self.drop_carried(pet_at);
        }
        self.session = false;
        self.throw_play = false;
        self.pause = 0.0;
        self.playing = None;
        self.act = ToyPlay::Idle;
        self.bats_left = 0;
        self.commit_in = 0.0;
        self.windup = 0.0;
        self.stuck_for = 0.0;
        pet.hold_for_play(false);
        if !self.carrying {
            pet.go_for(None);
        }
    }

    fn pick_toy(&mut self, settings: &Settings, pet_at: (f64, f64)) -> Option<usize> {
        let mut choices: Vec<usize> = (0..pitterpat_core::toys::COUNT)
            .filter(|i| {
                self.live & (1 << i) != 0
                    && self.carried != Some(*i)
                    && (self.session || self.toy_cool[*i] <= 0.0)
            })
            .collect();
        if choices.is_empty() {
            return self.nearest_toy(settings, pet_at);
        }
        if let Some(last) = self.last_toy
            && choices.len() > 1
        {
            choices.retain(|i| *i != last);
        }
        self.roll();
        Some(choices[self.seed as usize % choices.len()])
    }

    #[allow(clippy::too_many_arguments)]
    fn play_step(
        &mut self,
        settings: &Settings,
        pet: &mut Pet,
        pet_at: (f64, f64),
        _pointer: Option<(f64, f64)>,
        reach: f64,
    ) -> bool {
        let Some(i) = self.playing.filter(|i| self.live & (1 << i) != 0) else {
            return true;
        };
        if self.carried.is_some() {
            self.hold_carried(pet, pet_at);
        }
        let scale = self.toy_scale(settings);
        let at = self.toys[i].centre();
        let spot = (f64::from(at.x), f64::from(at.y));
        let near_toy = self.can_touch(pet_at, spot, scale);
        match self.act {
            ToyPlay::Go => {
                pet.go_for(Some(ground(spot, pet_at, reach)));
                if near_toy {
                    self.choose_play(settings, i);
                    if self.act == ToyPlay::Pounce {
                        self.windup = 0.45;
                    }
                }
                false
            }
            ToyPlay::Bat => {
                pet.go_for(Some(ground(spot, pet_at, reach)));
                if near_toy && self.bats_left > 0 {
                    pet.swat_at(ground(spot, pet_at, reach));
                    let away = pitterpat_core::glam::vec2(at.x - pet_at.0 as f32, at.y - pet_at.1 as f32);
                    let away =
                        if away.length() < 1.0 { pitterpat_core::glam::Vec2::X } else { away.normalize() };
                    self.toys[i].shove(at, away * 180.0, scale);
                    self.toys[i].wide = false;
                    self.bats_left -= 1;
                }
                self.bats_left == 0
            }
            ToyPlay::Hard => {
                pet.go_for(Some(ground(spot, pet_at, reach)));
                if near_toy {
                    pet.swat_at(ground(spot, pet_at, reach));
                    let away = pitterpat_core::glam::vec2(at.x - pet_at.0 as f32, at.y - pet_at.1 as f32);
                    let away =
                        if away.length() < 1.0 { pitterpat_core::glam::Vec2::X } else { away.normalize() };
                    self.toys[i].throw(away * 980.0);
                    true
                } else {
                    false
                }
            }
            ToyPlay::Pounce => {
                pet.go_for(Some(ground(spot, pet_at, reach)));
                if self.windup > 0.0 {
                    false
                } else if near_toy {
                    pet.swat_at(ground(spot, pet_at, reach));
                    let away = pitterpat_core::glam::vec2(at.x - pet_at.0 as f32, at.y - pet_at.1 as f32);
                    let away =
                        if away.length() < 1.0 { pitterpat_core::glam::Vec2::X } else { away.normalize() };
                    self.toys[i].shove(at, away * 320.0, scale);
                    true
                } else {
                    false
                }
            }
            ToyPlay::Idle => true,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn playtime(
        &mut self,
        settings: &Settings,
        pet: &mut Pet,
        pet_at: (f64, f64),
        pointer: Option<(f64, f64)>,
        _clicked: bool,
        reach: f64,
        elapsed: f32,
        desk: Option<&Desk>,
    ) {
        let moved = match (pointer, self.last) {
            (Some(now), Some(was)) => (now.0 - was.0).hypot(now.1 - was.1) > 2.0,
            _ => false,
        };
        if moved {
            self.still = 0.0;
        } else {
            self.still += elapsed.max(0.0);
        }
        let doubled = self.doubled;
        self.doubled = false;
        if settings.roam == crate::settings::MoveMode::Focus {
            if self.session {
                self.end_session(pet, pet_at);
            }
            self.nap_left = 0.0;
            self.commit_in = 0.0;
            self.throw_play = false;
            self.home_after = false;
            pet.hold_for_play(false);
            pet.go_for(None);
            return;
        }
        if settings.roam.follows() {
            self.nap_left = 0.0;
            if self.session {
                self.session_left = (self.session_left - elapsed.max(0.0)).max(0.0);
                if doubled || self.live == 0 || self.session_left <= 0.0 {
                    self.end_session(pet, pet_at);
                    pet.go_for(None);
                    return;
                }
                if self.holding.is_some() || self.held {
                    pet.hold_for_play(true);
                    return;
                }
            } else {
                pet.hold_for_play(false);
                pet.go_for(None);
                return;
            }
        } else {
            let watching = settings.roam == crate::settings::MoveMode::Stay && pet.watching_home();
            let throwing = self.throw_play || self.toy_in_hand();
            if watching && !throwing {
                pet.hold_for_play(false);
                pet.go_for(None);
                pet.leave_bed();
                if self.session {
                    self.end_session(pet, pet_at);
                    self.nap_after_watch = true;
                }
                return;
            }
            if self.nap_after_watch {
                pet.hold_for_play(false);
                self.nap_after_watch = false;
                self.begin_nap(pet);
                return;
            }
            if self.nap_left > 0.0 {
                pet.hold_for_play(false);
                self.nap_left = (self.nap_left - elapsed.max(0.0)).max(0.0);
                if self.nap_left > 0.0 {
                    if pet.walking_to_bed() {
                        self.home_walk = true;
                    } else if self.home_walk {
                        self.home_nap = true;
                    }
                    if self.session {
                        pet.leave_bed();
                    } else if !(self.home_nap && pet.wants_bowl())
                        && !pet.walking_to_bed()
                        && !pet.settled_on_bed()
                        && pet.mood() != Some(Mood::Nap)
                    {
                        pet.nap_at_home();
                    }
                    if !self.session {
                        return;
                    }
                    self.nap_left = 0.0;
                    self.home_nap = false;
                    self.home_walk = false;
                } else {
                    self.home_nap = false;
                    self.home_walk = false;
                    if pet.mood() == Some(Mood::Nap) {
                        pet.start(Mood::Wake);
                    }
                }
            }
            if self.home_after && !self.session {
                pet.hold_for_play(false);
                if pet.walking_to_bed() {
                    return;
                }
                if !pet.settled_on_bed() {
                    pet.nap_at_home();
                    if pet.walking_to_bed() {
                        return;
                    }
                }
                self.home_after = false;
            }
            if self.session {
                self.session_left = (self.session_left - elapsed.max(0.0)).max(0.0);
                let stop = doubled
                    || (!self.throw_play && !settings.playtime)
                    || self.live == 0
                    || self.session_left <= 0.0;
                if stop {
                    pet.hold_for_play(false);
                    let timed_out = self.session_left <= 0.0;
                    let thrown = self.throw_play;
                    self.end_session(pet, pet_at);
                    if thrown {
                        self.home_after = true;
                        pet.nap_at_home();
                    } else if timed_out {
                        self.begin_nap(pet);
                    } else if doubled {
                        self.nap_after_watch = true;
                    }
                    return;
                }
                if self.holding.is_some() || self.held {
                    pet.hold_for_play(true);
                    return;
                }
            } else if self.home_after
                || !settings.playtime
                || self.live == 0
                || self.holding.is_some()
                || self.held
                || (self.still < 3.0 && self.nap_span <= 0.0)
            {
                pet.hold_for_play(false);
                return;
            } else {
                self.session = true;
                self.throw_play = false;
                self.session_span = self.span(30.0, 300.0);
                self.session_left = self.session_span;
                self.pause = 0.0;
                self.act = ToyPlay::Idle;
                self.playing = None;
                if pet.mood() == Some(Mood::Nap) {
                    pet.start(Mood::Wake);
                }
            }
        }
        if self.session {
            pet.hold_for_play(true);
            self.free_toys(settings, desk, pet_at);
        }
        self.play_beat += elapsed.max(0.0);
        self.windup = (self.windup - elapsed.max(0.0)).max(0.0);
        if self.commit_in > 0.0 {
            self.commit_in = (self.commit_in - elapsed.max(0.0)).max(0.0);
            if let Some(i) = self.last_toy.filter(|i| self.live & (1 << i) != 0) {
                let at = self.toys[i].centre();
                let sway = (self.play_beat * 2.4).sin() * 16.0;
                let spot = (f64::from(at.x) + f64::from(sway), f64::from(at.y) + f64::from(sway * 0.35));
                pet.go_for(Some(ground(spot, pet_at, reach)));
            }
            if self.commit_in > 0.0 {
                return;
            }
        }
        if self.playing.is_none() || self.act == ToyPlay::Idle {
            let Some(i) = self.pick_toy(settings, pet_at) else {
                return;
            };
            self.playing = Some(i);
            self.last_toy = Some(i);
            self.act = ToyPlay::Go;
        }
        if self.play_step(settings, pet, pet_at, pointer, reach) {
            self.finish_action();
        } else if self.committed_now() {
            self.note_chase(settings, pet, pet_at, reach, elapsed);
        }
    }

    fn finish_action(&mut self) {
        self.playing = None;
        self.act = ToyPlay::Idle;
        self.bats_left = 0;
        self.windup = 0.0;
        self.stuck_for = 0.0;
        self.best_gap = f32::MAX;
        self.commit_in = self.span(3.0, 7.0);
    }

    fn committed_now(&self) -> bool {
        matches!(self.act, ToyPlay::Go | ToyPlay::Bat | ToyPlay::Hard | ToyPlay::Pounce)
    }

    fn note_chase(
        &mut self,
        settings: &Settings,
        pet: &mut Pet,
        pet_at: (f64, f64),
        reach: f64,
        elapsed: f32,
    ) {
        let Some(i) = self.playing.or(self.last_toy) else {
            return;
        };
        let toy = self.toys[i].centre();
        let gap = (f64::from(toy.x) - pet_at.0).hypot(f64::from(toy.y) - pet_at.1) as f32;
        if gap + 1.5 < self.best_gap {
            self.best_gap = gap;
            self.stuck_for = 0.0;
        } else {
            self.stuck_for += elapsed.max(0.0);
        }
        if self.stuck_for < 3.5 {
            return;
        }
        let scale = self.toy_scale(settings);
        let spot = (f64::from(toy.x), f64::from(toy.y));
        if self.can_touch(pet_at, spot, scale) {
            pet.swat_at(ground(spot, pet_at, reach));
            self.finish_action();
            return;
        }
        self.scoop_in(settings, i);
        pet.swat_at(ground(spot, pet_at, reach));
        self.stuck_for = 0.0;
        self.best_gap = f32::MAX;
    }

    fn can_touch(&self, pet_at: (f64, f64), spot: (f64, f64), scale: f32) -> bool {
        let gap = (spot.0 - pet_at.0).hypot(spot.1 - pet_at.1);
        let near = (42.0 * f64::from(scale.max(1.0))).max(0.85 * f64::from(self.pet_px.max(1.0)));
        gap < near + f64::from(self.pet_px.max(1.0)) * 0.2
    }

    fn scoop_in(&mut self, settings: &Settings, index: usize) {
        let toy = self.toys[index].centre();
        let inward = settings.shown_home().unwrap_or((f64::from(toy.x), f64::from(toy.y) + 80.0));
        let dir = pitterpat_core::glam::vec2(
            (inward.0 - f64::from(toy.x)) as f32,
            (inward.1 - f64::from(toy.y)) as f32,
        );
        let dir = if dir.length() < 1.0 { pitterpat_core::glam::Vec2::Y } else { dir.normalize() };
        self.toys[index].shove(toy, dir * 420.0, self.toy_scale(settings));
        self.toys[index].asleep = false;
    }

    fn free_toys(&mut self, settings: &Settings, desk: Option<&Desk>, pet_at: (f64, f64)) {
        let Some(desk) = desk.filter(|desk| !desk.screens.is_empty()) else {
            return;
        };
        let screen = desk.screens[self.screen_index(desk, settings, pet_at)];
        let scale = self.toy_scale(settings);
        for i in 0..pitterpat_core::toys::COUNT {
            if self.live & (1 << i) == 0 {
                continue;
            }
            let margin = self.toys[i].radius(scale.max(0.35)) + 8.0 + self.pet_px.max(1.0) * 0.28;
            let left = screen.x as f32 + margin;
            let right = (screen.x + screen.w) as f32 - margin;
            let top = screen.y as f32 + margin;
            let bottom = (screen.y + screen.h) as f32 - margin;
            if right <= left || bottom <= top {
                continue;
            }
            for blob in &mut self.toys[i].blobs {
                blob.x = blob.x.clamp(left, right);
                blob.y = blob.y.clamp(top, bottom);
            }
        }
    }

    fn begin_nap(&mut self, pet: &mut Pet) {
        self.nap_span = self.span(180.0, 420.0);
        self.nap_left = self.nap_span;
        self.home_nap = false;
        self.home_walk = false;
        pet.nap_at_home();
    }

    fn nearest_toy(&self, _settings: &Settings, pet_at: (f64, f64)) -> Option<usize> {
        (0..pitterpat_core::toys::COUNT)
            .filter(|i| self.live & (1 << i) != 0 && (self.session || self.toy_cool[*i] <= 0.0))
            .min_by(|a, b| {
                let da = {
                    let at = self.toys[*a].centre();
                    (f64::from(at.x) - pet_at.0).hypot(f64::from(at.y) - pet_at.1)
                };
                let db = {
                    let at = self.toys[*b].centre();
                    (f64::from(at.x) - pet_at.0).hypot(f64::from(at.y) - pet_at.1)
                };
                da.total_cmp(&db)
            })
    }

    fn toy_scale(&self, settings: &Settings) -> f32 {
        self.dpi * settings.toy_size.max(0.8) * (self.pet_px / 96.0).clamp(0.45, 7.5)
    }

    fn settle_toys(&mut self, settings: &Settings, pet_at: (f64, f64), desk: Option<&Desk>, dt: f32) {
        let scale = self.toy_scale(settings);
        let panes = desk.map(panes_of).unwrap_or_else(|| {
            vec![pitterpat_core::toys::Pane {
                left: (pet_at.0 - 2000.0) as f32,
                top: (pet_at.1 - 2000.0) as f32,
                right: (pet_at.0 + 2000.0) as f32,
                bottom: pet_at.1 as f32 + 40.0,
            }]
        });
        if self.holding.is_none()
            && self.toys.iter().enumerate().all(|(i, toy)| self.live & (1 << i) == 0 || toy.asleep)
        {
            return;
        }
        for i in 0..pitterpat_core::toys::COUNT {
            if self.live & (1 << i) == 0
                || self.toys[i].asleep
                || (i == 0 && (!self.stored || self.held))
                || self.holding == Some(i)
                || self.carried == Some(i)
            {
                continue;
            }
            let walls = self.toy_walls(desk, settings, pet_at, &panes);
            self.toys[i].step(dt, &walls, scale);
            self.toys[i].keep_in(&walls);
        }
    }

    fn toy_walls(
        &self,
        desk: Option<&Desk>,
        settings: &Settings,
        pet_at: (f64, f64),
        fallback: &[pitterpat_core::toys::Pane],
    ) -> Vec<pitterpat_core::toys::Pane> {
        let Some(desk) = desk.filter(|desk| !desk.screens.is_empty()) else {
            return fallback.to_vec();
        };
        let screen = desk.screens[self.screen_index(desk, settings, pet_at)];
        let mut pane = pane_of(&screen);
        let scale = self.toy_scale(settings);
        let margin = 18.0 + self.pet_px.max(1.0) * 0.28 + scale * 12.0;
        pane.left += margin;
        pane.top += margin;
        pane.right -= margin;
        pane.bottom -= margin;
        if pane.right - pane.left < 40.0 || pane.bottom - pane.top < 40.0 {
            return vec![pane_of(&screen)];
        }
        vec![pane]
    }

    fn screen_index(&self, desk: &Desk, settings: &Settings, pet_at: (f64, f64)) -> usize {
        if let Some(index) = self.toy_screen.filter(|index| *index < desk.screens.len()) {
            return index;
        }
        settings
            .shown_home()
            .and_then(|at| desk.at(at.0, at.1))
            .or_else(|| desk.at(pet_at.0, pet_at.1))
            .unwrap_or(0)
    }

    fn keep_toy_screen(
        &mut self,
        settings: &Settings,
        pet_at: (f64, f64),
        desk: Option<&Desk>,
        pointer: Option<(f64, f64)>,
        held: bool,
    ) {
        let Some(desk) = desk.filter(|desk| !desk.screens.is_empty()) else {
            return;
        };
        let current = self.screen_index(desk, settings, pet_at);
        self.toy_screen = Some(current);
        let mut next = None;
        let mut keep = None;
        if held
            && let Some(p) = pointer
            && let Some(index) = desk.at(p.0, p.1)
            && index != current
        {
            if let Some(i) = self.holding {
                next = Some(index);
                keep = Some(i);
            } else if self.held {
                next = Some(index);
                keep = Some(0);
            }
        } else if let Some(i) = self.carried {
            if let Some(index) = desk.at(pet_at.0, pet_at.1)
                && index != current
            {
                next = Some(index);
                keep = Some(i);
            }
        } else {
            for i in 0..pitterpat_core::toys::COUNT {
                if self.live & (1 << i) == 0 {
                    continue;
                }
                let at = self.toys[i].centre();
                if let Some(index) = desk.at(f64::from(at.x), f64::from(at.y))
                    && index != current
                {
                    next = Some(index);
                    keep = Some(i);
                    break;
                }
            }
            if next.is_none()
                && let Some(p) = pointer
                && let Some(index) = desk.at(p.0, p.1)
                && index != current
                && self.hits_toy(settings, p)
            {
                next = Some(index);
                keep = (0..pitterpat_core::toys::COUNT).rev().find(|i| {
                    self.live & (1 << i) != 0
                        && self.toys[*i].covers(
                            pitterpat_core::glam::vec2(p.0 as f32, p.1 as f32),
                            self.toy_scale(settings),
                        )
                });
            }
        }
        if let Some(index) = next {
            self.adopt_screen(desk, current, index, keep);
        }
    }

    fn adopt_screen(&mut self, desk: &Desk, from: usize, to: usize, keep: Option<usize>) {
        let old = desk.screens[from];
        let new = desk.screens[to];
        for i in 0..pitterpat_core::toys::COUNT {
            if self.live & (1 << i) == 0 {
                continue;
            }
            if keep == Some(i) {
                self.clamp_toy(i, new, self.scale_seen.max(0.35));
                continue;
            }
            let at = self.toys[i].centre();
            let rel_x = ((f64::from(at.x) - old.x) / old.w.max(1.0)).clamp(0.0, 1.0);
            let rel_y = ((f64::from(at.y) - old.y) / old.h.max(1.0)).clamp(0.0, 1.0);
            let dest =
                pitterpat_core::glam::vec2((new.x + rel_x * new.w) as f32, (new.y + rel_y * new.h) as f32);
            let shift = dest - at;
            for blob in &mut self.toys[i].blobs {
                *blob += shift;
            }
            self.toys[i].rest();
            self.clamp_toy(i, new, self.scale_seen.max(0.35));
        }
        self.toy_screen = Some(to);
    }

    fn fit_scale(&mut self, old: f32, new: f32, desk: Option<&Desk>) {
        let ratio = if old > 0.001 { new / old } else { 1.0 };
        for i in 0..pitterpat_core::toys::COUNT {
            if self.live & (1 << i) == 0 {
                continue;
            }
            let asleep = self.toys[i].asleep;
            let centre = self.toys[i].centre();
            for blob in &mut self.toys[i].blobs {
                *blob = centre + (*blob - centre) * ratio;
            }
            if let Some(desk) = desk
                && let Some(index) = desk.at(f64::from(centre.x), f64::from(centre.y))
            {
                self.clamp_toy(i, desk.screens[index], new);
            }
            if asleep {
                self.toys[i].rest();
            }
        }
        if self.live & 1 != 0 {
            let at = self.toys[0].centre();
            self.ball = Some((f64::from(at.x), f64::from(at.y)));
        }
    }

    fn clamp_toy(&mut self, index: usize, screen: crate::desk::Screen, scale: f32) {
        let reach = self.toys[index].radius(scale.max(0.35)) + 4.0;
        let left = screen.x as f32 + reach;
        let right = (screen.x + screen.w) as f32 - reach;
        let top = screen.y as f32 + reach;
        let bottom = (screen.y + screen.h) as f32 - reach;
        for blob in &mut self.toys[index].blobs {
            blob.x = blob.x.clamp(left.min(right), right.max(left));
            blob.y = blob.y.clamp(top.min(bottom), bottom.max(top));
        }
    }

    fn store(&mut self, _settings: &Settings) {
        self.stored = true;
        self.held = false;
        self.carrying = false;
        self.vel = (0.0, 0.0);
        self.ball = None;
    }
}

pub fn nest(settings: &Settings, pet_at: (f64, f64)) -> (f64, f64) {
    settings.shown_home().unwrap_or(pet_at)
}

fn panes_of(desk: &Desk) -> Vec<pitterpat_core::toys::Pane> {
    desk.screens.iter().map(pane_of).collect()
}

fn pane_of(screen: &crate::desk::Screen) -> pitterpat_core::toys::Pane {
    pitterpat_core::toys::Pane {
        left: screen.x as f32,
        top: screen.y as f32,
        right: (screen.x + screen.w) as f32,
        bottom: (screen.y + screen.h) as f32,
    }
}

fn toys_shown(settings: &Settings) -> bool {
    settings.toys_out != 0 && settings.roam != crate::settings::MoveMode::Focus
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
    fn a_thrown_ball_stays_out_after_the_toy_episode() {
        let mut settings = Settings {
            home: Some((200.0, 200.0)),
            roam: crate::settings::MoveMode::Stay,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, None);
        let ball = fetch.ball.expect("ball");
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some(ball), true, 0.05, 96.0, None);
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((180.0, 160.0)), true, 0.05, 96.0, None);
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((260.0, 140.0)), false, 0.05, 96.0, None);
        assert!(fetch.busy());
        assert!(fetch.in_session(), "throw did not start Playtime");
        fetch.set_session_left(0.05);
        for _ in 0..8 {
            fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some((40.0, 40.0)), false, 0.05, 96.0, None);
        }
        assert!(!fetch.in_session());
        assert!(!fetch.carrying);
        assert!(fetch.ball.is_some());
        assert_eq!(fetch.play_act(), "idle");
    }

    #[test]
    fn hide_me_puts_the_ball_away() {
        let mut settings = Settings { home: Some((200.0, 200.0)), paused: true, ..Settings::default() };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, None);
        assert!(fetch.stored);
        assert!(!fetch.busy());
    }

    #[test]
    fn newly_toggled_toys_rest_on_the_bed_and_spread_out() {
        let mut settings = Settings {
            home: Some((400.0, 500.0)),
            show_home: true,
            toys_out: 6,
            gacha: false,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (40.0, 40.0), None, false, 0.05, 96.0, None);
        let first = fetch.toy_centre(1);
        let second = fetch.toy_centre(2);
        assert!((f64::from(first.0) - 400.0).hypot(f64::from(first.1) - 500.0) < 90.0, "{first:?}");
        assert!((f64::from(second.0) - 400.0).hypot(f64::from(second.1) - 500.0) < 90.0, "{second:?}");
        assert!((first.0 - second.0).hypot(first.1 - second.1) > 16.0, "{first:?} {second:?}");
        assert!(fetch.toy_asleep(1) && fetch.toy_asleep(2));
        settings.show_home = false;
        let mut fetch = Fetch::new();
        fetch.tick(&mut settings, &mut pet, (80.0, 90.0), None, false, 0.05, 96.0, None);
        let beside = fetch.toy_centre(1);
        assert!((f64::from(beside.0) - 80.0).hypot(f64::from(beside.1) - 90.0) < 90.0, "{beside:?}");
    }

    #[test]
    fn a_thrown_ball_can_land_on_the_next_screen() {
        let desk = Desk::new(vec![
            crate::desk::Screen { x: 0.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
            crate::desk::Screen { x: 800.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
        ]);
        let mut settings = Settings { home: Some((200.0, 200.0)), ..Settings::default() };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, Some(&desk));
        let ball = fetch.ball.expect("ball");
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), Some(ball), true, 0.05, 96.0, Some(&desk));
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
    fn turning_the_ball_off_puts_it_away() {
        let mut settings = Settings { home: Some((200.0, 200.0)), toys_out: 0, ..Settings::default() };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, None);
        assert!(fetch.stored);
        assert!(!fetch.busy());
        assert!(!fetch.toy_live(0));
    }

    #[test]
    fn every_toy_including_the_ball_can_be_turned_off_and_new_toys_rest() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 800.0,
            h: 600.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let mut settings = Settings { gacha: false, toys_out: 1, ..Settings::default() };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, Some(&desk));
        assert!(fetch.toy_live(0));
        settings.toys_out = 0;
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, Some(&desk));
        assert!(!fetch.toy_live(0));
        settings.toys_out = 2;
        fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, Some(&desk));
        assert!(fetch.toy_live(1));
        assert!(fetch.toy_asleep(1));
        let start = fetch.toy_centre(1);
        for _ in 0..30 {
            fetch.tick(&mut settings, &mut pet, (200.0, 200.0), None, false, 0.05, 96.0, Some(&desk));
        }
        assert_eq!(fetch.toy_centre(1), start);
        assert!(start.0 > 8.0 && start.0 < 792.0 && start.1 > 8.0 && start.1 < 592.0, "{start:?}");
    }

    #[test]
    fn a_thrown_toy_starts_playtime_and_takes_the_pet_off_the_cursor() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 800.0,
            h: 600.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let mut settings = Settings {
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Follow,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 300.0), None, false, 0.05, 96.0, Some(&desk));
        let toy = fetch.toy_centre(1);
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((f64::from(toy.0), f64::from(toy.1))),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((f64::from(toy.0) + 80.0, f64::from(toy.1) - 40.0)),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((f64::from(toy.0) + 140.0, f64::from(toy.1) - 70.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        let cursor = pitterpat_core::glam::vec2(4.0, 0.0);
        let mut toward_toy = false;
        for _ in 0..40 {
            fetch.tick(
                &mut settings,
                &mut pet,
                (200.0, 300.0),
                Some((700.0, 80.0)),
                false,
                0.05,
                96.0,
                Some(&desk),
            );
            pet.update(0.05, pitterpat_core::pet::Input { pointer: Some(cursor), ..Default::default() });
            let live = fetch.toy_centre(1);
            let toy_ground = ground((f64::from(live.0), f64::from(live.1)), (200.0, 300.0), 96.0);
            if pet.place().distance(toy_ground) < 2.5 {
                toward_toy = true;
            }
        }
        assert!(toward_toy, "pet stayed with the cursor at {}", pet.place());
        assert!(fetch.in_session(), "throw did not start Playtime");
        assert!((10.0..=60.0).contains(&fetch.session_span()), "session {}", fetch.session_span());
        fetch.set_session_left(0.05);
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((700.0, 80.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(!fetch.in_session());
    }

    #[test]
    fn a_thrown_toy_bounces_on_the_toy_screen_and_a_pet_swat_stays_there() {
        let desk = Desk::new(vec![
            crate::desk::Screen { x: 0.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
            crate::desk::Screen { x: 800.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
        ]);
        let mut settings = Settings {
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Follow,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (240.0, 300.0), None, false, 0.05, 96.0, Some(&desk));
        let toy = fetch.toy_centre(1);
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 300.0),
            Some((f64::from(toy.0), f64::from(toy.1))),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 300.0),
            Some((f64::from(toy.0) + 90.0, f64::from(toy.1))),
            true,
            0.04,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 300.0),
            Some((f64::from(toy.0) + 140.0, f64::from(toy.1))),
            false,
            0.04,
            96.0,
            Some(&desk),
        );
        for _ in 0..24 {
            fetch.tick(&mut settings, &mut pet, (240.0, 300.0), None, false, 0.05, 96.0, Some(&desk));
            assert!(fetch.toy_centre(1).0 < 800.0, "thrown toy left the toy screen");
        }
        let mut settings = Settings {
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Follow,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        fetch.tick(&mut settings, &mut pet, (680.0, 300.0), None, false, 0.05, 96.0, Some(&desk));
        let toy = fetch.toy_centre(1);
        fetch.toys[1].shove(
            pitterpat_core::glam::vec2(toy.0, toy.1),
            pitterpat_core::glam::vec2(520.0, 0.0),
            1.0,
        );
        fetch.toys[1].wide = false;
        for _ in 0..30 {
            fetch.tick(&mut settings, &mut pet, (680.0, 300.0), None, false, 0.05, 96.0, Some(&desk));
            assert!(fetch.toy_centre(1).0 < 800.0, "pet-driven toy left the chest screen");
        }
    }

    #[test]
    fn a_nap_in_stay_home_does_not_stop_thrown_toys() {
        let desk = Desk::new(vec![
            crate::desk::Screen { x: 0.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
            crate::desk::Screen { x: 800.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
        ]);
        for roam in [crate::settings::MoveMode::Stay, crate::settings::MoveMode::Follow] {
            for index in 0..pitterpat_core::toys::COUNT {
                let mut settings = Settings {
                    home: Some((200.0, 300.0)),
                    show_home: true,
                    gacha: false,
                    toys_out: 1 << index,
                    roam,
                    playtime: false,
                    ..Settings::default()
                };
                let mut fetch = Fetch::new();
                let mut pet = pet();
                pet.start(pitterpat_core::moves::Mood::Nap);
                fetch.tick(
                    &mut settings,
                    &mut pet,
                    (200.0, 300.0),
                    None,
                    false,
                    1.0 / 12.0,
                    96.0,
                    Some(&desk),
                );
                assert!(fetch.toy_live(index), "toy {index} missing");
                let toy = fetch.toy_centre(index);
                fetch.tick(
                    &mut settings,
                    &mut pet,
                    (200.0, 300.0),
                    Some((f64::from(toy.0), f64::from(toy.1))),
                    true,
                    1.0 / 12.0,
                    96.0,
                    Some(&desk),
                );
                fetch.tick(
                    &mut settings,
                    &mut pet,
                    (200.0, 300.0),
                    Some((f64::from(toy.0) + 70.0, f64::from(toy.1) - 20.0)),
                    true,
                    1.0 / 12.0,
                    96.0,
                    Some(&desk),
                );
                fetch.tick(
                    &mut settings,
                    &mut pet,
                    (200.0, 300.0),
                    Some((f64::from(toy.0) + 150.0, f64::from(toy.1) - 40.0)),
                    false,
                    1.0 / 12.0,
                    96.0,
                    Some(&desk),
                );
                let thrown = fetch.toy_centre(index);
                for _ in 0..18 {
                    fetch.tick(
                        &mut settings,
                        &mut pet,
                        (200.0, 300.0),
                        None,
                        false,
                        1.0 / 12.0,
                        96.0,
                        Some(&desk),
                    );
                }
                let flown = fetch.toy_centre(index);
                assert!(
                    (flown.0 - thrown.0).hypot(flown.1 - thrown.1) > 40.0,
                    "toy {index} lost its throw in {roam:?} at {flown:?} from {thrown:?}"
                );
                assert!(fetch.toys_busy() || fetch.toy_asleep(index));
            }
        }
    }

    #[test]
    fn resting_toys_stay_asleep_and_do_not_keep_the_loop_busy() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 800.0,
            h: 600.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let mut settings = Settings {
            gacha: false,
            toys_out: 4,
            roam: crate::settings::MoveMode::Stay,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        pet.start(pitterpat_core::moves::Mood::Nap);
        fetch.tick(&mut settings, &mut pet, (200.0, 300.0), None, false, 1.0 / 12.0, 96.0, Some(&desk));
        for _ in 0..8 {
            fetch.tick(&mut settings, &mut pet, (200.0, 300.0), None, false, 1.0 / 12.0, 96.0, Some(&desk));
        }
        assert!(fetch.toy_asleep(2));
        assert!(!fetch.toys_busy());
        let start = fetch.toy_centre(2);
        fetch.tick(&mut settings, &mut pet, (200.0, 300.0), None, false, 1.0 / 12.0, 96.0, Some(&desk));
        assert_eq!(fetch.toy_centre(2), start);
    }

    fn throw_follow(fetch: &mut Fetch, settings: &mut Settings, pet: &mut Pet, desk: &Desk) {
        fetch.tick(settings, pet, (200.0, 300.0), None, false, 0.05, 96.0, Some(desk));
        let toy = fetch.toy_centre(1);
        fetch.tick(
            settings,
            pet,
            (200.0, 300.0),
            Some((f64::from(toy.0), f64::from(toy.1))),
            true,
            0.05,
            96.0,
            Some(desk),
        );
        fetch.tick(
            settings,
            pet,
            (200.0, 300.0),
            Some((f64::from(toy.0) + 90.0, f64::from(toy.1) - 30.0)),
            true,
            0.05,
            96.0,
            Some(desk),
        );
        fetch.tick(
            settings,
            pet,
            (200.0, 300.0),
            Some((f64::from(toy.0) + 160.0, f64::from(toy.1) - 50.0)),
            false,
            0.05,
            96.0,
            Some(desk),
        );
    }

    #[test]
    fn follow_always_chooses_a_toy_action_on_arrival() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 800.0,
            h: 600.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let mut settings = Settings {
            home: Some((160.0, 420.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Follow,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        throw_follow(&mut fetch, &mut settings, &mut pet, &desk);
        for _ in 0..40 {
            let toy = fetch.toy_centre(1);
            fetch.tick(
                &mut settings,
                &mut pet,
                (f64::from(toy.0), f64::from(toy.1)),
                Some((700.0, 80.0)),
                false,
                0.05,
                96.0,
                Some(&desk),
            );
            if matches!(fetch.play_act(), "bat" | "hard" | "pounce") {
                return;
            }
            assert_ne!(fetch.play_act(), "home", "Follow carried the toy home");
            assert_ne!(fetch.play_act(), "mouse", "Follow carried the toy to the mouse");
        }
        panic!("no action on arrival: {}", fetch.play_act());
    }

    #[test]
    fn follow_throw_playtime_ends_within_a_minute() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 800.0,
            h: 600.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let mut settings = Settings {
            home: Some((160.0, 420.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Follow,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        throw_follow(&mut fetch, &mut settings, &mut pet, &desk);
        assert!(fetch.in_session(), "throw did not start Playtime");
        assert!((10.0..=60.0).contains(&fetch.session_span()), "session {}", fetch.session_span());
        fetch.set_session_left(0.2);
        for _ in 0..8 {
            fetch.tick(
                &mut settings,
                &mut pet,
                (40.0, 40.0),
                Some((700.0, 80.0)),
                false,
                0.05,
                96.0,
                Some(&desk),
            );
        }
        assert_eq!(fetch.play_act(), "idle");
        assert!(!fetch.in_session());
    }

    #[test]
    fn throw_playtime_never_carries_the_toy_home_or_to_the_mouse() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 800.0,
            h: 600.0,
            scale: 1.0,
            density: 1.0,
        }]);
        for roam in [crate::settings::MoveMode::Follow, crate::settings::MoveMode::Stay] {
            let mut settings = Settings {
                home: Some((160.0, 420.0)),
                show_home: true,
                gacha: false,
                toys_out: 2,
                roam,
                playtime: false,
                ..Settings::default()
            };
            let mut fetch = Fetch::new();
            let mut pet = pet();
            throw_follow(&mut fetch, &mut settings, &mut pet, &desk);
            assert!(fetch.in_session(), "{roam:?} throw did not start Playtime");
            for _ in 0..80 {
                let toy = fetch.toy_centre(1);
                fetch.tick(
                    &mut settings,
                    &mut pet,
                    (f64::from(toy.0), f64::from(toy.1)),
                    Some((700.0, 80.0)),
                    false,
                    0.05,
                    96.0,
                    Some(&desk),
                );
                assert!(fetch.carried_toy().is_none(), "{roam:?} carried the toy");
                assert_ne!(fetch.play_act(), "home", "{roam:?} carried the toy home");
                assert_ne!(fetch.play_act(), "mouse", "{roam:?} carried the toy to the mouse");
            }
        }
    }

    fn idle_desk() -> Desk {
        Desk::new(vec![crate::desk::Screen { x: 0.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 }])
    }

    fn wait_for_playtime(
        fetch: &mut Fetch,
        settings: &mut Settings,
        pet: &mut Pet,
        desk: &Desk,
        pointer: (f64, f64),
    ) {
        fetch.tick(settings, pet, (200.0, 300.0), Some(pointer), false, 0.05, 96.0, Some(desk));
        for _ in 0..80 {
            fetch.tick(settings, pet, (200.0, 300.0), Some(pointer), false, 0.05, 96.0, Some(desk));
            if fetch.in_session() {
                return;
            }
        }
        assert!(fetch.in_session(), "playtime did not start");
    }

    #[test]
    fn playtime_chains_several_toy_actions() {
        let desk = idle_desk();
        let mut settings = Settings {
            home: Some((160.0, 420.0)),
            show_home: true,
            gacha: false,
            toys_out: 6,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        wait_for_playtime(&mut fetch, &mut settings, &mut pet, &desk, (700.0, 80.0));
        assert!((30.0..=300.0).contains(&fetch.session_span()), "session {}", fetch.session_span());
        fetch.set_session_left(1.0);
        let mut seen = Vec::new();
        for _ in 0..80 {
            let toy = fetch.toy_centre(fetch.last_toy.unwrap_or(1));
            let pet_at = match fetch.play_act() {
                "home" => (160.0, 420.0),
                _ => (f64::from(toy.0), f64::from(toy.1)),
            };
            fetch.tick(&mut settings, &mut pet, pet_at, Some((700.0, 80.0)), false, 0.05, 96.0, Some(&desk));
            let act = fetch.play_act();
            if matches!(act, "bat" | "hard" | "home" | "mouse") && seen.last() != Some(&act) {
                seen.push(act);
            }
            if !fetch.in_session() {
                break;
            }
        }
        assert!(!fetch.in_session(), "play session never finished");
        assert!(!seen.is_empty(), "only saw {seen:?}");
        assert!(!seen.contains(&"mouse"), "Playtime carried the toy to the mouse");
        assert!((180.0..=420.0).contains(&fetch.nap_span()), "nap {}", fetch.nap_span());
    }

    #[test]
    fn follow_never_starts_a_playtime_session() {
        let desk = idle_desk();
        let mut settings = Settings {
            home: Some((160.0, 420.0)),
            show_home: true,
            gacha: false,
            toys_out: 4,
            roam: crate::settings::MoveMode::Follow,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut cursor = (700.0, 80.0);
        for step in 0..160 {
            if step > 90 {
                cursor.0 += 6.0;
            }
            fetch.tick(&mut settings, &mut pet, (200.0, 300.0), Some(cursor), false, 0.05, 96.0, Some(&desk));
            assert!(!fetch.in_session(), "Follow started a Playtime session");
            assert!(!fetch.committed(), "Follow committed to a Playtime attack");
        }
    }

    #[test]
    fn stay_playtime_keeps_going_when_the_mouse_moves() {
        let desk = idle_desk();
        let roam = crate::settings::MoveMode::Stay;
        let mut settings = Settings {
            home: Some((200.0, 300.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        wait_for_playtime(&mut fetch, &mut settings, &mut pet, &desk, (700.0, 80.0));
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((640.0, 120.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(fetch.in_session(), "{roam:?} play stopped because the mouse moved");
    }

    #[test]
    fn stay_playtime_ignores_a_single_click() {
        let desk = idle_desk();
        let roam = crate::settings::MoveMode::Stay;
        let mut settings = Settings {
            home: Some((200.0, 300.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        wait_for_playtime(&mut fetch, &mut settings, &mut pet, &desk, (700.0, 80.0));
        fetch.hear_click(true, 0.05);
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((700.0, 80.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(fetch.in_session(), "{roam:?} play stopped after a single click");
    }

    #[test]
    fn playtime_carry_home_falls_back_when_home_is_hidden() {
        let desk = idle_desk();
        for seed in 1..20 {
            let mut settings = Settings {
                home: Some((160.0, 420.0)),
                show_home: false,
                gacha: false,
                toys_out: 2,
                roam: crate::settings::MoveMode::Stay,
                playtime: true,
                ..Settings::default()
            };
            let mut fetch = Fetch::new();
            fetch.seed = seed;
            let mut pet = pet();
            wait_for_playtime(&mut fetch, &mut settings, &mut pet, &desk, (700.0, 80.0));
            for _ in 0..40 {
                let toy = fetch.toy_centre(fetch.last_toy.unwrap_or(1));
                fetch.tick(
                    &mut settings,
                    &mut pet,
                    (f64::from(toy.0), f64::from(toy.1)),
                    Some((700.0, 80.0)),
                    false,
                    0.05,
                    96.0,
                    Some(&desk),
                );
                if fetch.play_act() != "go" && fetch.play_act() != "idle" {
                    break;
                }
            }
            assert_ne!(fetch.play_act(), "home", "carried home while the home was hidden");
        }
    }

    #[test]
    fn dragging_one_toy_onto_another_monitor_moves_the_rest() {
        let desk = Desk::new(vec![
            crate::desk::Screen { x: 0.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
            crate::desk::Screen { x: 800.0, y: 0.0, w: 800.0, h: 600.0, scale: 1.0, density: 1.0 },
        ]);
        let mut settings = Settings {
            gacha: false,
            toys_out: 10,
            playtime: false,
            roam: crate::settings::MoveMode::Stay,
            home: Some((240.0, 320.0)),
            show_home: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (240.0, 320.0), None, false, 0.05, 96.0, Some(&desk));
        let first = fetch.toy_centre(1);
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 320.0),
            Some((f64::from(first.0), f64::from(first.1))),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 320.0),
            Some((980.0, 300.0)),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(
            fetch.toy_asleep(3),
            "after drag toy3 asleep {} centre {:?} screen {:?}",
            fetch.toy_asleep(3),
            fetch.toy_centre(3),
            fetch.toy_screen
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (240.0, 320.0),
            Some((980.0, 300.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(fetch.toy_centre(1).0 > 800.0, "dragged toy stayed on the first screen");
        assert!(fetch.toy_centre(3).0 > 800.0, "the other toy did not move with the toy screen");
        let rested = fetch.toy_centre(3);
        for _ in 0..8 {
            fetch.tick(&mut settings, &mut pet, (40.0, 40.0), None, false, 0.05, 96.0, Some(&desk));
        }
        assert_eq!(fetch.toy_centre(3), rested, "the other toy did not rest after the screen change");
    }

    fn centres(fetch: &Fetch) -> Vec<(usize, (f32, f32))> {
        (0..pitterpat_core::toys::COUNT)
            .filter(|i| fetch.toy_live(*i))
            .map(|i| (i, fetch.toy_centre(i)))
            .collect()
    }

    #[test]
    fn a_click_away_from_toys_leaves_them_still_and_a_click_on_a_toy_starts_a_drag() {
        for reach in [36.0, 48.0, 680.0] {
            let mut settings = Settings {
                home: Some((400.0, 500.0)),
                show_home: true,
                gacha: false,
                toys_out: 5,
                playtime: false,
                roam: crate::settings::MoveMode::Stay,
                look: Look { size: reach as u32, ..Look::default() },
                ..Settings::default()
            };
            let mut fetch = Fetch::new();
            let mut pet = pet();
            fetch.tick(&mut settings, &mut pet, (400.0, 500.0), None, false, 0.05, reach, None);
            let before = centres(&fetch);
            assert!(before.len() >= 2, "reach {reach} spawned {before:?}");
            let away = (40.0, 40.0);
            for (_, at) in &before {
                let gap = (f64::from(at.0) - away.0).hypot(f64::from(at.1) - away.1);
                assert!(gap > 80.0, "reach {reach} toy {at:?} is too close to the far click");
            }
            assert!(!fetch.hits_toy(&settings, away), "reach {reach} a far click hit a toy");
            fetch.tick(&mut settings, &mut pet, (400.0, 500.0), Some(away), true, 0.05, reach, None);
            assert_eq!(centres(&fetch), before, "reach {reach} a far click moved a toy");
            assert!(!fetch.held && fetch.holding.is_none(), "reach {reach} a far click started a drag");
            fetch.tick(&mut settings, &mut pet, (400.0, 500.0), Some(away), false, 0.05, reach, None);
            assert_eq!(centres(&fetch), before, "reach {reach} releasing a far click moved a toy");

            let ball = fetch.toy_centre(0);
            let pad = 16.0 * fetch.toy_scale(&settings) + 14.0;
            let beside = (f64::from(ball.0) + f64::from(pad), f64::from(ball.1));
            assert!(
                !fetch.hits_toy(&settings, beside),
                "reach {reach} the beside point {beside:?} landed on a toy at {ball:?}"
            );
            fetch.tick(&mut settings, &mut pet, (400.0, 500.0), Some(beside), true, 0.05, reach, None);
            assert_eq!(centres(&fetch), before, "reach {reach} a click beside the ball moved a toy");
            assert!(
                !fetch.held && fetch.holding.is_none(),
                "reach {reach} a click beside the ball started a drag"
            );
            fetch.tick(&mut settings, &mut pet, (400.0, 500.0), Some(beside), false, 0.05, reach, None);

            let on = (f64::from(ball.0), f64::from(ball.1));
            fetch.tick(&mut settings, &mut pet, (400.0, 500.0), Some(on), true, 0.05, reach, None);
            assert!(
                fetch.held || fetch.holding == Some(0),
                "reach {reach} a click on the ball did not start a drag"
            );
            let dragged = (on.0 + 30.0, on.1 - 18.0);
            fetch.tick(&mut settings, &mut pet, (400.0, 500.0), Some(dragged), true, 0.05, reach, None);
            let moved = fetch.toy_centre(0);
            assert!(
                (f64::from(moved.0) - dragged.0).hypot(f64::from(moved.1) - dragged.1) < 8.0,
                "reach {reach} the held ball stayed at {moved:?} instead of {dragged:?}"
            );
        }
    }

    fn painted_box(fetch: &Fetch, settings: &Settings) -> (usize, usize, usize) {
        let mut layer = pitterpat_core::yard::Layer::new(8, 8);
        layer.fit(1600, 1200);
        fetch.draw_toys(&mut layer, settings, (0.0, 0.0));
        let mut min_x = layer.width;
        let mut max_x = 0;
        let mut painted = 0;
        for y in 0..layer.height {
            for x in 0..layer.width {
                if layer.pixels[y * layer.width + x] >> 24 != 0 {
                    painted += 1;
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                }
            }
        }
        (painted, min_x, max_x)
    }

    #[test]
    fn toys_resize_as_soon_as_the_pet_size_changes() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1600.0,
            h: 1200.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let mut settings = Settings {
            home: Some((800.0, 700.0)),
            show_home: true,
            gacha: false,
            toys_out: 5,
            playtime: false,
            roam: crate::settings::MoveMode::Stay,
            look: Look { size: 680, ..Look::default() },
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (800.0, 700.0), None, false, 0.05, 680.0, Some(&desk));
        let (big_painted, big_left, big_right) = painted_box(&fetch, &settings);
        let big_mark = fetch.toy_mark();
        let edge = fetch.toy_centre(0);
        let old_rim = (f64::from(edge.0) + 40.0, f64::from(edge.1));
        assert!(fetch.hits_toy(&settings, old_rim), "the big ball missed its own rim");

        settings.look.size = 36;
        fetch.tick(&mut settings, &mut pet, (800.0, 700.0), None, false, 0.05, 36.0, Some(&desk));
        let (small_painted, small_left, small_right) = painted_box(&fetch, &settings);
        assert_ne!(fetch.toy_mark(), big_mark, "the toy layer kept the old size mark");
        assert!(
            small_painted * 4 < big_painted,
            "shrunk toys still painted {small_painted} of {big_painted}"
        );
        assert!(
            small_right - small_left + 8 < big_right - big_left,
            "shrunk toys stayed {small_left}..{small_right} instead of {big_left}..{big_right}"
        );
        assert!(!fetch.hits_toy(&settings, old_rim), "the shrunk ball still caught the old rim");
        let ball = fetch.toy_centre(0);
        assert!(fetch.hits_toy(&settings, (f64::from(ball.0), f64::from(ball.1))));

        let on = (f64::from(ball.0), f64::from(ball.1));
        fetch.tick(&mut settings, &mut pet, (800.0, 700.0), Some(on), true, 0.05, 36.0, Some(&desk));
        fetch.tick(
            &mut settings,
            &mut pet,
            (800.0, 700.0),
            Some((on.0 + 40.0, on.1 - 80.0)),
            true,
            0.05,
            36.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (800.0, 700.0),
            Some((on.0 + 90.0, on.1 - 140.0)),
            false,
            0.05,
            36.0,
            Some(&desk),
        );
        settings.look.size = 680;
        fetch.tick(&mut settings, &mut pet, (800.0, 700.0), None, false, 0.05, 680.0, Some(&desk));
        let (grown_painted, _, _) = painted_box(&fetch, &settings);
        assert!(grown_painted > small_painted * 4, "a flying toy stayed small after growing");
        let grown = fetch.toy_centre(0);
        assert!(
            grown.0 > 20.0 && grown.0 < 1580.0 && grown.1 > 20.0 && grown.1 < 1180.0,
            "grown toy left the screen at {grown:?}"
        );

        let hold = (f64::from(grown.0), f64::from(grown.1));
        fetch.tick(&mut settings, &mut pet, (800.0, 700.0), Some(hold), true, 0.05, 680.0, Some(&desk));
        settings.look.size = 48;
        fetch.tick(&mut settings, &mut pet, (800.0, 700.0), Some(hold), true, 0.05, 48.0, Some(&desk));
        let (held_painted, _, _) = painted_box(&fetch, &settings);
        assert!(held_painted * 4 < grown_painted, "a held toy stayed big after shrinking");
        fetch.tick(&mut settings, &mut pet, (800.0, 700.0), Some(hold), false, 0.05, 48.0, Some(&desk));
    }

    fn host_mode(pet: &mut Pet, settings: &Settings, pet_at: (f64, f64), reach: f64) {
        let local = |spot: Option<(f64, f64)>| {
            spot.map(|p| {
                pitterpat_core::raster::screen_to_ground(pitterpat_core::glam::vec2(
                    ((p.0 - pet_at.0) / reach) as f32,
                    ((p.1 - pet_at.1) / reach) as f32,
                ))
            })
        };
        pet.host(pitterpat_core::pet::House {
            live: settings.shown_home().is_some() && !settings.roam.follows(),
            focus: settings.roam == crate::settings::MoveMode::Focus,
            home: local(settings.shown_home()),
            home_style: settings.home_style,
            food: local(settings.shown_food()),
            water: local(settings.shown_water()),
            food_fill: settings.food_fill,
            water_fill: settings.water_fill,
            bowls: settings.show_bowls,
            hour: 12.0,
            tool: settings.tool,
            toy: pitterpat_core::yard::Toy::None,
            toy_size: settings.toy_size,
        });
    }

    fn walk_pet(
        desk: &Desk,
        pet: &mut Pet,
        at: (f64, f64),
        cursor: (f64, f64),
        reach: f64,
        clicked: bool,
    ) -> (f64, f64) {
        let toward = pitterpat_core::raster::screen_to_ground(pitterpat_core::glam::vec2(
            ((cursor.0 - at.0) / reach) as f32,
            ((cursor.1 - at.1) / reach) as f32,
        ));
        let travel = pet.update(
            0.05,
            pitterpat_core::pet::Input { pointer: Some(toward), clicked, ..Default::default() },
        );
        let step = pitterpat_core::raster::ground_to_screen(travel.extend(0.0));
        desk.walk(at, (step.x as f64 * reach, step.y as f64 * reach), Some(cursor))
    }

    fn throw_ball(
        fetch: &mut Fetch,
        settings: &mut Settings,
        pet: &mut Pet,
        desk: &Desk,
        at: (f64, f64),
        land: (f64, f64),
    ) {
        fetch.tick(settings, pet, at, None, false, 0.05, 96.0, Some(desk));
        let toy = fetch.toy_centre(0);
        let grab = (f64::from(toy.0), f64::from(toy.1));
        fetch.tick(settings, pet, at, Some(grab), true, 0.05, 96.0, Some(desk));
        fetch.tick(
            settings,
            pet,
            at,
            Some((grab.0 + (land.0 - grab.0) * 0.4, grab.1 + (land.1 - grab.1) * 0.4)),
            true,
            0.05,
            96.0,
            Some(desk),
        );
        fetch.tick(settings, pet, at, Some(land), false, 0.05, 96.0, Some(desk));
    }

    #[test]
    fn follow_returns_to_the_cursor_after_throw_playtime() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let mut settings = Settings {
            home: Some((960.0, 780.0)),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Follow,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = (1100.0, 800.0);
        throw_ball(&mut fetch, &mut settings, &mut pet, &desk, at, (1180.0, 8.0));
        let parked = pitterpat_core::glam::vec2(1180.0, 18.0);
        fetch.toys[0] = pitterpat_core::toys::Body::spawn(1, parked);
        fetch.toys[0].rest();
        fetch.ball = Some((f64::from(parked.x), f64::from(parked.y)));
        let mut cursor = (1280.0, 720.0);
        assert!(fetch.in_session(), "throw did not start Playtime");
        let mut left_before = fetch.session_left();
        for step in 0..80 {
            if step == 40 {
                settings.look.size = 128;
            }
            cursor.0 = 1180.0 + ((step % 40) as f64) * 6.0;
            let reach = if step >= 40 { 128.0 } else { 96.0 };
            host_mode(&mut pet, &settings, at, reach);
            fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, reach, Some(&desk));
            if step == 41 {
                assert!(fetch.session_left() < left_before, "size change reset the toy timer");
            }
            left_before = fetch.session_left();
            at = walk_pet(&desk, &mut pet, at, cursor, reach, false);
            if step < 8 {
                let ball = fetch.toy_centre(0);
                assert!(ball.1 < 80.0, "toy left the top border at {ball:?}");
            }
            assert!(fetch.in_session(), "Follow Playtime ended because the mouse moved");
        }
        fetch.set_session_left(0.05);
        fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, 128.0, Some(&desk));
        assert_eq!(fetch.play_act(), "idle");
        assert!(!fetch.in_session());
        assert!(!fetch.carrying);
        let start = at;
        cursor = (1680.0, 640.0);
        let start_gap = (cursor.0 - at.0).hypot(cursor.1 - at.1);
        for step in 0..50 {
            cursor.0 = 1680.0 + ((step % 20) as f64) * 4.0;
            host_mode(&mut pet, &settings, at, 128.0);
            fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, 128.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, cursor, 128.0, false);
        }
        let end_gap = (cursor.0 - at.0).hypot(cursor.1 - at.1);
        let ball = fetch.toy_centre(0);
        let ball_gap = (f64::from(ball.0) - at.0).hypot(f64::from(ball.1) - at.1);
        assert!(
            end_gap < 140.0 || end_gap + 40.0 < start_gap,
            "pet stayed at {at:?} instead of following {cursor:?} from {start:?}"
        );
        assert!(
            end_gap < ball_gap || end_gap < 140.0,
            "pet stayed with the toy at {ball:?} rather than the cursor {cursor:?}"
        );
        assert!(at.1 > 40.0, "pet stayed pinned at the top edge at {at:?}");
        assert!(!fetch.in_session(), "Follow Playtime kept going after it ended");
    }

    #[test]
    fn stay_home_returns_home_after_a_toy_episode_and_a_click_starts_the_watch() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let home = (960.0, 780.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut watch_pet = pet();
        watch_pet.temper.nap_after = 1.2;
        let at = home;
        throw_ball(&mut fetch, &mut settings, &mut watch_pet, &desk, at, (1180.0, 8.0));
        let cursor = (1400.0, 640.0);
        host_mode(&mut watch_pet, &settings, at, 96.0);
        fetch.hear_click(true, 0.05);
        fetch.tick(&mut settings, &mut watch_pet, at, Some(cursor), false, 0.05, 96.0, Some(&desk));
        assert!(fetch.in_session(), "a single click ended throw Playtime");
        assert!(!watch_pet.watching_home(), "a single click started the watch during Playtime");

        let mut fetch = Fetch::new();
        let mut home_pet = pet();
        home_pet.temper.nap_after = 1.2;
        let mut at = home;
        throw_ball(&mut fetch, &mut settings, &mut home_pet, &desk, at, (1180.0, 8.0));
        assert!(fetch.in_session(), "throw did not start Playtime");
        fetch.set_session_left(0.2);
        for _ in 0..8 {
            host_mode(&mut home_pet, &settings, at, 96.0);
            fetch.tick(
                &mut settings,
                &mut home_pet,
                at,
                Some((400.0, 200.0)),
                false,
                0.05,
                96.0,
                Some(&desk),
            );
            at = walk_pet(&desk, &mut home_pet, at, (400.0, 200.0), 96.0, false);
        }
        assert!(!fetch.in_session());
        assert!(!home_pet.following(), "plain mouse movement started a Stay home watch");
        let mut home_gap = (home.0 - at.0).hypot(home.1 - at.1);
        for _ in 0..240 {
            host_mode(&mut home_pet, &settings, at, 96.0);
            fetch.tick(
                &mut settings,
                &mut home_pet,
                at,
                Some((400.0, 200.0)),
                false,
                0.05,
                96.0,
                Some(&desk),
            );
            at = walk_pet(&desk, &mut home_pet, at, (400.0, 200.0), 96.0, false);
            home_gap = (home.0 - at.0).hypot(home.1 - at.1);
            if home_pet.settled_on_bed() {
                break;
            }
        }
        assert!(home_gap < 80.0, "Stay home pet stayed away from home at {at:?}");
        assert!(home_pet.settled_on_bed(), "Stay home pet did not nap on the bed at {at:?}");
    }

    #[test]
    fn focus_hides_toys_and_keeps_the_settings() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let home = (960.0, 780.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            show_bowls: true,
            food: Some((860.0, 820.0)),
            water: Some((1060.0, 820.0)),
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Focus,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = home;
        for _ in 0..80 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some((200.0, 120.0)), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, (200.0, 120.0), 96.0, false);
            assert!(!fetch.toys_out(), "Focus spawned a toy");
            assert!(!fetch.in_session(), "Focus started Playtime");
        }
        assert_eq!(settings.toys_out, 1);
        settings.roam = crate::settings::MoveMode::Stay;
        fetch.tick(&mut settings, &mut pet, at, Some((200.0, 120.0)), false, 0.05, 96.0, Some(&desk));
        assert!(fetch.toys_out(), "toys did not return in Stay home");
        assert_eq!(settings.toys_out, 1);
    }

    #[test]
    fn playtime_moves_a_bed_toy_off_the_bed_and_then_the_pet_naps() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let home = (960.0, 780.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        pet.temper.nap_after = 1.0;
        let mut at = home;
        fetch.tick(&mut settings, &mut pet, at, Some((400.0, 200.0)), false, 0.05, 96.0, Some(&desk));
        let start = fetch.toy_centre(0);
        let bed = f64::from(pitterpat_core::homes::reach(
            settings.home_style,
            pitterpat_core::homes::bed_scale_for(96.0),
        ));
        assert!(
            (f64::from(start.0) - home.0).hypot(f64::from(start.1) - home.1) < bed,
            "toy did not start on the bed at {start:?}"
        );
        let mut played = false;
        let mut left_bed = false;
        let mut sessions = 0;
        let mut was_session = false;
        for _ in 0..240 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some((400.0, 200.0)), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, (400.0, 200.0), 96.0, false);
            if fetch.in_session() && !was_session {
                sessions += 1;
            }
            was_session = fetch.in_session();
            if fetch.in_session() && !played {
                played = true;
                fetch.set_session_left(8.0);
            }
            let toy = fetch.toy_centre(0);
            if (f64::from(toy.0) - home.0).hypot(f64::from(toy.1) - home.1) > bed {
                left_bed = true;
            }
            if left_bed && fetch.in_session() {
                fetch.set_session_left(0.2);
            }
            if left_bed && played && !fetch.in_session() && pet.settled_on_bed() {
                break;
            }
        }
        assert!(played, "Playtime did not start with the toy on the bed");
        let toy = fetch.toy_centre(0);
        assert!(
            left_bed,
            "the first Playtime action left the toy on the bed at {toy:?} pet {at:?} act {} mood {:?}",
            fetch.play_act(),
            pet.mood()
        );
        assert!(sessions <= 2, "Playtime re-picked the bed toy in a tight loop");
        for _ in 0..160 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some((400.0, 200.0)), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, (400.0, 200.0), 96.0, false);
            if pet.settled_on_bed() && !fetch.in_session() {
                break;
            }
        }
        assert!(pet.settled_on_bed(), "pet did not nap after Playtime at {at:?}");
        assert!(!fetch.in_session());
    }

    #[test]
    fn stay_home_click_watch_lasts_thirty_seconds() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let home = (960.0, 780.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = home;
        let cursor = (1400.0, 640.0);
        for _ in 0..800 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, cursor, 96.0, false);
            if fetch.in_session() && fetch.session_left > 0.4 {
                fetch.set_session_left(0.3);
            }
            if pet.settled_on_bed() && !fetch.in_session() {
                break;
            }
        }
        assert!(pet.settled_on_bed(), "pet was not napping before the click");
        host_mode(&mut pet, &settings, at, 96.0);
        fetch.hear_click(true, 0.05);
        fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, 96.0, Some(&desk));
        pet.note_click(false);
        at = walk_pet(&desk, &mut pet, at, cursor, 96.0, true);
        assert!(pet.following(), "Stay home click did not start the watch");
        let start_gap = (cursor.0 - at.0).hypot(cursor.1 - at.1);
        for _ in 0..560 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, cursor, 96.0, false);
            assert!(pet.following(), "Stay home watch ended before 30 seconds");
            assert!(!fetch.in_session(), "Playtime overrode the Stay home watch");
        }
        let end_gap = (cursor.0 - at.0).hypot(cursor.1 - at.1);
        assert!(end_gap + 20.0 < start_gap || end_gap < 80.0, "pet did not stay with the cursor");
    }

    #[test]
    fn a_carried_ball_stays_put_when_dropped_and_does_not_jump_to_the_face() {
        let desk = idle_desk();
        let mut settings = Settings {
            home: Some((160.0, 420.0)),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Follow,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        fetch.tick(&mut settings, &mut pet, (200.0, 300.0), None, false, 0.05, 96.0, Some(&desk));
        let start = fetch.toy_centre(0);
        fetch.carried = Some(0);
        fetch.hold_carried(&pet, (200.0, 300.0));
        assert_eq!(fetch.toy_centre(0), start, "the ball jumped to the face while carried");
        let drop = (420.0, 260.0);
        fetch.drop_carried(drop);
        for _ in 0..20 {
            fetch.tick(
                &mut settings,
                &mut pet,
                (200.0, 300.0),
                Some((700.0, 80.0)),
                false,
                0.05,
                96.0,
                Some(&desk),
            );
        }
        let end = fetch.toy_centre(0);
        assert!(
            (f64::from(end.0) - drop.0).hypot(f64::from(end.1) - drop.1) < 8.0,
            "dropped ball snapped away from {drop:?} to {end:?}"
        );
    }

    #[test]
    fn a_double_click_ends_playtime_and_a_single_click_does_not() {
        let desk = idle_desk();
        let mut settings = Settings {
            home: Some((200.0, 300.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        wait_for_playtime(&mut fetch, &mut settings, &mut pet, &desk, (700.0, 80.0));
        fetch.hear_click(true, 0.05);
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((700.0, 80.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(fetch.in_session(), "a single click ended Playtime");
        fetch.hear_click(false, 0.2);
        fetch.hear_click(true, 0.2);
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((700.0, 80.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(!fetch.in_session(), "a double click did not end Playtime");
    }

    #[test]
    fn playtime_keeps_the_pet_with_a_corner_toy() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let home = (1715.0, 789.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = home;
        let cursor = (900.0, 500.0);
        fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, 96.0, Some(&desk));
        fetch.toys[1] = pitterpat_core::toys::Body::spawn(2, pitterpat_core::glam::vec2(1860.0, 100.0));
        fetch.toys[1].rest();
        for _ in 0..80 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, cursor, 96.0, false);
            if fetch.in_session() {
                break;
            }
        }
        assert!(fetch.in_session(), "Playtime did not start");
        fetch.set_session_left(28.0);
        let mut reached = false;
        let mut last_toy = fetch.toy_centre(1);
        let mut last_gap = f64::MAX;
        let mut leaving = 0;
        let mut waiting = 0.0;
        let mut hits = 0;
        let mut was_hit = false;
        for _ in 0..560 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, 96.0, Some(&desk));
            let before = at;
            at = walk_pet(&desk, &mut pet, at, cursor, 96.0, false);
            if !fetch.in_session() {
                break;
            }
            assert_ne!(fetch.play_act(), "home", "Playtime carried the toy home");
            assert!(!pet.walking_to_bed(), "Playtime sent the pet back to the bed");
            let toy = fetch.toy_centre(1);
            let toy_moved =
                (f64::from(toy.0) - f64::from(last_toy.0)).hypot(f64::from(toy.1) - f64::from(last_toy.1));
            let toy_gap = (f64::from(toy.0) - at.0).hypot(f64::from(toy.1) - at.1);
            let home_gap = (home.0 - at.0).hypot(home.1 - at.1);
            let home_before = (home.0 - before.0).hypot(home.1 - before.1);
            if toy_gap < 120.0 {
                reached = true;
            }
            let closing = toy_gap + 1.5 < last_gap;
            let near = toy_gap < 120.0;
            if toy_moved < 2.0 && !near && !closing && reached {
                leaving += 1;
            } else {
                leaving = 0;
            }
            assert!(leaving < 12, "pet wandered away from the toy at {at:?} toy {toy:?}");
            let toy_near_home = (f64::from(toy.0) - home.0).hypot(f64::from(toy.1) - home.1) < 160.0;
            if reached && !toy_near_home && home_gap + 8.0 < home_before && toy_gap > last_gap + 4.0 {
                panic!("pet headed home during Playtime from {before:?} to {at:?}");
            }
            let hit = matches!(fetch.play_act(), "bat" | "hard" | "pounce");
            if hit {
                was_hit = true;
            } else if was_hit && !fetch.committed() {
                hits += 1;
                was_hit = false;
                waiting = 0.0;
            }
            if hits > 0 && !fetch.committed() {
                waiting += 0.05;
                assert!(waiting <= 7.05, "next attack was not committed within 7 s");
            }
            if fetch.committed() && waiting > 0.0 {
                assert!(waiting >= 2.9, "next attack committed before the 3 s gap");
                waiting = 0.0;
            }
            if fetch.committed() && toy_gap > 120.0 && toy_moved < 2.0 {
                assert!(toy_gap <= last_gap + 2.0, "committed pet did not close on the toy");
            }
            last_toy = toy;
            last_gap = toy_gap;
        }
        assert!(reached, "pet never got near the corner toy");
        assert!(hits >= 1, "Playtime never finished a toy action");
        assert!(fetch.in_session() || fetch.nap_span() > 0.0);
    }

    #[test]
    fn playtime_reaches_or_scoops_edge_toys_at_each_size() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let spots = [(24.0, 24.0), (1896.0, 24.0), (24.0, 1056.0), (1896.0, 1056.0), (960.0, 18.0)];
        for size in [36.0, 96.0, 680.0] {
            for spot in spots {
                let home = (960.0, 780.0);
                let mut settings = Settings {
                    home: Some(home),
                    show_home: true,
                    gacha: false,
                    toys_out: 2,
                    roam: crate::settings::MoveMode::Stay,
                    playtime: true,
                    look: pitterpat_core::look::Look { size: size as u32, ..Default::default() },
                    ..Settings::default()
                };
                let mut fetch = Fetch::new();
                let mut pet = pet();
                let mut at = home;
                let cursor = (400.0, 400.0);
                fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, size, Some(&desk));
                fetch.toys[1] = pitterpat_core::toys::Body::spawn(
                    2,
                    pitterpat_core::glam::vec2(spot.0 as f32, spot.1 as f32),
                );
                fetch.toys[1].rest();
                for _ in 0..80 {
                    host_mode(&mut pet, &settings, at, size);
                    fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, size, Some(&desk));
                    at = walk_pet(&desk, &mut pet, at, cursor, size, false);
                    if fetch.in_session() {
                        break;
                    }
                }
                assert!(fetch.in_session(), "Playtime did not start at size {size}");
                fetch.set_session_left(20.0);
                let mut acted = false;
                let mut still = 0.0;
                let mut last = at;
                for _ in 0..500 {
                    host_mode(&mut pet, &settings, at, size);
                    fetch.tick(&mut settings, &mut pet, at, Some(cursor), false, 0.05, size, Some(&desk));
                    at = walk_pet(&desk, &mut pet, at, cursor, size, false);
                    if !fetch.in_session() {
                        break;
                    }
                    assert!(!pet.walking_to_bed(), "Playtime walked home at size {size}");
                    let moved = (at.0 - last.0).hypot(at.1 - last.1);
                    let hit = matches!(fetch.play_act(), "bat" | "hard" | "pounce");
                    if hit || moved > 0.4 {
                        still = 0.0;
                    } else {
                        still += 0.05;
                    }
                    assert!(still < 5.0, "pet stalled at {at:?} size {size} toy {spot:?}");
                    if hit {
                        acted = true;
                        break;
                    }
                    last = at;
                }
                let toy = fetch.toy_centre(1);
                let gap = (f64::from(toy.0) - at.0).hypot(f64::from(toy.1) - at.1);
                assert!(
                    acted || gap < size * 1.2,
                    "pet neither reached nor scooped the edge toy at size {size} spot {spot:?} gap {gap}"
                );
            }
        }
    }

    #[test]
    fn playtime_session_ends_on_time_even_mid_commit() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let mut settings = Settings {
            home: Some((1715.0, 789.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = (1715.0, 789.0);
        fetch.tick(&mut settings, &mut pet, at, Some((900.0, 500.0)), false, 0.05, 96.0, Some(&desk));
        fetch.toys[1] = pitterpat_core::toys::Body::spawn(2, pitterpat_core::glam::vec2(1860.0, 40.0));
        fetch.toys[1].rest();
        for _ in 0..80 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some((900.0, 500.0)), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, (900.0, 500.0), 96.0, false);
            if fetch.in_session() && fetch.committed() {
                break;
            }
        }
        assert!(fetch.committed(), "Playtime never committed");
        fetch.set_session_left(0.2);
        for _ in 0..8 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some((900.0, 500.0)), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, (900.0, 500.0), 96.0, false);
            if !fetch.in_session() {
                break;
            }
        }
        assert!(!fetch.in_session(), "session stayed open after its deadline");
        assert!(fetch.nap_span() >= 180.0, "nap did not start when the session ended");
    }

    #[test]
    fn playtime_stays_with_the_toy_until_the_session_ends() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let home = (960.0, 780.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = home;
        fetch.tick(&mut settings, &mut pet, at, None, false, 0.05, 96.0, Some(&desk));
        fetch.toys[0] = pitterpat_core::toys::Body::spawn(1, pitterpat_core::glam::vec2(40.0, 400.0));
        fetch.toys[0].rest();
        fetch.ball = Some((40.0, 400.0));
        for _ in 0..80 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some((400.0, 200.0)), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, (400.0, 200.0), 96.0, false);
            if fetch.in_session() {
                break;
            }
        }
        assert!(fetch.in_session(), "Playtime did not start");
        fetch.set_session_left(4.0);
        let mut home_trips = 0;
        let mut was_far = false;
        for _ in 0..70 {
            host_mode(&mut pet, &settings, at, 96.0);
            fetch.tick(&mut settings, &mut pet, at, Some((400.0, 200.0)), false, 0.05, 96.0, Some(&desk));
            at = walk_pet(&desk, &mut pet, at, (400.0, 200.0), 96.0, false);
            let toy = fetch.toy_centre(0);
            let near_toy = (f64::from(toy.0) - at.0).hypot(f64::from(toy.1) - at.1) < 140.0;
            let near_home = (home.0 - at.0).hypot(home.1 - at.1) < 80.0;
            if near_toy {
                was_far = true;
            }
            if was_far && near_home && fetch.in_session() {
                home_trips += 1;
                was_far = false;
            }
            assert_ne!(fetch.play_act(), "mouse");
            assert_ne!(fetch.play_act(), "home");
        }
        assert!(home_trips == 0, "pet ping-ponged home during Playtime");
    }

    #[test]
    fn focus_stays_on_the_bed_with_calm_actions() {
        let desk = Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }]);
        let home = (960.0, 780.0);
        for reach in [36.0, 96.0, 680.0] {
            let mut settings = Settings {
                home: Some(home),
                show_home: true,
                show_bowls: true,
                food: Some((860.0, 820.0)),
                water: Some((1060.0, 820.0)),
                gacha: false,
                toys_out: 16,
                roam: crate::settings::MoveMode::Focus,
                playtime: true,
                look: Look { size: reach as u32, ..Look::default() },
                ..Settings::default()
            };
            let mut fetch = Fetch::new();
            let mut pet = pet();
            pet.tuck_away();
            pet.emerge();
            let mut at = home;
            let mut bed = None;
            let mut clock = 0.0f32;
            let mut rest_at = None;
            let mut last_act = None;
            let mut acting = false;
            let mut turns = 0;
            let mut heading = pet.heading();
            for step in 0..12_200 {
                host_mode(&mut pet, &settings, at, reach);
                fetch.tick(
                    &mut settings,
                    &mut pet,
                    at,
                    Some((200.0, 120.0)),
                    false,
                    0.05,
                    reach,
                    Some(&desk),
                );
                at = walk_pet(&desk, &mut pet, at, (200.0, 120.0), reach, step % 40 == 0);
                clock += 0.05;
                assert!(!fetch.toys_out() && !fetch.in_session());
                if pet.mood() == Some(Mood::Nap) && bed.is_none() {
                    bed = Some(at);
                    rest_at = Some(clock);
                }
                if let Some(bed) = bed {
                    assert!(
                        (at.0 - bed.0).hypot(at.1 - bed.1) < 1.5,
                        "Focus left the bed at {at:?} from {bed:?} size {reach}"
                    );
                    assert!(pet.mood().is_some(), "Focus walked or turned at size {reach}");
                }
                let calm = matches!(
                    pet.mood(),
                    Some(
                        Mood::Wake
                            | Mood::Yawn
                            | Mood::Scratch
                            | Mood::Idle
                            | pitterpat_core::moves::Mood::Trick(_)
                    )
                );
                if pet.mood() == Some(Mood::Nap) && !acting && rest_at.is_none() {
                    rest_at = Some(clock);
                }
                if calm && !acting {
                    let started = rest_at.expect("Focus napped before acting");
                    let gap = clock - started;
                    assert!((29.5..=60.5).contains(&gap), "Focus action gap {gap} at size {reach}");
                    last_act = Some(clock);
                    rest_at = None;
                    acting = true;
                    heading = pet.heading();
                }
                if !calm {
                    acting = false;
                }
                if bed.is_some() && pet.mood().is_none() {
                    turns += 1;
                }
                if bed.is_some() {
                    let delta = (pet.heading() - heading).abs();
                    let spun = delta.min((delta - std::f32::consts::TAU).abs());
                    assert!(spun < 0.35, "Focus spun in place by {spun} at size {reach}");
                    heading = pet.heading();
                }
            }
            assert!(bed.is_some(), "Focus did not settle on the bed at size {reach}");
            assert_eq!(turns, 0, "Focus turned in place at size {reach}");
            assert!(last_act.is_some(), "Focus never did a calm action at size {reach}");
        }
    }

    #[test]
    fn playtime_and_nap_rolls_stay_inside_their_bounds() {
        let desk = idle_desk();
        for seed in 1..24 {
            let mut settings = Settings {
                home: Some((200.0, 300.0)),
                show_home: true,
                gacha: false,
                toys_out: 2,
                roam: crate::settings::MoveMode::Stay,
                playtime: true,
                ..Settings::default()
            };
            let mut fetch = Fetch::new();
            fetch.seed = seed;
            let mut pet = pet();
            wait_for_playtime(&mut fetch, &mut settings, &mut pet, &desk, (700.0, 80.0));
            let session = fetch.session_span();
            assert!((30.0..=300.0).contains(&session), "seed {seed} session {session}");
            fetch.set_session_left(0.05);
            fetch.tick(
                &mut settings,
                &mut pet,
                (200.0, 300.0),
                Some((700.0, 80.0)),
                false,
                0.05,
                96.0,
                Some(&desk),
            );
            let nap = fetch.nap_span();
            assert!((180.0..=420.0).contains(&nap), "seed {seed} nap {nap}");
        }
    }

    #[test]
    fn playtime_starts_again_when_the_nap_ends() {
        let desk = idle_desk();
        let mut settings = Settings {
            home: Some((200.0, 300.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        wait_for_playtime(&mut fetch, &mut settings, &mut pet, &desk, (700.0, 80.0));
        fetch.set_session_left(0.05);
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((700.0, 80.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(!fetch.in_session());
        fetch.nap_left = 0.05;
        for _ in 0..8 {
            fetch.tick(
                &mut settings,
                &mut pet,
                (200.0, 300.0),
                Some((700.0, 80.0)),
                false,
                0.05,
                96.0,
                Some(&desk),
            );
            if fetch.in_session() {
                break;
            }
        }
        assert!(fetch.in_session(), "Playtime did not start after the nap");
        assert!((30.0..=300.0).contains(&fetch.session_span()));
    }

    fn stay_desk() -> Desk {
        Desk::new(vec![crate::desk::Screen {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
            scale: 1.0,
            density: 1.0,
        }])
    }

    fn stay_step(
        desk: &Desk,
        fetch: &mut Fetch,
        settings: &mut Settings,
        pet: &mut Pet,
        at: (f64, f64),
        pointer: (f64, f64),
        buttons: (bool, bool),
    ) -> (f64, f64) {
        let (clicked, held) = buttons;
        let reach = 128.0;
        host_mode(pet, settings, at, reach);
        let on_toy = fetch.blocks_click(settings, Some(pointer));
        fetch.hear_click(clicked && !on_toy, 1.0 / 60.0);
        fetch.tick(settings, pet, at, Some(pointer), held, 1.0 / 60.0, reach, Some(desk));
        let toy_click = on_toy || fetch.toy_in_hand() || fetch.blocks_click(settings, Some(pointer));
        let pet_click = clicked && !toy_click && (fetch.doubled_click() || !fetch.play_session());
        if pet_click {
            pet.note_click(false);
        }
        walk_pet(desk, pet, at, pointer, reach, pet_click)
    }

    #[test]
    fn stay_home_toy_press_does_not_start_the_watch() {
        let desk = stay_desk();
        let home = (960.0, 780.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            show_bowls: true,
            food: Some((900.0, 820.0)),
            water: Some((1020.0, 820.0)),
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = home;
        for _ in 0..10 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, home, (false, false));
        }
        let ball = fetch.toy_centre(0);
        let grab = (f64::from(ball.0), f64::from(ball.1));
        let _ = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, grab, (true, true));
        assert!(fetch.toy_in_hand(), "press on the ball did not grab it");
        assert!(!pet.watching_home(), "press on the ball started the Stay home watch");
    }

    #[test]
    fn stay_home_throw_wins_over_the_watch() {
        let desk = stay_desk();
        let home = (960.0, 780.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = home;
        for _ in 0..10 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, home, (false, false));
        }
        pet.note_click(false);
        let ball = fetch.toy_centre(0);
        let grab = (f64::from(ball.0), f64::from(ball.1));
        at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, grab, (true, true));
        at = stay_step(
            &desk,
            &mut fetch,
            &mut settings,
            &mut pet,
            at,
            (grab.0 + 90.0, grab.1 - 140.0),
            (false, true),
        );
        at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, (1500.0, 220.0), (false, false));
        assert!(fetch.in_session(), "throw did not start");
        let start = at;
        let toy = fetch.toy_centre(0);
        let cursor = (360.0, 280.0);
        for _ in 0..120 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, cursor, (false, false));
        }
        let toy_gain = (f64::from(toy.0) - start.0).hypot(f64::from(toy.1) - start.1)
            - (f64::from(fetch.toy_centre(0).0) - at.0).hypot(f64::from(fetch.toy_centre(0).1) - at.1);
        let cursor_gain =
            (cursor.0 - start.0).hypot(cursor.1 - start.1) - (cursor.0 - at.0).hypot(cursor.1 - at.1);
        assert!(toy_gain > 40.0, "pet did not chase the thrown ball, gain {toy_gain:.0}");
        assert!(toy_gain > cursor_gain, "watch beat the throw");
    }

    #[test]
    fn stay_home_throw_during_the_nap_wakes_the_chase() {
        let desk = stay_desk();
        let home = (1507.0, 463.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            show_bowls: true,
            food: Some((1682.0, 463.0)),
            water: Some((1682.0, 573.0)),
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            look: Look { size: 128, ..Look::default() },
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = home;
        for _ in 0..10 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, home, (false, false));
        }
        fetch.begin_nap(&mut pet);
        let ball = fetch.toy_centre(0);
        let grab = (f64::from(ball.0), f64::from(ball.1));
        at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, grab, (true, true));
        at = stay_step(
            &desk,
            &mut fetch,
            &mut settings,
            &mut pet,
            at,
            (grab.0 - 180.0, grab.1 + 80.0),
            (false, true),
        );
        at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, (640.0, 860.0), (false, false));
        assert!(fetch.in_session(), "nap throw did not start");
        let start = at;
        let toy = fetch.toy_centre(0);
        for _ in 0..150 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, (400.0, 300.0), (false, false));
        }
        let toy_gain = (f64::from(toy.0) - start.0).hypot(f64::from(toy.1) - start.1)
            - (f64::from(fetch.toy_centre(0).0) - at.0).hypot(f64::from(fetch.toy_centre(0).1) - at.1);
        assert!(toy_gain > 40.0, "nap kept the pet from the thrown ball, gain {toy_gain:.0}");
    }

    #[test]
    fn stay_home_hungry_pet_walks_home_past_a_bowl_beside_the_bed() {
        let desk = stay_desk();
        let home = (1507.0, 463.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            home_style: 2,
            show_bowls: true,
            food: Some((1682.0, 463.0)),
            water: Some((1682.0, 573.0)),
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            look: Look { size: 128, ..Look::default() },
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        pet.needs.hunger = 0.30;
        pet.needs.thirst = 0.84;
        let mut at = (802.0, 998.0);
        let cursor = (400.0, 400.0);
        fetch.begin_nap(&mut pet);
        let mut arrived = false;
        let mut slow = 0;
        for step in 0..1400 {
            let before = at;
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, cursor, (false, false));
            let speed = (at.0 - before.0).hypot(at.1 - before.1) / 0.05;
            if step > 20 && !arrived && speed < 40.0 && (home.0 - at.0).hypot(home.1 - at.1) > 120.0 {
                slow += 1;
            }
            if pet.settled_on_bed() || (home.0 - at.0).hypot(home.1 - at.1) < 80.0 {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "hungry pet did not finish the walk home past the bowl, ended at {at:?}");
        assert!(pet.needs.hunger < 0.45, "hungry pet ate before reaching the bed");
        assert!(slow < 40, "hungry pet crawled on the walk home, {slow} slow frames");
        let mut ate = pet.needs.hunger > 0.5;
        for _ in 0..900 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, cursor, (false, false));
            ate |= pet.needs.hunger > 0.5;
            if ate {
                break;
            }
        }
        assert!(
            ate,
            "after reaching the bed the hungry pet did not eat, hunger {:.2} at {at:?} mood {:?} settled {} walking {} wants {} home_nap {}",
            pet.needs.hunger,
            pet.mood(),
            pet.settled_on_bed(),
            pet.walking_to_bed(),
            pet.wants_bowl(),
            fetch.home_nap
        );
    }

    #[test]
    fn stay_home_click_away_from_a_toy_starts_the_watch() {
        let desk = stay_desk();
        let home = (960.0, 780.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let mut at = (720.0, 640.0);
        let cursor = (400.0, 320.0);
        for _ in 0..8 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, cursor, (false, false));
        }
        at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, cursor, (true, false));
        assert!(pet.watching_home(), "click away from the toy did not start the watch");
        let start = at;
        for _ in 0..100 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, cursor, (false, false));
        }
        let before = (cursor.0 - start.0).hypot(cursor.1 - start.1);
        let after = (cursor.0 - at.0).hypot(cursor.1 - at.1);
        assert!(after + 20.0 < before, "watch did not bring the pet toward the cursor");
    }

    #[test]
    fn follow_double_click_ends_throw_playtime_and_a_single_click_does_not() {
        let desk = idle_desk();
        let mut settings = Settings {
            home: Some((160.0, 420.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Follow,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        throw_follow(&mut fetch, &mut settings, &mut pet, &desk);
        assert!(fetch.in_session(), "throw did not start Playtime");
        fetch.hear_click(true, 0.05);
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((700.0, 80.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(fetch.in_session(), "a single click ended Follow Playtime");
        fetch.hear_click(false, 0.2);
        fetch.hear_click(true, 0.2);
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((700.0, 80.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(!fetch.in_session(), "a double click did not end Follow Playtime");
    }

    #[test]
    fn stay_home_throw_during_scheduled_playtime_keeps_the_session() {
        let desk = idle_desk();
        let mut settings = Settings {
            home: Some((200.0, 300.0)),
            show_home: true,
            gacha: false,
            toys_out: 2,
            roam: crate::settings::MoveMode::Stay,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        wait_for_playtime(&mut fetch, &mut settings, &mut pet, &desk, (700.0, 80.0));
        let span = fetch.session_span();
        fetch.set_session_left(18.0);
        let toy = fetch.toy_centre(1);
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((f64::from(toy.0), f64::from(toy.1))),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((f64::from(toy.0) + 90.0, f64::from(toy.1) - 40.0)),
            true,
            0.05,
            96.0,
            Some(&desk),
        );
        fetch.tick(
            &mut settings,
            &mut pet,
            (200.0, 300.0),
            Some((f64::from(toy.0) + 150.0, f64::from(toy.1) - 70.0)),
            false,
            0.05,
            96.0,
            Some(&desk),
        );
        assert!(fetch.in_session(), "throw ended the scheduled Playtime session");
        assert_eq!(fetch.session_span(), span, "throw restarted the scheduled session");
        assert!(
            fetch.session_left() > 17.0,
            "throw shortened the scheduled session to {}",
            fetch.session_left()
        );
        assert!((30.0..=300.0).contains(&span), "scheduled session {span}");
    }

    #[test]
    fn stay_home_throw_playtime_walks_home_before_the_bowl() {
        let desk = stay_desk();
        let home = (1507.0, 463.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            home_style: 2,
            show_bowls: true,
            food: Some((1682.0, 463.0)),
            water: Some((1682.0, 573.0)),
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: false,
            look: Look { size: 128, ..Look::default() },
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        pet.needs.hunger = 0.30;
        pet.needs.thirst = 0.84;
        let mut at = home;
        let cursor = (400.0, 400.0);
        for _ in 0..8 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, cursor, (false, false));
        }
        let ball = fetch.toy_centre(0);
        let grab = (f64::from(ball.0), f64::from(ball.1));
        at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, grab, (true, true));
        at = stay_step(
            &desk,
            &mut fetch,
            &mut settings,
            &mut pet,
            at,
            (grab.0 - 220.0, grab.1 + 160.0),
            (false, true),
        );
        at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, (802.0, 998.0), (false, false));
        assert!(fetch.in_session(), "throw did not start Playtime");
        fetch.set_session_left(0.01);
        at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, cursor, (false, false));
        assert!(!fetch.in_session(), "throw Playtime did not end");
        let mut arrived = false;
        for _ in 0..1400 {
            at = stay_step(&desk, &mut fetch, &mut settings, &mut pet, at, cursor, (false, false));
            if pet.settled_on_bed() || (home.0 - at.0).hypot(home.1 - at.1) < 80.0 {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "pet did not walk home after throw Playtime, ended at {at:?}");
        assert!(pet.needs.hunger < 0.45, "hungry pet ate before walking home");
    }

    #[test]
    fn stay_home_double_click_ends_throw_playtime() {
        let desk = stay_desk();
        let home = (960.0, 780.0);
        let mut settings = Settings {
            home: Some(home),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Stay,
            playtime: false,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut pet = pet();
        let at = home;
        throw_ball(&mut fetch, &mut settings, &mut pet, &desk, at, (1180.0, 8.0));
        assert!(fetch.in_session(), "throw did not start Playtime");
        fetch.hear_click(true, 0.05);
        fetch.tick(&mut settings, &mut pet, at, Some((1400.0, 640.0)), false, 0.05, 96.0, Some(&desk));
        assert!(fetch.in_session(), "a single click ended Stay home throw Playtime");
        fetch.hear_click(false, 0.2);
        fetch.hear_click(true, 0.2);
        fetch.tick(&mut settings, &mut pet, at, Some((1400.0, 640.0)), false, 0.05, 96.0, Some(&desk));
        assert!(!fetch.in_session(), "a double click did not end Stay home throw Playtime");
    }

    fn scenario_step(
        desk: &Desk,
        fetch: &mut Fetch,
        settings: &mut Settings,
        animal: &mut Pet,
        at: (f64, f64),
        cursor: (f64, f64),
        reach: f64,
    ) -> (f64, f64) {
        host_mode(animal, settings, at, reach);
        fetch.hear_click(false, 0.05);
        fetch.tick(settings, animal, at, Some(cursor), false, 0.05, reach, Some(desk));
        walk_pet(desk, animal, at, cursor, reach, false)
    }

    #[test]
    fn headless_scenario_pass() {
        let desk = stay_desk();
        let mut report = Vec::new();

        let mut settings = Settings {
            home: Some((960.0, 780.0)),
            show_home: true,
            gacha: false,
            toys_out: 1,
            roam: crate::settings::MoveMode::Follow,
            playtime: true,
            ..Settings::default()
        };
        let mut fetch = Fetch::new();
        let mut animal = pet();
        let mut at = (1100.0, 800.0);
        throw_ball(&mut fetch, &mut settings, &mut animal, &desk, at, (1280.0, 420.0));
        let span = fetch.session_span();
        assert!(fetch.in_session(), "Follow throw did not start Playtime");
        assert!((10.0..=60.0).contains(&span), "Follow Playtime span {span}");
        let cursor = (1680.0, 640.0);
        let toy = fetch.toy_centre(0);
        let start_toy = (f64::from(toy.0) - at.0).hypot(f64::from(toy.1) - at.1);
        let mut chased = false;
        let mut played = 0.0;
        while fetch.in_session() && played < 65.0 {
            at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, cursor, 96.0);
            played += 0.05;
            let live = fetch.toy_centre(0);
            if (f64::from(live.0) - at.0).hypot(f64::from(live.1) - at.1) + 40.0 < start_toy {
                chased = true;
            }
        }
        assert!(!fetch.in_session(), "Follow Playtime lasted past a minute");
        assert!(
            played + 0.15 >= span && played <= span + 0.2,
            "Follow Playtime ran {played:.1}s, span {span:.1}s"
        );
        assert!(chased, "Follow pet did not chase the thrown toy");
        let start_gap = (cursor.0 - at.0).hypot(cursor.1 - at.1);
        for _ in 0..80 {
            at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, cursor, 96.0);
        }
        let end_gap = (cursor.0 - at.0).hypot(cursor.1 - at.1);
        assert!(
            end_gap + 40.0 < start_gap || end_gap < 140.0,
            "Follow pet did not return to the cursor, gap {end_gap:.0} from {start_gap:.0}"
        );
        report.push(format!("Follow throw: PASS span {span:.1}s, chased, back to cursor in {played:.1}s"));

        settings.roam = crate::settings::MoveMode::Stay;
        settings.playtime = false;
        let home = (960.0, 780.0);
        let mut fetch = Fetch::new();
        let mut animal = pet();
        let mut at = home;
        for _ in 0..10 {
            at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, home, 96.0);
        }
        throw_ball(&mut fetch, &mut settings, &mut animal, &desk, at, (1280.0, 360.0));
        assert!(fetch.in_session(), "Stay home idle throw did not start Playtime");
        let toy = fetch.toy_centre(0);
        let start = at;
        for _ in 0..80 {
            at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, (400.0, 300.0), 96.0);
        }
        let toy_gain = (f64::from(toy.0) - start.0).hypot(f64::from(toy.1) - start.1)
            - (f64::from(fetch.toy_centre(0).0) - at.0).hypot(f64::from(fetch.toy_centre(0).1) - at.1);
        assert!(toy_gain > 40.0, "Stay home idle pet did not chase, gain {toy_gain:.0}");
        report.push(format!("Stay home throw while idle: PASS chase gain {toy_gain:.0}px"));

        settings.playtime = true;
        let mut fetch = Fetch::new();
        let mut animal = pet();
        let mut at = home;
        fetch.begin_nap(&mut animal);
        for _ in 0..40 {
            at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, (400.0, 300.0), 96.0);
        }
        throw_ball(&mut fetch, &mut settings, &mut animal, &desk, at, (1280.0, 360.0));
        assert!(fetch.in_session(), "Stay home nap throw did not start Playtime");
        let toy = fetch.toy_centre(0);
        let start = at;
        for _ in 0..100 {
            at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, (400.0, 300.0), 96.0);
        }
        let toy_gain = (f64::from(toy.0) - start.0).hypot(f64::from(toy.1) - start.1)
            - (f64::from(fetch.toy_centre(0).0) - at.0).hypot(f64::from(fetch.toy_centre(0).1) - at.1);
        assert!(toy_gain > 40.0, "Stay home nap kept the pet from the toy, gain {toy_gain:.0}");
        assert!(!animal.settled_on_bed(), "Stay home nap throw left the pet asleep");
        report.push(format!("Stay home throw while napping: PASS woke and chased, gain {toy_gain:.0}px"));

        settings.roam = crate::settings::MoveMode::Follow;
        let mut fetch = Fetch::new();
        let mut animal = pet();
        let mut at = (1100.0, 800.0);
        throw_ball(&mut fetch, &mut settings, &mut animal, &desk, at, (1280.0, 420.0));
        fetch.hear_click(true, 0.05);
        fetch.tick(&mut settings, &mut animal, at, Some(cursor), false, 0.05, 96.0, Some(&desk));
        assert!(fetch.in_session(), "Follow single click ended Playtime");
        fetch.hear_click(false, 0.2);
        fetch.hear_click(true, 0.2);
        fetch.tick(&mut settings, &mut animal, at, Some(cursor), false, 0.05, 96.0, Some(&desk));
        assert!(!fetch.in_session(), "Follow double click did not end Playtime");
        let start_gap = (cursor.0 - at.0).hypot(cursor.1 - at.1);
        for _ in 0..80 {
            at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, cursor, 96.0);
        }
        let end_gap = (cursor.0 - at.0).hypot(cursor.1 - at.1);
        assert!(
            end_gap + 40.0 < start_gap || end_gap < 140.0,
            "Follow double click did not resume following"
        );
        report.push(
            "Follow double-click exit: PASS single click kept Playtime, double click returned to the cursor"
                .into(),
        );

        settings.roam = crate::settings::MoveMode::Stay;
        let mut fetch = Fetch::new();
        let mut animal = pet();
        let at = home;
        throw_ball(&mut fetch, &mut settings, &mut animal, &desk, at, (1280.0, 360.0));
        fetch.hear_click(true, 0.05);
        fetch.tick(&mut settings, &mut animal, at, Some((400.0, 300.0)), false, 0.05, 96.0, Some(&desk));
        assert!(fetch.in_session(), "Stay home single click ended Playtime");
        fetch.hear_click(false, 0.2);
        fetch.hear_click(true, 0.2);
        fetch.tick(&mut settings, &mut animal, at, Some((400.0, 300.0)), false, 0.05, 96.0, Some(&desk));
        assert!(!fetch.in_session(), "Stay home double click did not end Playtime");
        report.push(
            "Stay home double-click exit: PASS single click kept Playtime, double click ended it".into(),
        );

        settings.playtime = true;
        let mut fetch = Fetch::new();
        let mut animal = pet();
        wait_for_playtime(&mut fetch, &mut settings, &mut animal, &desk, (700.0, 80.0));
        let span = fetch.session_span();
        fetch.set_session_left(22.0);
        let before = fetch.session_left();
        throw_ball(&mut fetch, &mut settings, &mut animal, &desk, (200.0, 300.0), (360.0, 180.0));
        assert!(fetch.in_session(), "throw ended the scheduled session");
        assert_eq!(fetch.session_span(), span, "throw restarted the scheduled session");
        assert!(
            fetch.session_left() <= before && fetch.session_left() > before - 1.0,
            "throw changed the scheduled timer from {before} to {}",
            fetch.session_left()
        );
        report.push(format!(
            "Throw during scheduled session: PASS span {span:.1}s kept, {:.1}s left",
            fetch.session_left()
        ));

        for (label, hunger, thirst) in [("hungry", 0.30, 0.84), ("thirsty", 0.84, 0.30)] {
            settings.playtime = false;
            settings.show_bowls = true;
            settings.home_style = 2;
            settings.food = Some((1682.0, 463.0));
            settings.water = Some((1682.0, 573.0));
            settings.home = Some((1507.0, 463.0));
            settings.look.size = 128;
            let home = (1507.0, 463.0);
            let mut fetch = Fetch::new();
            let mut animal = pet();
            animal.needs.hunger = hunger;
            animal.needs.thirst = thirst;
            let mut at = home;
            throw_ball(&mut fetch, &mut settings, &mut animal, &desk, at, (802.0, 998.0));
            assert!(fetch.in_session(), "{label} throw did not start Playtime");
            fetch.set_session_left(0.01);
            at = (802.0, 998.0);
            at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, (400.0, 400.0), 128.0);
            assert!(!fetch.in_session(), "{label} Playtime did not end");
            let mut slow = 0;
            let mut arrived = false;
            let mut speeds = Vec::new();
            for step in 0..1400 {
                let before = at;
                at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, (400.0, 400.0), 128.0);
                let speed = (at.0 - before.0).hypot(at.1 - before.1) / 0.05;
                if step > 20 && !arrived && (home.0 - at.0).hypot(home.1 - at.1) > 120.0 {
                    speeds.push(speed);
                    if speed < 40.0 {
                        slow += 1;
                    }
                }
                if animal.settled_on_bed() || (home.0 - at.0).hypot(home.1 - at.1) < 80.0 {
                    arrived = true;
                    break;
                }
            }
            let median = if speeds.is_empty() {
                0.0
            } else {
                let mut sorted = speeds.clone();
                sorted.sort_by(|a, b| a.total_cmp(b));
                sorted[sorted.len() / 2]
            };
            assert!(arrived, "{label} pet did not walk home, ended at {at:?}");
            assert!(slow < 40, "{label} pet crawled home, {slow} slow frames, median {median:.0}px/s");
            assert!(median > 40.0, "{label} walk home median speed {median:.0}px/s");
            if label == "hungry" {
                assert!(animal.needs.hunger < 0.45, "hungry pet ate before reaching the bed");
            } else {
                assert!(animal.needs.thirst < 0.45, "thirsty pet drank before reaching the bed");
            }
            report.push(format!(
                "Walk home after Playtime ({label}, bowls by the bed): PASS median {median:.0}px/s, arrived before eating or drinking"
            ));
        }

        settings.roam = crate::settings::MoveMode::Focus;
        settings.playtime = true;
        settings.toys_out = 1;
        settings.show_home = true;
        settings.home = Some((960.0, 780.0));
        settings.look.size = 96;
        let mut fetch = Fetch::new();
        let mut animal = pet();
        let mut at = (960.0, 780.0);
        let start = at;
        for step in 0..200 {
            let cursor = (400.0 + step as f64, 300.0);
            at = scenario_step(&desk, &mut fetch, &mut settings, &mut animal, at, cursor, 96.0);
        }
        let drift = (at.0 - start.0).hypot(at.1 - start.1);
        assert!(!fetch.toy_live(0), "Focus showed a toy");
        assert!(!fetch.in_session(), "Focus started Playtime");
        assert!(drift < 24.0, "Focus pet left the bed, drift {drift:.0}px");
        report.push(format!("Focus staying put: PASS drift {drift:.1}px, no toys"));

        for line in &report {
            println!("{line}");
        }
    }
}
