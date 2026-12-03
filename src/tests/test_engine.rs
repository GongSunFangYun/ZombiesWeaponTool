use super::*;
use crate::core::config::ExecutionMode;
use crate::engine::hotkeys::Hotkeys;
use rdev::{EventType, Key};
use std::sync::mpsc::Receiver;

fn cfg() -> Config {
    Config::default()
}

#[test]
fn build_slots_respects_order_and_filters_empty() {
    let mut c = cfg();
    c.execution_order = "AB".into();
    c.weapon_slot1 = "2".into();
    c.weapon_slot2 = "3".into();
    c.weapon_slot3 = "4".into();
    let mut rng = rand::rng();
    assert_eq!(
        build_slots(&c, &mut rng),
        vec!["2".to_string(), "3".to_string()]
    );
}

#[test]
fn build_slots_filters_empty_bindings() {
    let mut c = cfg();
    c.execution_order = "ABC".into();
    c.weapon_slot1 = "2".into();
    c.weapon_slot2 = String::new();
    c.weapon_slot3 = "4".into();
    let mut rng = rand::rng();
    assert_eq!(
        build_slots(&c, &mut rng),
        vec!["2".to_string(), "4".to_string()]
    );
}

#[test]
fn build_slots_returns_empty_when_all_unbound() {
    let mut c = Config::default();
    c.weapon_slot1.clear();
    c.weapon_slot2.clear();
    c.weapon_slot3.clear();
    let mut rng = rand::rng();
    assert!(build_slots(&c, &mut rng).is_empty());
}

#[test]
fn build_slots_deduplicates_repeated_order_chars() {
    let mut c = cfg();
    c.execution_order = "AABB".into();
    c.weapon_slot1 = "2".into();
    c.weapon_slot2 = "3".into();
    let mut rng = rand::rng();
    assert_eq!(
        build_slots(&c, &mut rng),
        vec!["2".to_string(), "3".to_string()]
    );
}

#[test]
fn build_slots_ignores_invalid_order_chars() {
    let mut c = cfg();
    c.execution_order = "AXB".into();
    c.weapon_slot1 = "2".into();
    c.weapon_slot2 = "3".into();
    let mut rng = rand::rng();
    assert_eq!(
        build_slots(&c, &mut rng),
        vec!["2".to_string(), "3".to_string()]
    );
}

#[test]
fn jitter_within_range() {
    let mut rng = rand::rng();
    for _ in 0..200 {
        let ms = jitter(300, 30, &mut rng).as_millis() as i64;
        assert!((270..=330).contains(&ms), "jitter {ms} out of range");
    }
}

#[test]
fn jitter_never_zero_when_offset_exceeds_base() {
    let mut rng = rand::rng();
    for _ in 0..500 {
        assert!(jitter(10, 50, &mut rng).as_millis() >= 1);
    }
}

#[test]
fn jitter_never_zero_with_zero_base() {
    let mut rng = rand::rng();
    for _ in 0..100 {
        assert!(jitter(0, 0, &mut rng).as_millis() >= 1);
    }
}

#[test]
fn jitter_is_capped() {
    let mut rng = rand::rng();
    for _ in 0..50 {
        let d = jitter(u64::MAX, u64::MAX, &mut rng);
        assert!(d.as_millis() as u64 <= 2 * MAX_INTERVAL_MS);
        let _ = Instant::now() + d;
    }
}

#[test]
fn resume_schedule_switches_before_shooting() {
    let mut rng = rand::rng();
    let mut c = cfg();
    c.shoot_interval_ms = 50;
    c.shoot_interval_offset_ms = 0;
    let now = Instant::now();
    let (shot, switch) = resume_schedule(now, &c, &mut rng);
    assert_eq!(switch, now);
    assert!(shot > switch);
}

#[test]
fn block_engage_sequence() {
    let mut held = false;
    let actions = block_event(BlockEvent::Engage, &mut held, false);
    assert_eq!(
        actions,
        vec![
            BlockAction::Notify(true),
            BlockAction::TapInventory,
            BlockAction::PressButton,
        ]
    );
    assert!(held);
}

#[test]
fn block_engage_is_idempotent() {
    let mut held = false;
    block_event(BlockEvent::Engage, &mut held, false);
    assert!(block_event(BlockEvent::Engage, &mut held, true).is_empty());
    assert!(held);
}

