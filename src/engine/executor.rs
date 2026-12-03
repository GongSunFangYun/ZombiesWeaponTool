use super::scheduler::{
    HighResTimer, SWITCH_MAX_FAILS, SWITCH_RETRY, build_slots, jitter, resume_schedule,
};
use crate::core::config::{Config, MAX_INTERVAL_MS};
use crate::core::keymap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

pub enum EngineMsg {
    Toggled(bool),
    StartQueued,
    CaptureKey(rdev::Key),
    CaptureButton(rdev::Button),
    RouterNext,
    ConfigReload,
    BlockState(bool),
    QuickAttack,
    ListenerFailed(String),
}

const BLOCK_BUTTON: rdev::Button = rdev::Button::Right;

const BLOCK_POLL: Duration = Duration::from_millis(20);

const BLOCK_EQUIP_DELAY: Duration = Duration::from_millis(25);

const QUICK_ATTACK_KEY_HOLD: Duration = Duration::from_millis(20);

const MAX_EQUIP_WAIT: Duration = Duration::from_millis(1000);

static BUTTON_HELD: AtomicBool = AtomicBool::new(false);

pub(crate) fn lock_cfg(m: &Mutex<Config>) -> MutexGuard<'_, Config> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn release_block_button_now() {
    if BUTTON_HELD.swap(false, Ordering::SeqCst) {
        let _ = rdev::simulate(&rdev::EventType::ButtonRelease(BLOCK_BUTTON));
    }
    keymap::release_stuck();
}

pub trait Output: Send + Sync {
    fn tap(&self, binding: &str) -> bool;
    fn tap_hold(&self, binding: &str, hold: Duration) -> bool {
        let _ = hold;
        self.tap(binding)
    }
    fn block_button(&self, press: bool) -> bool;
}

struct RealOutput;

impl Output for RealOutput {
    fn tap(&self, binding: &str) -> bool {
        keymap::tap_binding(binding)
    }

    fn tap_hold(&self, binding: &str, hold: Duration) -> bool {
        keymap::tap_binding_hold(binding, hold)
    }

    fn block_button(&self, press: bool) -> bool {
        if press {
            let ok = rdev::simulate(&rdev::EventType::ButtonPress(BLOCK_BUTTON)).is_ok();
            if ok {
                BUTTON_HELD.store(true, Ordering::SeqCst);
            }
            ok
        } else {
            BUTTON_HELD.store(false, Ordering::SeqCst);
            rdev::simulate(&rdev::EventType::ButtonRelease(BLOCK_BUTTON)).is_ok()
        }
    }
}

pub fn install_exit_guard() {
    extern "system" fn handler(_ctrl_type: u32) -> i32 {
        release_block_button_now();
        0
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: Option<extern "system" fn(u32) -> i32>, add: i32) -> i32;
    }
    unsafe {
        SetConsoleCtrlHandler(Some(handler), 1);
    }
}

const ECHO_TTL: Duration = Duration::from_millis(300);

pub struct Injector {
    out: Arc<dyn Output>,
    pending: Mutex<Vec<(rdev::Button, Instant)>>,
}

impl Injector {
    fn new(out: Arc<dyn Output>) -> Self {
        Injector {
            out,
            pending: Mutex::new(Vec::new()),
        }
    }

    fn expect(&self, b: rdev::Button, n: usize) {
        let now = Instant::now();
        let mut p = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        p.retain(|(_, t)| now.duration_since(*t) < ECHO_TTL);
        for _ in 0..n {
            p.push((b, now));
        }
    }

    pub fn tap(&self, binding: &str) -> bool {
        if let Some(b) = keymap::binding_to_button(binding.rsplit('+').next().unwrap_or("")) {
            self.expect(b, 2);
        }
        self.out.tap(binding)
    }

    pub fn tap_hold(&self, binding: &str, hold: Duration) -> bool {
        if let Some(b) = keymap::binding_to_button(binding.rsplit('+').next().unwrap_or("")) {
            self.expect(b, 2);
        }
        self.out.tap_hold(binding, hold)
    }

