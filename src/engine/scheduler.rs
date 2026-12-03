use crate::core::config::{Config, MAX_INTERVAL_MS};
use rand::{Rng, RngExt};
use std::time::{Duration, Instant};

pub(super) fn resume_schedule(now: Instant, c: &Config, rng: &mut impl Rng) -> (Instant, Instant) {
    let shot = now + jitter(c.shoot_interval_ms, c.shoot_interval_offset_ms, rng);
    (shot, now)
}

pub(super) const SWITCH_RETRY: Duration = Duration::from_millis(15);

pub(super) const SWITCH_MAX_FAILS: u32 = 4;

pub(super) struct HighResTimer;

impl HighResTimer {
    pub(super) fn new() -> Self {
        unsafe {
            winapi::um::timeapi::timeBeginPeriod(1);
        }
        HighResTimer
    }
}

impl Drop for HighResTimer {
    fn drop(&mut self) {
        unsafe {
            winapi::um::timeapi::timeEndPeriod(1);
        }
    }
}

pub(super) fn build_slots(c: &Config, rng: &mut impl Rng) -> Vec<String> {
    let mut seen = [false; 3];
    let mut slots = Vec::new();
    for ch in c.execution_order.bytes() {
        let idx = match ch {
            b'A' => 0usize,
            b'B' => 1,
            b'C' => 2,
            _ => continue,
        };
        if seen[idx] {
            continue;
        }
        seen[idx] = true;
        let name = match idx {
            0 => &c.weapon_slot1,
            1 => &c.weapon_slot2,
            _ => &c.weapon_slot3,
        };
        if !name.is_empty() {
            slots.push(name.clone());
        }
    }
    if c.random_execution {
        let n = slots.len();
        for i in (1..n).rev() {
            let j = rng.random_range(0..=i);
            slots.swap(i, j);
        }
    }
    slots
}

pub(super) fn jitter(base: u64, offset: u64, rng: &mut impl Rng) -> Duration {
    let base = base.min(MAX_INTERVAL_MS);
    let offset = offset.min(base);
    let delta = rng.random_range(0..=offset);
    let ms = if rng.random_bool(0.5) {
        base.saturating_add(delta)
    } else {
        base.saturating_sub(delta)
    };
    Duration::from_millis(ms.max(1))
}