#[test]
fn block_disengage_releases_once() {
    let mut held = false;
    block_event(BlockEvent::Engage, &mut held, false);
    let actions = block_event(BlockEvent::Disengage, &mut held, true);
    assert_eq!(
        actions,
        vec![BlockAction::ReleaseButton, BlockAction::Notify(false)]
    );
    assert!(!held);

    assert!(block_event(BlockEvent::Disengage, &mut held, false).is_empty());
    assert_eq!(
        block_event(BlockEvent::Disengage, &mut held, true),
        vec![BlockAction::Notify(false)]
    );
}

#[test]
fn block_tick_while_holding_is_quiet() {
    let mut held = false;
    block_event(BlockEvent::Engage, &mut held, false);
    assert!(block_event(BlockEvent::Tick, &mut held, true).is_empty());
    assert!(held);
}

#[test]
fn block_tick_releases_when_gate_dropped_externally() {
    let mut held = false;
    block_event(BlockEvent::Engage, &mut held, false);
    let actions = block_event(BlockEvent::Tick, &mut held, false);
    assert_eq!(
        actions,
        vec![BlockAction::ReleaseButton, BlockAction::Notify(false)]
    );
    assert!(!held);
    assert!(block_event(BlockEvent::Tick, &mut held, false).is_empty());
}

#[test]
fn block_tick_before_engage_is_noop() {
    let mut held = false;
    assert!(block_event(BlockEvent::Tick, &mut held, false).is_empty());
    assert!(!held);
}

#[derive(Clone, Debug, PartialEq)]
enum Ev {
    Tap(String),
    Btn(bool),
}

#[derive(Default)]
struct Rec {
    log: Mutex<Vec<Ev>>,
    stamps: Mutex<Vec<Instant>>,
}

impl Rec {
    fn push(&self, e: Ev) {
        let mut log = self.log.lock().unwrap();
        let mut st = self.stamps.lock().unwrap();
        log.push(e);
        st.push(Instant::now());
    }
    fn at(&self, i: usize) -> Instant {
        self.stamps.lock().unwrap()[i]
    }
    fn snapshot(&self) -> Vec<Ev> {
        self.log.lock().unwrap().clone()
    }
    fn mark(&self) -> usize {
        self.log.lock().unwrap().len()
    }
    fn since(&self, m: usize) -> Vec<Ev> {
        self.log.lock().unwrap()[m..].to_vec()
    }
}

impl Output for Rec {
    fn tap(&self, binding: &str) -> bool {
        self.push(Ev::Tap(binding.to_string()));
        true
    }
    fn block_button(&self, press: bool) -> bool {
        self.push(Ev::Btn(press));
        true
    }
}

fn is_shot(e: &Ev) -> bool {
    *e == Ev::Tap("MB2".into())
}
fn is_weapon(e: &Ev) -> bool {
    matches!(e, Ev::Tap(s) if s == "2" || s == "3")
}
fn is_inventory(e: &Ev) -> bool {
    *e == Ev::Tap("1".into())
}
fn shots(l: &[Ev]) -> usize {
    l.iter().filter(|e| is_shot(e)).count()
}

fn assert_exclusive(log: &[Ev]) {
    let mut held = false;
    for (i, e) in log.iter().enumerate() {
        match e {
            Ev::Btn(true) => {
                assert!(!held, "double press at {i}: {log:?}");
                held = true;
            }
            Ev::Btn(false) => {
                assert!(held, "release without press at {i}: {log:?}");
                held = false;
            }
            Ev::Tap(t) => assert!(!held, "tap {t} injected while blocking at {i}: {log:?}"),
        }
    }
}

struct Rig {
    engine: Arc<Engine>,
    rec: Arc<Rec>,
    hk: Hotkeys,
    rx: Receiver<EngineMsg>,
    _block_tx: Sender<bool>,
    _attack_tx: Sender<()>,
}

const SHOOT: Key = Key::F9;
const BLOCK: Key = Key::F10;
const QUICK: Key = Key::F8;