    pub fn block_button(&self, press: bool) -> bool {
        self.expect(BLOCK_BUTTON, 1);
        self.out.block_button(press)
    }

    pub fn consume(&self, b: rdev::Button) -> bool {
        let now = Instant::now();
        let mut p = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        p.retain(|(_, t)| now.duration_since(*t) < ECHO_TTL);
        match p.iter().position(|(pb, _)| *pb == b) {
            Some(i) => {
                p.remove(i);
                true
            }
            None => false,
        }
    }
}

struct Ctl {
    live_gen: Option<u64>,
}

pub struct Engine {
    shoot_on: Arc<AtomicBool>,
    generation: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
    attack: Arc<AtomicBool>,
    busy: Arc<AtomicUsize>,
    last_switch: Arc<Mutex<Option<Instant>>>,
    resync: Arc<AtomicBool>,
    ctl: Arc<Mutex<Ctl>>,
    out: Arc<Injector>,
    pub(super) cfg: Arc<Mutex<Config>>,
}

impl Engine {
    pub fn new(cfg: Arc<Mutex<Config>>) -> Self {
        Self::with_output(cfg, Arc::new(RealOutput))
    }

    pub fn with_output(cfg: Arc<Mutex<Config>>, out: Arc<dyn Output>) -> Self {
        Engine {
            shoot_on: Arc::new(AtomicBool::new(false)),
            generation: Arc::new(AtomicU64::new(0)),
            paused: Arc::new(AtomicBool::new(false)),
            attack: Arc::new(AtomicBool::new(false)),
            busy: Arc::new(AtomicUsize::new(0)),
            last_switch: Arc::new(Mutex::new(None)),
            resync: Arc::new(AtomicBool::new(false)),
            ctl: Arc::new(Mutex::new(Ctl { live_gen: None })),
            out: Arc::new(Injector::new(out)),
            cfg,
        }
    }

    pub fn running(&self) -> bool {
        self.shoot_on.load(Ordering::SeqCst)
    }

    pub fn paused_flag(&self) -> Arc<AtomicBool> {
        self.paused.clone()
    }

    pub fn quick_attack_active(&self) -> bool {
        self.attack.load(Ordering::SeqCst)
    }

    #[cfg(test)]
    pub fn test_set_quick_attack(&self, active: bool) {
        self.attack.store(active, Ordering::SeqCst);
    }

    fn lock_ctl(&self) -> MutexGuard<'_, Ctl> {
        self.ctl.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn reconcile(&self, ctl: &mut Ctl) {
        let effective = self.shoot_on.load(Ordering::SeqCst)
            && !self.paused.load(Ordering::SeqCst)
            && !self.attack.load(Ordering::SeqCst);
        match (effective, ctl.live_gen) {
            (true, None) => {
                let g = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
                ctl.live_gen = Some(g);
                let resync_first = self.resync.swap(false, Ordering::SeqCst);
                self.spawn_loop(g, resync_first);
            }
            (false, Some(_)) => {
                self.generation.fetch_add(1, Ordering::SeqCst);
                ctl.live_gen = None;
            }
            _ => {}
        }
    }

    pub fn set_shoot(&self, on: bool) -> bool {
        let mut ctl = self.lock_ctl();
        let changed = self.shoot_on.swap(on, Ordering::SeqCst) != on;
        self.reconcile(&mut ctl);
        changed
    }

    pub fn start(&self) -> bool {
        let mut ctl = self.lock_ctl();
        if self.paused.load(Ordering::SeqCst) {
            return false;
        }
        let changed = !self.shoot_on.swap(true, Ordering::SeqCst);
        self.reconcile(&mut ctl);
        changed
    }

    pub fn start_pending(&self) -> bool {
        self.shoot_on.load(Ordering::SeqCst) && self.paused.load(Ordering::SeqCst)
    }

    pub fn stop(&self) -> bool {
        self.set_shoot(false)
    }

