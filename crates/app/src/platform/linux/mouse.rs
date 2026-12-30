#![allow(unsafe_code)]

use rustix::fs::{Mode, OFlags};
use rustix::ioctl::{Opcode, Setter, ioctl, opcode};
use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;

const EVENT: usize = std::mem::size_of::<libc_time::Pair>() + 8;
const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_REL: u16 = 2;
const SYN_REPORT: u16 = 0;
const SYN_DROPPED: u16 = 3;
const BTN_LEFT: u16 = 0x110;
const REL_WHEEL: u16 = 8;
const REL_WHEEL_HI_RES: u16 = 11;
const FINE_STEPS_PER_NOTCH: f32 = 120.0;

mod libc_time {
    pub struct Pair(#[allow(dead_code)] [std::ffi::c_long; 2]);
}

pub struct Mice {
    mice: Vec<(File, Hand)>,
}

impl Mice {
    pub fn open() -> Mice {
        let mut paths = BTreeSet::new();
        for folder in ["/dev/input/by-id", "/dev/input/by-path"] {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                if entry.file_name().to_string_lossy().ends_with("-event-mouse")
                    && let Ok(p) = entry.path().canonicalize()
                {
                    paths.insert(p);
                }
            }
        }
        let mice = paths
            .into_iter()
            .filter_map(|p| {
                rustix::fs::open(p, OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC, Mode::empty()).ok()
            })
            .map(File::from)
            .filter(|f| leave_out_all_but_left_button_and_wheel(f).is_ok())
            .map(|f| (f, Hand::default()))
            .collect();
        Mice { mice }
    }

    pub fn listen(&mut self) {
        let mut buffer = [0u8; EVENT * 64];
        self.mice.retain_mut(|(file, hand)| {
            loop {
                match file.read(&mut buffer) {
                    Ok(0) => return false,
                    Ok(n) => buffer[..n].as_chunks::<EVENT>().0.iter().for_each(|e| hand.feel(e)),
                    Err(e) => return e.kind() == std::io::ErrorKind::WouldBlock,
                }
            }
        });
    }

    pub fn clicked(&mut self) -> bool {
        self.mice.iter_mut().fold(false, |any, (_, h)| std::mem::take(&mut h.pressed) || any)
    }

    pub fn released(&mut self) -> bool {
        self.mice.iter_mut().fold(false, |any, (_, h)| std::mem::take(&mut h.released) || any)
    }

    pub fn held(&self) -> bool {
        self.mice.iter().any(|(_, h)| h.down)
    }

    pub fn scrolled(&mut self) -> f32 {
        self.mice.iter_mut().map(|(_, h)| std::mem::take(&mut h.scroll)).sum()
    }
}

#[repr(C)]
struct Mask {
    kind: u32,
    bytes: u32,
    codes: u64,
}

fn leave_out_all_but_left_button_and_wheel(mouse: &File) -> rustix::io::Result<()> {
    const SET_MASK: Opcode = opcode::write::<Mask>(b'E', 0x93);
    let wanted: [(u16, &[u16]); 3] =
        [(EV_KEY, &[BTN_LEFT]), (EV_REL, &[REL_WHEEL, REL_WHEEL_HI_RES]), (EV_SYN, &[EV_KEY, EV_REL])];
    for (kind, codes) in wanted {
        let bits = bits(codes);
        let mask = Mask { kind: kind.into(), bytes: bits.len() as u32, codes: bits.as_ptr() as u64 };
        unsafe { ioctl(mouse, Setter::<SET_MASK, Mask>::new(mask))? };
    }
    Ok(())
}

fn bits(codes: &[u16]) -> [u8; 96] {
    let mut bits = [0; 96];
    for code in codes {
        bits[usize::from(code / 8)] |= 1 << (code % 8);
    }
    bits
}

#[derive(Default)]
struct Hand {
    down: bool,
    pressed: bool,
    released: bool,
    scroll: f32,
    coarse: i32,
    fine: i32,
    is_fine: bool,
}