fn rig(exec: ExecutionMode, block: ExecutionMode) -> Rig {
    let mut c = Config::default();
    c.weapon_slot1 = "2".into();
    c.weapon_slot2 = "3".into();
    c.weapon_slot3.clear();
    c.execution_order = "AB".into();
    c.execution_hotkey = "F9".into();
    c.block_hotkey = "F10".into();
    c.router_hotkey = "F11".into();
    c.quick_attack_hotkey = "F8".into();
    c.quick_attack_recover_ms = 30;
    c.quick_attack_equip_ms = 30;
    c.inventory_hotkey = "1".into();
    c.execution_mode = exec;
    c.block_mode = block;
    c.shoot_interval_ms = 15;
    c.shoot_interval_offset_ms = 0;
    c.weapon_switch_interval_ms = 40;
    c.weapon_switch_interval_offset_ms = 0;
    let rec = Arc::new(Rec::default());
    let engine = Arc::new(Engine::with_output(Arc::new(Mutex::new(c)), rec.clone()));
    let (tx, rx) = mpsc::channel();
    let (block_tx, block_rx) = mpsc::channel::<bool>();
    let (attack_tx, attack_rx) = mpsc::channel::<()>();
    let _ = start_block(engine.clone(), engine.paused_flag(), tx.clone(), block_rx);
    let _ = start_quick_attack(engine.clone(), tx.clone(), attack_rx);
    let hk = Hotkeys::new(
        engine.clone(),
        Arc::new(AtomicBool::new(false)),
        tx,
        block_tx.clone(),
        attack_tx.clone(),
    );
    Rig {
        engine,
        rec,
        hk,
        rx,
        _block_tx: block_tx,
        _attack_tx: attack_tx,
    }
}

impl Rig {
    fn down(&mut self, k: Key) {
        self.hk.handle(&EventType::KeyPress(k));
    }
    fn up(&mut self, k: Key) {
        self.hk.handle(&EventType::KeyRelease(k));
    }
    fn tap_key(&mut self, k: Key) {
        self.down(k);
        self.up(k);
    }
    fn msgs(&self) -> Vec<String> {
        let mut v = Vec::new();
        while let Ok(m) = self.rx.try_recv() {
            v.push(match m {
                EngineMsg::Toggled(b) => format!("Toggled({b})"),
                EngineMsg::StartQueued => "StartQueued".into(),
                EngineMsg::BlockState(b) => format!("BlockState({b})"),
                EngineMsg::QuickAttack => "QuickAttack".into(),
                _ => "other".into(),
            });
        }
        v
    }
    fn blocking(&self) -> bool {
        self.engine.paused_flag().load(Ordering::SeqCst)
    }
    fn debounce() {
        thread::sleep(Duration::from_millis(320));
    }
}

fn ms(n: u64) {
    thread::sleep(Duration::from_millis(n));
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.engine.stop();
    }
}

#[test]
fn case0_start_shooting_directly() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(SHOOT);
    ms(250);
    let l = r.rec.snapshot();
    assert!(shots(&l) >= 5, "should autoclick: {l:?}");
    assert!(l.iter().any(is_weapon), "should switch weapons: {l:?}");
    assert!(!l.contains(&Ev::Btn(true)), "no block involved: {l:?}");
    assert!(r.engine.running() && !r.blocking());
    assert_eq!(r.msgs(), vec!["Toggled(true)"]);

    Rig::debounce();
    r.tap_key(SHOOT);
    ms(60);
    let m = r.rec.mark();
    ms(150);
    assert_eq!(r.rec.since(m), vec![], "stopped: nothing may be injected");
    assert!(!r.engine.running());
    assert_exclusive(&r.rec.snapshot());
}

#[test]
fn case1_start_block_directly() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(BLOCK);
    ms(200);
    assert_eq!(r.rec.snapshot(), vec![Ev::Tap("1".into()), Ev::Btn(true)]);
    assert!(r.blocking());
    assert!(!r.engine.running());

    Rig::debounce();
    r.tap_key(BLOCK);
    ms(150);
    assert_eq!(
        r.rec.snapshot(),
        vec![Ev::Tap("1".into()), Ev::Btn(true), Ev::Btn(false)],
        "release only; shooting was never wanted so nothing starts"
    );
    assert!(!r.blocking());
    assert!(!r.engine.running());
    ms(150);
    assert_eq!(r.rec.snapshot().len(), 3, "nothing may run after the block");
    assert_eq!(r.msgs(), vec!["BlockState(true)", "BlockState(false)"]);
}

#[test]
fn case2_block_while_shooting() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(SHOOT);
    ms(200);
    assert!(shots(&r.rec.snapshot()) >= 3);

    let m = r.rec.mark();
    r.tap_key(BLOCK);
    ms(250);
    let seg = r.rec.since(m);
    let inv = seg.iter().position(is_inventory).expect("inventory tap");
    let press = seg
        .iter()
        .position(|e| *e == Ev::Btn(true))
        .expect("button pressed");
    assert!(inv < press, "inventory before press: {seg:?}");
    assert_eq!(
        press,
        seg.len() - 1,
        "nothing after the press while blocking: {seg:?}"
    );
    assert!(r.blocking());
    assert!(r.engine.running(), "the shoot intent survives the block");
    assert_exclusive(&r.rec.snapshot());

    let m2 = r.rec.mark();
    ms(200);
    assert_eq!(r.rec.since(m2), vec![]);
}