    #[allow(dead_code)]
    pub fn toggle(&self) -> bool {
        if self.stop() { false } else { self.start() }
    }

    pub fn set_paused(&self, on: bool) -> bool {
        let mut ctl = self.lock_ctl();
        let changed = self.paused.swap(on, Ordering::SeqCst) != on;
        if changed && on {
            self.resync.store(true, Ordering::SeqCst);
        }
        self.reconcile(&mut ctl);
        changed
    }

    pub fn consume_echo(&self, b: rdev::Button) -> bool {
        self.out.consume(b)
    }

    fn set_attack(&self, on: bool) -> bool {
        let mut ctl = self.lock_ctl();
        let changed = self.attack.swap(on, Ordering::SeqCst) != on;
        if changed && on {
            self.resync.store(true, Ordering::SeqCst);
        }
        self.reconcile(&mut ctl);
        changed
    }

    pub fn quick_attack(&self) -> bool {
        if self.paused.load(Ordering::SeqCst) {
            return false;
        }
        if !self.set_attack(true) {
            return false;
        }
        self.wait_idle(Duration::from_millis(100));
        let (ok, recover_ms) = {
            self.busy.fetch_add(1, Ordering::SeqCst);
            let _mark = BusyGuard(&self.busy);
            let (inv, equip, recover_ms) = {
                let c = lock_cfg(&self.cfg);
                (
                    c.inventory_hotkey.clone(),
                    Duration::from_millis(c.quick_attack_equip_ms).min(MAX_EQUIP_WAIT),
                    c.quick_attack_recover_ms,
                )
            };
            let since_switch = self
                .last_switch
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .map(|t| t.elapsed());
            if let Some(el) = since_switch
                && el < equip
            {
                thread::sleep(equip - el);
            }
            if self.paused.load(Ordering::SeqCst) {
                (false, 0)
            } else {
                if !inv.trim().is_empty() && self.out.tap_hold(&inv, QUICK_ATTACK_KEY_HOLD) {
                    thread::sleep(equip);
                }
                (self.out.tap_hold("MB1", QUICK_ATTACK_KEY_HOLD), recover_ms)
            }
        };
        let end = Instant::now() + Duration::from_millis(recover_ms.min(MAX_INTERVAL_MS));
        while Instant::now() < end && !self.paused.load(Ordering::SeqCst) {
            thread::sleep(
                Duration::from_millis(1).min(end.saturating_duration_since(Instant::now())),
            );
        }
        self.set_attack(false);
        ok
    }

    pub fn wait_idle(&self, timeout: Duration) {
        let end = Instant::now() + timeout;
        while self.busy.load(Ordering::SeqCst) != 0 && Instant::now() < end {
            thread::sleep(Duration::from_millis(1));
        }
    }

    fn spawn_loop(&self, my_gen: u64, resync_first: bool) {
        let ctx = LoopCtx {
            shoot_on: self.shoot_on.clone(),
            generation: self.generation.clone(),
            my_gen,
            paused: self.paused.clone(),
            attack: self.attack.clone(),
            last_switch: self.last_switch.clone(),
            busy: self.busy.clone(),
            ctl: self.ctl.clone(),
            out: self.out.clone(),
            resync_first,
            cfg: self.cfg.clone(),
        };
        thread::spawn(move || run_loop(ctx));
    }
}

struct LoopCtx {
    shoot_on: Arc<AtomicBool>,
    generation: Arc<AtomicU64>,
    my_gen: u64,
    paused: Arc<AtomicBool>,
    attack: Arc<AtomicBool>,
    last_switch: Arc<Mutex<Option<Instant>>>,
    busy: Arc<AtomicUsize>,
    ctl: Arc<Mutex<Ctl>>,
    out: Arc<Injector>,
    resync_first: bool,
    cfg: Arc<Mutex<Config>>,
}

