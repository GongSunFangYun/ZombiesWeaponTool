use super::executor::{Engine, EngineMsg, lock_cfg};
use crate::core::config::ExecutionMode;
use crate::core::keymap;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

const DEBOUNCE: Duration = Duration::from_millis(300);

type InputId = (Option<rdev::Key>, Option<rdev::Button>);

pub struct Hotkeys {
    engine: Arc<Engine>,
    interacting: Arc<AtomicBool>,
    tx: Sender<EngineMsg>,
    block_tx: Sender<bool>,
    attack_tx: Sender<()>,
    last_toggle: Instant,
    last_router: Instant,
    last_block: Instant,
    block_down: Option<InputId>,
    down: HashSet<rdev::Key>,
}

impl Hotkeys {
    pub fn new(
        engine: Arc<Engine>,
        interacting: Arc<AtomicBool>,
        tx: Sender<EngineMsg>,
        block_tx: Sender<bool>,
        attack_tx: Sender<()>,
    ) -> Self {
        let past = Instant::now()
            .checked_sub(DEBOUNCE)
            .unwrap_or_else(Instant::now);
        Hotkeys {
            engine,
            interacting,
            tx,
            block_tx,
            attack_tx,
            last_toggle: past,
            last_router: past,
            last_block: past,
            block_down: None,
            down: HashSet::new(),
        }
    }

    fn want_shoot(&self) {
        if self.engine.set_shoot(true) {
            let queued = self.engine.start_pending();
            let _ = self.tx.send(if queued {
                EngineMsg::StartQueued
            } else {
                EngineMsg::Toggled(true)
            });
        }
    }

    pub fn handle(&mut self, et: &rdev::EventType) {
        let (k, button, is_press) = match et {
            rdev::EventType::KeyPress(k) => (Some(*k), None, true),
            rdev::EventType::KeyRelease(k) => (Some(*k), None, false),
            rdev::EventType::ButtonPress(b) => (None, Some(*b), true),
            rdev::EventType::ButtonRelease(b) => (None, Some(*b), false),
            _ => return,
        };
        let mut is_repeat = false;
        if let Some(k) = k {
            if is_press {
                is_repeat = !self.down.insert(k);
            } else {
                self.down.remove(&k);
            }
        }
        if let Some(b) = button
            && self.engine.consume_echo(b)
        {
            return;
        }
        let ident: InputId = (k, button);

        if !is_press && self.block_down == Some(ident) {
            self.block_down = None;
            let _ = self.block_tx.send(false);
            return;
        }

        let matches_binding = |binding: &str| {
            if let Some(b) = button {
                keymap::binding_to_button(binding.rsplit('+').next().unwrap_or("")) == Some(b)
            } else if let Some(k) = k {
                keymap::binding_main_key(binding) == Some(k)
            } else {
                false
            }
        };
        let (is_exec, is_router, is_block, is_quick, exec_mode, block_mode) = {
            let c = lock_cfg(&self.engine.cfg);
            (
                matches_binding(&c.execution_hotkey),
                matches_binding(&c.router_hotkey),
                matches_binding(&c.block_hotkey),
                !c.quick_attack_hotkey.is_empty() && matches_binding(&c.quick_attack_hotkey),
                c.execution_mode,
                c.block_mode,
            )
        };

        if self.interacting.load(Ordering::Relaxed) {
            if is_press {
                if !is_repeat {
                    if let Some(k) = k {
                        let _ = self.tx.send(EngineMsg::CaptureKey(k));
                    } else if let Some(b) = button {
                        let _ = self.tx.send(EngineMsg::CaptureButton(b));
                    }
                }
            } else if is_exec && exec_mode == ExecutionMode::Hold && self.engine.stop() {
                let _ = self.tx.send(EngineMsg::Toggled(false));
            }
            return;
        }

        if is_block {
            match block_mode {
                ExecutionMode::Hold => {
                    if is_press && !is_repeat && self.block_down.is_none() {
                        self.block_down = Some(ident);
                        let _ = self.block_tx.send(true);
                    }
                }
                ExecutionMode::Toggle => {
                    if is_press && !is_repeat && self.last_block.elapsed() >= DEBOUNCE {
                        self.last_block = Instant::now();
                        let on = !self.engine.paused_flag().load(Ordering::SeqCst);
                        let _ = self.block_tx.send(on);
                    }
                }
            }
        } else if is_quick {
            if is_press && !is_repeat {
                let _ = self.attack_tx.send(());
            }
        } else if is_exec {
            match exec_mode {
                ExecutionMode::Hold => {
                    if is_press {
                        if !is_repeat {
                            self.want_shoot();
                        }
                    } else if self.engine.stop() {
                        let _ = self.tx.send(EngineMsg::Toggled(false));
                    }
                }
                ExecutionMode::Toggle => {
                    if is_press && !is_repeat && self.last_toggle.elapsed() >= DEBOUNCE {
                        self.last_toggle = Instant::now();
                        if self.engine.running() {
                            if self.engine.stop() {
                                let _ = self.tx.send(EngineMsg::Toggled(false));
                            }
                        } else {
                            self.want_shoot();
                        }
                    }
                }
            }
        } else if is_router && is_press && !is_repeat && self.last_router.elapsed() >= DEBOUNCE {
            self.last_router = Instant::now();
            let _ = self.tx.send(EngineMsg::RouterNext);
        }
    }
}

pub fn start_listener(
    engine: Arc<Engine>,
    interacting: Arc<AtomicBool>,
    tx: Sender<EngineMsg>,
    block_tx: Sender<bool>,
    attack_tx: Sender<()>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let tx_fail = tx.clone();
        let mut hk = Hotkeys::new(engine, interacting, tx, block_tx, attack_tx);
        let result = rdev::listen(move |ev| hk.handle(&ev.event_type));
        if let Err(e) = result {
            let _ = tx_fail.send(EngineMsg::ListenerFailed(format!("{:?}", e)));
        }
    })
}