#[test]
fn case3_block_then_unblock_resumes_shooting() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(SHOOT);
    ms(200);
    Rig::debounce();
    r.tap_key(BLOCK);
    ms(200);
    assert!(r.blocking());

    Rig::debounce();
    let m = r.rec.mark();
    r.tap_key(BLOCK);
    ms(300);
    let seg = r.rec.since(m);
    assert_eq!(seg[0], Ev::Btn(false), "button released first: {seg:?}");
    assert!(
        is_weapon(&seg[1]),
        "then a weapon switch (block item is equipped): {seg:?}"
    );
    assert!(shots(&seg) >= 3, "then autoclick again: {seg:?}");
    assert!(!r.blocking() && r.engine.running());
    assert_exclusive(&r.rec.snapshot());
    assert!(r.msgs().contains(&"Toggled(true)".to_string()));

    Rig::debounce();
    r.tap_key(SHOOT);
    ms(60);
    let m = r.rec.mark();
    ms(150);
    assert_eq!(r.rec.since(m), vec![]);
}

#[test]
fn case4_shoot_during_block_then_unblock() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(BLOCK);
    ms(200);
    r.msgs();
    Rig::debounce();
    r.tap_key(SHOOT);
    ms(250);
    assert_eq!(
        r.rec.snapshot(),
        vec![Ev::Tap("1".into()), Ev::Btn(true)],
        "nothing may be injected while the block is held"
    );
    assert_eq!(r.msgs(), vec!["StartQueued"]);
    assert!(r.engine.start_pending());

    Rig::debounce();
    let m = r.rec.mark();
    r.tap_key(BLOCK);
    ms(300);
    let seg = r.rec.since(m);
    assert_eq!(seg[0], Ev::Btn(false), "{seg:?}");
    assert!(is_weapon(&seg[1]), "weapon switch first: {seg:?}");
    assert!(shots(&seg) >= 3, "shooting started: {seg:?}");
    assert_exclusive(&r.rec.snapshot());
    assert!(!r.engine.start_pending() && r.engine.running());
}

#[test]
fn case4b_cancelled_shoot_does_not_start_after_block() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(BLOCK);
    ms(150);
    Rig::debounce();
    r.tap_key(SHOOT);
    Rig::debounce();
    r.tap_key(SHOOT);
    assert!(!r.engine.running());
    r.tap_key(BLOCK);
    ms(300);
    assert_eq!(
        r.rec.snapshot(),
        vec![Ev::Tap("1".into()), Ev::Btn(true), Ev::Btn(false)]
    );
}

#[test]
fn hold_modes_cover_all_cases() {
    let mut r = rig(ExecutionMode::Hold, ExecutionMode::Hold);

    r.down(SHOOT);
    ms(150);
    assert!(shots(&r.rec.snapshot()) >= 3);
    let m = r.rec.mark();
    r.down(BLOCK);
    ms(150);
    assert_eq!(r.rec.since(m).last(), Some(&Ev::Btn(true)));
    let m = r.rec.mark();
    r.up(BLOCK);
    ms(200);
    let seg = r.rec.since(m);
    assert_eq!(seg[0], Ev::Btn(false));
    assert!(is_weapon(&seg[1]) && shots(&seg) >= 2, "{seg:?}");
    r.up(SHOOT);
    ms(60);
    let m = r.rec.mark();
    ms(100);
    assert_eq!(r.rec.since(m), vec![]);

    let m = r.rec.mark();
    r.down(BLOCK);
    ms(150);
    r.down(SHOOT);
    ms(150);
    assert_eq!(r.rec.since(m), vec![Ev::Tap("1".into()), Ev::Btn(true)]);
    let m2 = r.rec.mark();
    r.up(BLOCK);
    ms(200);
    let seg = r.rec.since(m2);
    assert_eq!(seg[0], Ev::Btn(false));
    assert!(is_weapon(&seg[1]) && shots(&seg) >= 2, "{seg:?}");
    r.up(SHOOT);
    ms(60);
    let m = r.rec.mark();
    ms(100);
    assert_eq!(r.rec.since(m), vec![]);
    assert_exclusive(&r.rec.snapshot());
}

#[test]
fn hold_shoot_released_during_block_stays_off() {
    let mut r = rig(ExecutionMode::Hold, ExecutionMode::Hold);
    r.down(BLOCK);
    ms(150);
    r.down(SHOOT);
    ms(50);
    r.up(SHOOT);
    ms(50);
    r.up(BLOCK);
    ms(250);
    assert_eq!(
        r.rec.snapshot(),
        vec![Ev::Tap("1".into()), Ev::Btn(true), Ev::Btn(false)]
    );
    assert!(!r.engine.running());
}