impl LoopCtx {
    fn alive(&self) -> bool {
        self.shoot_on.load(Ordering::SeqCst)
            && !self.paused.load(Ordering::SeqCst)
            && !self.attack.load(Ordering::SeqCst)
            && self.generation.load(Ordering::SeqCst) == self.my_gen
    }
}

impl Drop for LoopCtx {
    fn drop(&mut self) {
        if thread::panicking() {
            let mut ctl = self.ctl.lock().unwrap_or_else(|e| e.into_inner());
            if ctl.live_gen == Some(self.my_gen) {
                ctl.live_gen = None;
                self.shoot_on.store(false, Ordering::SeqCst);
            }
        }
    }
}

struct BusyGuard<'a>(&'a AtomicUsize);

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockEvent {
    Engage,
    Disengage,
    Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockAction {
    Notify(bool),
    TapInventory,
    PressButton,
    ReleaseButton,
}

fn block_event(ev: BlockEvent, held: &mut bool, gate_up: bool) -> Vec<BlockAction> {
    let mut out = Vec::new();
    match ev {
        BlockEvent::Engage => {
            if *held {
                return out;
            }
            *held = true;
            out.push(BlockAction::Notify(true));
            out.push(BlockAction::TapInventory);
            out.push(BlockAction::PressButton);
        }
        BlockEvent::Disengage => {
            if *held {
                out.push(BlockAction::ReleaseButton);
                *held = false;
                out.push(BlockAction::Notify(false));
            } else if gate_up {
                out.push(BlockAction::Notify(false));
            }
        }
        BlockEvent::Tick => {
            if *held && !gate_up {
                out.push(BlockAction::ReleaseButton);
                *held = false;
                out.push(BlockAction::Notify(false));
            }
        }
    }
    out
}

pub fn start_block(
    engine: Arc<Engine>,
    blocked: Arc<AtomicBool>,
    tx: Sender<EngineMsg>,
    rx: mpsc::Receiver<bool>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut held = false;
        let mut press_failed = false;
        loop {
            let mut shutdown = false;
            let ev = match rx.recv_timeout(BLOCK_POLL) {
                Ok(true) => BlockEvent::Engage,
                Ok(false) => BlockEvent::Disengage,
                Err(mpsc::RecvTimeoutError::Timeout) => BlockEvent::Tick,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    shutdown = true;
                    BlockEvent::Disengage
                }
            };
            let gate_up = blocked.load(Ordering::SeqCst);
            for action in block_event(ev, &mut held, gate_up) {
                match action {
                    BlockAction::Notify(on) => {
                        if on {
                            engine.set_paused(true);
                            let _ = tx.send(EngineMsg::BlockState(true));
                            engine.wait_idle(Duration::from_millis(400));
                        } else {
                            if shutdown {
                                engine.stop();
                            }
                            engine.set_paused(false);
                            let _ = tx.send(EngineMsg::BlockState(false));
                            if !shutdown && engine.running() {
                                let _ = tx.send(EngineMsg::Toggled(true));
                            }
                        }
                    }
                    BlockAction::TapInventory => {
                        let inv = lock_cfg(&engine.cfg).inventory_hotkey.clone();
                        if !inv.trim().is_empty() && engine.out.tap(&inv) {
                            thread::sleep(BLOCK_EQUIP_DELAY);
                        }
                    }
                    BlockAction::PressButton => {
                        press_failed = !engine.out.block_button(true);
                    }
                    BlockAction::ReleaseButton => {
                        let _ = engine.out.block_button(false);
                    }
                }
            }
            if press_failed {
                press_failed = false;
                engine.set_paused(false);
            }
            if shutdown {
                break;
            }
        }
    })
}

pub fn start_quick_attack(
    engine: Arc<Engine>,
    tx: Sender<EngineMsg>,
    rx: mpsc::Receiver<()>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        while rx.recv().is_ok() {
            if engine.quick_attack() {
                let _ = tx.send(EngineMsg::QuickAttack);
            }
            while rx.try_recv().is_ok() {}
        }
    })
}