impl Hand {
    fn feel(&mut self, event: &[u8; EVENT]) {
        let at = EVENT - 8;
        let word = |i: usize| u16::from_ne_bytes([event[at + i], event[at + i + 1]]);
        let value = i32::from_ne_bytes([event[at + 4], event[at + 5], event[at + 6], event[at + 7]]);
        match (word(0), word(2)) {
            (EV_KEY, BTN_LEFT) => {
                self.released |= self.down && value == 0;
                self.down = value != 0;
                self.pressed |= value == 1;
            }
            (EV_REL, REL_WHEEL) => self.coarse += value,
            (EV_REL, REL_WHEEL_HI_RES) => {
                self.fine += value;
                self.is_fine = true;
            }
            (EV_SYN, SYN_REPORT) => {
                self.scroll -=
                    if self.is_fine { self.fine as f32 / FINE_STEPS_PER_NOTCH } else { self.coarse as f32 };
                (self.coarse, self.fine) = (0, 0);
            }
            (EV_SYN, SYN_DROPPED) => {
                self.down = false;
                (self.coarse, self.fine) = (0, 0);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hand(events: &[(u16, u16, i32)]) -> Hand {
        let mut hand = Hand::default();
        for (kind, code, value) in events {
            let mut e = [0u8; EVENT];
            e[EVENT - 8..EVENT - 6].copy_from_slice(&kind.to_ne_bytes());
            e[EVENT - 6..EVENT - 4].copy_from_slice(&code.to_ne_bytes());
            e[EVENT - 4..].copy_from_slice(&value.to_ne_bytes());
            hand.feel(&e);
        }
        hand
    }

    const REPORT: (u16, u16, i32) = (EV_SYN, SYN_REPORT, 0);

    #[test]
    fn only_a_left_button_going_down_counts() {
        assert!(hand(&[(1, 0x110, 1)]).pressed);
        assert!(!hand(&[(1, 0x110, 0)]).pressed);
        assert!(!hand(&[(1, 30, 1)]).pressed);
        assert!(!hand(&[(2, 0x110, 1)]).pressed);
    }

    #[test]
    fn the_left_button_is_held_until_it_goes_up() {
        assert!(hand(&[(1, 0x110, 1), REPORT, (1, 0x111, 1), (1, 0x111, 0), REPORT]).down);
        let quick = hand(&[(1, 0x110, 1), REPORT, (1, 0x110, 0), REPORT]);
        assert!(quick.pressed && quick.released && !quick.down);
        assert!(!hand(&[(1, 0x110, 1), REPORT, (EV_SYN, SYN_DROPPED, 0)]).down, "a lost release sticks");
    }

    #[test]
    fn a_wheel_that_reports_both_ways_is_counted_once() {
        let plain = hand(&[(2, REL_WHEEL, -1), REPORT, (2, REL_WHEEL, -2), REPORT]);
        assert_eq!(plain.scroll, 3.0);
        let both = hand(&[(2, REL_WHEEL, 1), (2, REL_WHEEL_HI_RES, 120), REPORT]);
        assert_eq!(both.scroll, -1.0);
        let parts = hand(&[
            (2, REL_WHEEL_HI_RES, -60),
            REPORT,
            (2, REL_WHEEL, -1),
            (2, REL_WHEEL_HI_RES, -60),
            REPORT,
            (2, REL_WHEEL_HI_RES, -30),
            REPORT,
        ]);
        assert_eq!(parts.scroll, 1.25);
    }

    #[test]
    fn moving_and_sideways_wheels_do_not_scroll() {
        assert_eq!(hand(&[(2, 0, 9), (2, 1, 9), (2, 6, 1), (2, 12, 120), REPORT]).scroll, 0.0);
    }

    #[test]
    fn the_kernel_is_asked_for_nothing_but_the_left_button_and_the_wheel() {
        let on = |b: [u8; 96]| (0..768u16).filter(|c| b[usize::from(c / 8)] >> (c % 8) & 1 == 1).collect();
        let keys: Vec<u16> = on(bits(&[BTN_LEFT]));
        assert_eq!(keys, [BTN_LEFT]);
        let wheels: Vec<u16> = on(bits(&[REL_WHEEL, REL_WHEEL_HI_RES]));
        assert_eq!(wheels, [REL_WHEEL, REL_WHEEL_HI_RES]);
    }
}