#[test]
fn rapid_block_flapping_while_shooting() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Hold);
    r.tap_key(SHOOT);
    ms(100);
    for i in 0..25 {
        r.down(BLOCK);
        ms(5 + (i % 7) * 4);
        r.up(BLOCK);
        ms(3 + (i % 5) * 6);
    }
    ms(300);
    let l = r.rec.snapshot();
    assert_exclusive(&l);
    let presses = l.iter().filter(|e| **e == Ev::Btn(true)).count();
    let releases = l.iter().filter(|e| **e == Ev::Btn(false)).count();
    assert_eq!(presses, releases, "button must end up released");
    assert!(!r.blocking() && r.engine.running());
    let m = r.rec.mark();
    ms(200);
    assert!(shots(&r.rec.since(m)) >= 3, "shooting must still be alive");
}

#[test]
fn quick_attack_while_shooting() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(SHOOT);
    ms(200);
    r.msgs();
    let m = r.rec.mark();
    r.tap_key(QUICK);
    ms(300);
    let seg = r.rec.since(m);
    let inv = seg.iter().position(is_inventory).expect("inventory tap");
    assert_eq!(
        seg[inv + 1],
        Ev::Tap("MB1".into()),
        "click right after `1`: {seg:?}"
    );
    assert_eq!(
        seg.iter().filter(|e| **e == Ev::Tap("MB1".into())).count(),
        1,
        "exactly one left click: {seg:?}"
    );
    assert!(
        is_weapon(&seg[inv + 2]),
        "then switch back to a weapon first: {seg:?}"
    );
    assert!(
        shots(&seg[inv + 2..]) >= 3,
        "then shooting resumes: {seg:?}"
    );
    assert!(r.engine.running());
    assert!(r.msgs().contains(&"QuickAttack".to_string()));
    assert_exclusive(&r.rec.snapshot());
}

#[test]
fn quick_attack_without_shooting() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(QUICK);
    ms(300);
    assert_eq!(
        r.rec.snapshot(),
        vec![Ev::Tap("1".into()), Ev::Tap("MB1".into())]
    );
    assert!(!r.engine.running());
}

#[test]
fn quick_attack_is_ignored_while_blocking() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(BLOCK);
    ms(200);
    r.tap_key(QUICK);
    ms(250);
    assert_eq!(r.rec.snapshot(), vec![Ev::Tap("1".into()), Ev::Btn(true)]);
    assert!(r.blocking());
}

#[test]
fn stop_during_quick_attack_stays_off() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(SHOOT);
    ms(150);
    r.tap_key(QUICK);
    ms(10);
    Rig::debounce();
    r.tap_key(SHOOT);
    ms(80);
    let m = r.rec.mark();
    ms(150);
    assert_eq!(r.rec.since(m), vec![]);
    assert!(!r.engine.running());
}

#[test]
fn unbound_quick_attack_does_nothing() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    lock_cfg(&r.engine.cfg).quick_attack_hotkey.clear();
    r.tap_key(QUICK);
    ms(150);
    assert_eq!(r.rec.snapshot(), vec![]);
}

#[test]
fn stress_all_three_modules() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Hold);
    r.tap_key(SHOOT);
    ms(100);
    for i in 0..30u64 {
        match i % 3 {
            0 => r.tap_key(QUICK),
            1 => {
                r.down(BLOCK);
                ms(10 + (i % 4) * 15);
                r.up(BLOCK);
            }
            _ => {
                r.tap_key(QUICK);
                r.tap_key(QUICK);
            }
        }
        ms(5 + (i % 6) * 9);
    }
    ms(400);
    let l = r.rec.snapshot();
    assert_exclusive(&l);
    for (i, e) in l.iter().enumerate() {
        if *e == Ev::Tap("MB1".into()) {
            assert!(
                i > 0 && is_inventory(&l[i - 1]),
                "click without `1` before it at {i}: {l:?}"
            );
        }
    }
    assert!(!r.blocking() && r.engine.running());
    let m = r.rec.mark();
    ms(250);
    assert!(shots(&r.rec.since(m)) >= 3, "shooting must still be alive");
}