fn run_loop(ctx: LoopCtx) {
    let _timer = HighResTimer::new();
    let mut rng = rand::rng();
    let first = lock_cfg(&ctx.cfg).clone();
    let mut queue: Vec<String> = Vec::new();
    let mut next_shot_at = Instant::now();
    let mut next_switch_at = Instant::now()
        + jitter(
            first.weapon_switch_interval_ms,
            first.weapon_switch_interval_offset_ms,
            &mut rng,
        );
    let mut resync = ctx.resync_first;
    let mut switch_fails: u32 = 0;

    while ctx.alive() {
        let c = lock_cfg(&ctx.cfg).clone();
        if resync {
            resync = false;
            queue.clear();
            let (shot, switch) = resume_schedule(Instant::now(), &c, &mut rng);
            next_shot_at = shot;
            next_switch_at = switch;
        }
        if c.shoot_interval_ms == 0 {
            sleep_interruptible(Duration::from_millis(200), &ctx);
            next_shot_at = Instant::now();
            next_switch_at = Instant::now()
                + jitter(
                    c.weapon_switch_interval_ms,
                    c.weapon_switch_interval_offset_ms,
                    &mut rng,
                );
            continue;
        }

        let now = Instant::now();
        if now >= next_shot_at {
            if guarded_tap(&ctx, "MB2") == Tap::Refused {
                continue;
            }
            next_shot_at = now + jitter(c.shoot_interval_ms, c.shoot_interval_offset_ms, &mut rng);
        }
        if now >= next_switch_at {
            if queue.is_empty() {
                queue = build_slots(&c, &mut rng);
            }
            if queue.is_empty() {
                next_switch_at = now
                    + jitter(
                        c.weapon_switch_interval_ms,
                        c.weapon_switch_interval_offset_ms,
                        &mut rng,
                    );
            } else {
                let slot = queue[0].clone();
                match guarded_tap(&ctx, &slot) {
                    Tap::Refused => continue,
                    Tap::Failed if switch_fails + 1 < SWITCH_MAX_FAILS => {
                        switch_fails += 1;
                        next_switch_at = Instant::now() + SWITCH_RETRY;
                        precise_sleep_until(next_shot_at.min(next_switch_at), &ctx);
                        continue;
                    }
                    Tap::Failed | Tap::Sent => {}
                }
                switch_fails = 0;
                *ctx.last_switch.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
                queue.remove(0);
                next_switch_at = now
                    + jitter(
                        c.weapon_switch_interval_ms,
                        c.weapon_switch_interval_offset_ms,
                        &mut rng,
                    );
            }
        }
        if !ctx.alive() {
            break;
        }
        precise_sleep_until(next_shot_at.min(next_switch_at), &ctx);
    }
    keymap::release_stuck();
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Tap {
    Refused,
    Sent,
    Failed,
}

fn guarded_tap(ctx: &LoopCtx, binding: &str) -> Tap {
    ctx.busy.fetch_add(1, Ordering::SeqCst);
    let _mark = BusyGuard(&ctx.busy);
    if !ctx.alive() {
        return Tap::Refused;
    }
    if ctx.out.tap(binding) {
        Tap::Sent
    } else {
        Tap::Failed
    }
}

fn precise_sleep_until(end: Instant, ctx: &LoopCtx) {
    let spin_from = end.checked_sub(Duration::from_millis(2)).unwrap_or(end);
    while Instant::now() < spin_from {
        if !ctx.alive() || ctx.paused.load(Ordering::SeqCst) {
            return;
        }
        thread::sleep(Duration::from_millis(1));
    }
    while Instant::now() < end {
        std::hint::spin_loop();
    }
}

fn sleep_interruptible(d: Duration, ctx: &LoopCtx) {
    let chunk = Duration::from_millis(20);
    let mut remaining = d;
    while remaining > Duration::ZERO && ctx.alive() {
        let s = remaining.min(chunk);
        thread::sleep(s);
        remaining -= s;
    }
}
#[cfg(test)]
#[path = "../tests/test_engine.rs"]
mod tests;