#[test]
fn quick_attack_click_waits_for_the_weapon_switch() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    lock_cfg(&r.engine.cfg).quick_attack_equip_ms = 150;
    r.tap_key(QUICK);
    ms(500);
    let l = r.rec.snapshot();
    assert_eq!(l, vec![Ev::Tap("1".into()), Ev::Tap("MB1".into())]);
    let gap = r.rec.at(1).duration_since(r.rec.at(0));
    assert!(
        gap >= Duration::from_millis(140),
        "click came only {gap:?} after `1`"
    );
}

#[test]
fn quick_attack_waits_for_a_recent_weapon_switch() {
    let rec = Arc::new(Rec::default());
    let mut c = silent_cfg();
    c.quick_attack_equip_ms = 200;
    c.quick_attack_recover_ms = 0;
    let engine = Engine::with_output(Arc::new(Mutex::new(c)), rec.clone());
    *engine.last_switch.lock().unwrap() = Some(Instant::now());
    let t0 = Instant::now();
    assert!(engine.quick_attack());
    let first = rec.at(0).duration_since(t0);
    assert!(
        first >= Duration::from_millis(170),
        "`1` was sent only {first:?} after the switch"
    );
    *engine.last_switch.lock().unwrap() = Some(Instant::now() - Duration::from_secs(5));
    let n = rec.mark();
    let t1 = Instant::now();
    assert!(engine.quick_attack());
    assert!(rec.at(n).duration_since(t1) < Duration::from_millis(100));
}

struct Flaky {
    rec: Arc<Rec>,
    binding: &'static str,
    fails: std::sync::atomic::AtomicU32,
}

impl Output for Flaky {
    fn tap(&self, binding: &str) -> bool {
        self.rec.push(Ev::Tap(binding.to_string()));
        if binding == self.binding {
            let left = self.fails.load(Ordering::SeqCst);
            if left > 0 {
                self.fails.store(left - 1, Ordering::SeqCst);
                return false;
            }
        }
        true
    }
    fn block_button(&self, press: bool) -> bool {
        self.rec.push(Ev::Btn(press));
        true
    }
}

fn flaky_engine(fails: u32) -> (Engine, Arc<Rec>) {
    let rec = Arc::new(Rec::default());
    let mut c = Config::default();
    c.weapon_slot1 = "2".into();
    c.weapon_slot2 = "3".into();
    c.weapon_slot3.clear();
    c.execution_order = "AB".into();
    c.shoot_interval_ms = 15;
    c.shoot_interval_offset_ms = 0;
    c.weapon_switch_interval_ms = 40;
    c.weapon_switch_interval_offset_ms = 0;
    let out = Flaky {
        rec: rec.clone(),
        binding: "2",
        fails: std::sync::atomic::AtomicU32::new(fails),
    };
    (
        Engine::with_output(Arc::new(Mutex::new(c)), Arc::new(out)),
        rec,
    )
}

fn slot_taps(rec: &Rec) -> Vec<String> {
    rec.snapshot()
        .into_iter()
        .filter_map(|e| match e {
            Ev::Tap(s) if s == "2" || s == "3" => Some(s),
            _ => None,
        })
        .collect()
}

#[test]
fn rejected_weapon_switch_is_retried_not_skipped() {
    let (engine, rec) = flaky_engine(2);
    assert!(engine.start());
    ms(300);
    engine.stop();
    let slots = slot_taps(&rec);
    assert_eq!(
        &slots[..4],
        ["2", "2", "2", "3"],
        "2 retried until it went through: {slots:?}"
    );
}

#[test]
fn unsendable_weapon_switch_does_not_block_the_rotation() {
    let (engine, rec) = flaky_engine(u32::MAX);
    assert!(engine.start());
    ms(400);
    engine.stop();
    let slots = slot_taps(&rec);
    assert!(
        slots.iter().filter(|s| *s == "3").count() >= 1,
        "3 must still be reached: {slots:?}"
    );
    assert!(
        slots.iter().filter(|s| *s == "2").count() <= 12,
        "bounded retries: {slots:?}"
    );
}

#[test]
fn shooting_continues_while_a_switch_is_retried() {
    let (engine, rec) = flaky_engine(u32::MAX);
    assert!(engine.start());
    ms(300);
    engine.stop();
    assert!(shots(&rec.snapshot()) >= 8, "{:?}", rec.snapshot().len());
}

#[test]
fn quick_attack_recover_interval_delays_resume() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    lock_cfg(&r.engine.cfg).quick_attack_recover_ms = 300;
    r.tap_key(SHOOT);
    ms(150);
    let m = r.rec.mark();
    r.tap_key(QUICK);
    ms(200);
    let seg = r.rec.since(m);
    assert_eq!(
        seg.last(),
        Some(&Ev::Tap("MB1".into())),
        "nothing after the click yet: {seg:?}"
    );
    ms(350);
    let seg = r.rec.since(m);
    let click = seg
        .iter()
        .position(|e| *e == Ev::Tap("MB1".into()))
        .unwrap();
    assert!(
        is_weapon(&seg[click + 1]),
        "weapon switch right after the wait: {seg:?}"
    );
    assert!(shots(&seg[click + 1..]) >= 2, "{seg:?}");
    assert_exclusive(&r.rec.snapshot());
}

#[test]
fn block_cuts_the_recover_wait_short() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    lock_cfg(&r.engine.cfg).quick_attack_recover_ms = 5_000;
    r.tap_key(SHOOT);
    ms(100);
    r.tap_key(QUICK);
    ms(120);
    let m = r.rec.mark();
    r.tap_key(BLOCK);
    ms(300);
    let seg = r.rec.since(m);
    assert_eq!(
        seg,
        vec![Ev::Tap("1".into()), Ev::Btn(true)],
        "block took over: {seg:?}"
    );
    assert!(r.blocking());
    Rig::debounce();
    let m = r.rec.mark();
    r.tap_key(BLOCK);
    ms(300);
    let seg = r.rec.since(m);
    assert_eq!(seg[0], Ev::Btn(false));
    assert!(is_weapon(&seg[1]) && shots(&seg) >= 2, "{seg:?}");
}

#[test]
fn quick_attack_on_left_button_does_not_retrigger_itself() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    lock_cfg(&r.engine.cfg).quick_attack_hotkey = "MB1".into();
    let clicks = |r: &Rig| {
        r.rec
            .snapshot()
            .iter()
            .filter(|e| **e == Ev::Tap("MB1".into()))
            .count()
    };

    r.hk.handle(&EventType::ButtonPress(rdev::Button::Left));
    ms(150);
    assert_eq!(clicks(&r), 1);
    r.hk.handle(&EventType::ButtonPress(rdev::Button::Left));
    r.hk.handle(&EventType::ButtonRelease(rdev::Button::Left));
    ms(200);
    assert_eq!(clicks(&r), 1, "own click must not trigger another attack");
    r.hk.handle(&EventType::ButtonPress(rdev::Button::Left));
    ms(150);
    assert_eq!(clicks(&r), 2);
}

#[test]
fn injector_announces_and_consumes_button_events() {
    let rec = Arc::new(Rec::default());
    let inj = Injector::new(rec.clone());
    inj.tap("2");
    assert!(!inj.consume(rdev::Button::Left));
    inj.tap("MB1");
    assert!(
        !inj.consume(rdev::Button::Right),
        "other buttons are real input"
    );
    assert!(inj.consume(rdev::Button::Left));
    assert!(inj.consume(rdev::Button::Left));
    assert!(!inj.consume(rdev::Button::Left), "announcement used up");
    inj.block_button(true);
    assert!(inj.consume(rdev::Button::Right));
    assert!(!inj.consume(rdev::Button::Right));
    inj.tap("CTRL+MB4");
    assert!(inj.consume(rdev::Button::Unknown(1)));
}

fn silent_cfg() -> Config {
    let mut c = Config::default();
    c.weapon_slot1.clear();
    c.weapon_slot2.clear();
    c.weapon_slot3.clear();
    c.shoot_interval_ms = MAX_INTERVAL_MS;
    c.shoot_interval_offset_ms = 0;
    c
}

fn silent_engine() -> Engine {
    Engine::with_output(Arc::new(Mutex::new(silent_cfg())), Arc::new(Rec::default()))
}

#[test]
fn stop_on_idle_engine_returns_false() {
    let engine = silent_engine();
    assert!(!engine.stop());
    assert!(!engine.running());
}

#[test]
fn paused_flag_reports_only_transitions() {
    let engine = silent_engine();
    assert!(engine.set_paused(true));
    assert!(!engine.set_paused(true));
    assert!(engine.paused_flag().load(Ordering::SeqCst));
    assert!(engine.set_paused(false));
    assert!(!engine.set_paused(false));
}

#[test]
fn start_is_refused_while_blocked() {
    let engine = silent_engine();
    engine.set_paused(true);
    assert!(!engine.start(), "start must be refused while blocking");
    assert!(!engine.running());
    assert!(!engine.toggle());
}

#[test]
fn queued_shoot_intent_survives_block() {
    let engine = silent_engine();
    engine.set_paused(true);
    assert!(engine.set_shoot(true), "newly recorded");
    assert!(!engine.set_shoot(true), "second request is a no-op");
    assert!(engine.start_pending());
    assert!(engine.set_paused(false));
    assert!(!engine.start_pending());
    assert!(engine.running());
    assert!(engine.stop());
    assert!(!engine.stop());
}

#[test]
fn stop_cancels_queued_shoot() {
    let engine = silent_engine();
    engine.set_paused(true);
    engine.set_shoot(true);
    assert!(engine.stop(), "cancelling a queued start is a state change");
    assert!(!engine.stop());
    engine.set_paused(false);
    assert!(!engine.running());
}

#[test]
fn loop_liveness_conditions() {
    let engine = silent_engine();
    let mk = |my_gen: u64| LoopCtx {
        shoot_on: engine.shoot_on.clone(),
        generation: engine.generation.clone(),
        my_gen,
        paused: engine.paused.clone(),
        attack: engine.attack.clone(),
        last_switch: engine.last_switch.clone(),
        busy: engine.busy.clone(),
        ctl: engine.ctl.clone(),
        out: engine.out.clone(),
        resync_first: false,
        cfg: engine.cfg.clone(),
    };
    engine.shoot_on.store(true, Ordering::SeqCst);
    engine.generation.store(5, Ordering::SeqCst);
    assert!(mk(5).alive());
    assert!(!mk(4).alive(), "superseded generation");
    engine.paused.store(true, Ordering::SeqCst);
    assert!(!mk(5).alive(), "block engaged");
    engine.paused.store(false, Ordering::SeqCst);
    engine.shoot_on.store(false, Ordering::SeqCst);
    assert!(!mk(5).alive(), "shooting not wanted");
}

#[test]
fn guarded_tap_refuses_when_paused_or_stopped() {
    let rec = Arc::new(Rec::default());
    let engine = Engine::with_output(Arc::new(Mutex::new(silent_cfg())), rec.clone());
    let ctx = LoopCtx {
        shoot_on: engine.shoot_on.clone(),
        generation: engine.generation.clone(),
        my_gen: 0,
        paused: engine.paused.clone(),
        attack: engine.attack.clone(),
        last_switch: engine.last_switch.clone(),
        busy: engine.busy.clone(),
        ctl: engine.ctl.clone(),
        out: engine.out.clone(),
        resync_first: false,
        cfg: engine.cfg.clone(),
    };
    engine.shoot_on.store(true, Ordering::SeqCst);
    engine.paused.store(true, Ordering::SeqCst);
    assert_eq!(guarded_tap(&ctx, "MB2"), Tap::Refused);
    engine.paused.store(false, Ordering::SeqCst);
    engine.shoot_on.store(false, Ordering::SeqCst);
    assert_eq!(guarded_tap(&ctx, "MB2"), Tap::Refused);
    assert_eq!(engine.busy.load(Ordering::SeqCst), 0);
    assert!(rec.snapshot().is_empty());
    engine.shoot_on.store(true, Ordering::SeqCst);
    assert_eq!(guarded_tap(&ctx, "MB2"), Tap::Sent);
    assert_eq!(rec.snapshot(), vec![Ev::Tap("MB2".into())]);
    assert_eq!(engine.busy.load(Ordering::SeqCst), 0);
}

#[test]
fn shutdown_during_block_releases_and_stays_off() {
    let mut r = rig(ExecutionMode::Toggle, ExecutionMode::Toggle);
    r.tap_key(SHOOT);
    ms(100);
    Rig::debounce();
    r.tap_key(BLOCK);
    ms(200);
    assert!(r.blocking());
    let (dtx, _drx) = mpsc::channel();
    let (dbtx, _dbrx) = mpsc::channel();
    let (datx, _darx) = mpsc::channel();
    let dummy = Hotkeys::new(
        r.engine.clone(),
        Arc::new(AtomicBool::new(false)),
        dtx,
        dbtx,
        datx,
    );
    drop(std::mem::replace(&mut r.hk, dummy));
    drop(std::mem::replace(&mut r._block_tx, mpsc::channel().0));
    drop(std::mem::replace(&mut r._attack_tx, mpsc::channel().0));
    let rec = r.rec.clone();
    let engine = r.engine.clone();
    ms(200);
    let l = rec.snapshot();
    assert_eq!(l.last(), Some(&Ev::Btn(false)), "button must be up: {l:?}");
    assert!(!engine.paused_flag().load(Ordering::SeqCst));
    assert!(!engine.running(), "shutdown must not resume shooting");
    let m = rec.mark();
    ms(100);
    assert_eq!(rec.since(m), vec![]);
}
