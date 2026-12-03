use super::view::ui;
use crate::core::config::{self, Config, ExecutionMode, MAX_INTERVAL_MS};
use crate::core::keymap;
use crate::core::lang::{self, Lang, tr};
use crate::core::router;
use crate::core::session;
use crate::core::watcher::{self, WatchedPath};
use crate::engine::{self, Engine, EngineMsg};
use crate::tfmt;
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    style::{Color as CrosstermColor, Print, ResetColor, SetForegroundColor},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Span,
};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};
use std::{fs, io};

pub(super) const BANNER: [&str; 6] = [
    r#"  _____               _     _         __        __                         _____           _ "#,
    r#" |__  /___  _ __ ___ | |__ (_) ___  __\ \      / /__  __ _ _ __   ___  _ _|_   _|__   ___ | |"#,
    r#"   / // _ \| '_ ` _ \| '_ \| |/ _ \/ __\ \ /\ / / _ \/ _` | '_ \ / _ \| '_ \| |/ _ \ / _ \| |"#,
    r#"  / /| (_) | | | | | | |_) | |  __/\__ \\ V  V /  __/ (_| | |_) | (_) | | | | | (_) | (_) | |"#,
    r#" /____\___/|_| |_| |_|_.__/|_|\___||___/ \_/\_/  \__|\__,_| .__/ \___/|_| |_|_|\___/ \___/|_|"#,
    r#"                                                          |_|                                "#,
];

pub(super) const TOP_BAR_PREFIX: &str = "© GongSunFangYun | ";
pub(super) const TOP_BAR_URL: &str = "https://github.com/GongSunFangYun/ZombiesWeaponTool";
const WEBSITE_URL: &str = "https://zombiesweapontool.dpdns.org";

const TOTAL_FIELDS: usize = 23;

const F_WEAPON1: usize = 0;
const F_WEAPON2: usize = 1;
const F_WEAPON3: usize = 2;
const F_EXEC_KEY: usize = 3;
const F_ROUTER: usize = 4;
pub(super) const F_BLOCK_KEY: usize = 5;
const F_INVENTORY: usize = 6;
pub(super) const F_BLOCK_MODE: usize = 7;
pub(super) const F_ORDER: usize = 8;
pub(super) const F_MODE: usize = 9;
const F_RANDOM: usize = 10;
const F_SWITCH: usize = 11;
const F_SWITCH_OFF: usize = 12;
const F_SHOOT: usize = 13;
const F_SHOOT_OFF: usize = 14;
pub(super) const F_QUICK_KEY: usize = 15;
const F_QUICK_RECOVER: usize = 16;
const F_QUICK_EQUIP: usize = 17;
pub(super) const A_EXPORT: usize = 18;
pub(super) const A_LOAD: usize = 19;
pub(super) const A_ROUTER: usize = 20;
pub(super) const A_WEBSITE: usize = 21;
pub(super) const A_LANG: usize = 22;

const NUMERIC_FIELDS: [usize; 6] = [
    F_SWITCH,
    F_SWITCH_OFF,
    F_SHOOT,
    F_SHOOT_OFF,
    F_QUICK_EQUIP,
    F_QUICK_RECOVER,
];

const HOTKEY_FIELDS: [usize; 4] = [F_EXEC_KEY, F_ROUTER, F_BLOCK_KEY, F_QUICK_KEY];

const BINDING_FIELDS: [usize; 8] = [
    F_WEAPON1,
    F_WEAPON2,
    F_WEAPON3,
    F_EXEC_KEY,
    F_ROUTER,
    F_BLOCK_KEY,
    F_INVENTORY,
    F_QUICK_KEY,
];

const TRIGGER_FIELDS: [usize; 7] = [
    F_WEAPON1,
    F_WEAPON2,
    F_WEAPON3,
    F_EXEC_KEY,
    F_ROUTER,
    F_BLOCK_KEY,
    F_QUICK_KEY,
];

pub(super) const LEFT_ROWS: [&[usize]; 5] = [
    &[F_WEAPON1, F_WEAPON2, F_WEAPON3],
    &[F_EXEC_KEY, F_ROUTER],
    &[F_ORDER, F_MODE, F_RANDOM],
    &[F_SWITCH, F_SWITCH_OFF],
    &[F_SHOOT, F_SHOOT_OFF],
];

pub(super) const RIGHT_ROWS: [&[usize]; 6] = [
    &[F_BLOCK_KEY],
    &[F_INVENTORY],
    &[F_BLOCK_MODE],
    &[F_QUICK_KEY],
    &[F_QUICK_EQUIP],
    &[F_QUICK_RECOVER],
];

pub(super) const BLOCK_ROWS: std::ops::Range<usize> = 0..3;
pub(super) const QUICK_ROWS: std::ops::Range<usize> = 3..6;

pub(super) const OPS_ROWS: [&[usize]; 1] = [&[A_EXPORT, A_LOAD, A_ROUTER, A_WEBSITE, A_LANG]];

const TAB_ORDER: [usize; TOTAL_FIELDS] = [
    F_WEAPON1,
    F_WEAPON2,
    F_WEAPON3,
    F_EXEC_KEY,
    F_ROUTER,
    F_ORDER,
    F_MODE,
    F_RANDOM,
    F_SWITCH,
    F_SWITCH_OFF,
    F_SHOOT,
    F_SHOOT_OFF,
    F_BLOCK_KEY,
    F_INVENTORY,
    F_BLOCK_MODE,
    F_QUICK_KEY,
    F_QUICK_EQUIP,
    F_QUICK_RECOVER,
    A_EXPORT,
    A_LOAD,
    A_ROUTER,
    A_WEBSITE,
    A_LANG,
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Pane {
    Left,
    Right,
    Ops,
}

impl Pane {
    fn rows(self) -> &'static [&'static [usize]] {
        match self {
            Pane::Left => &LEFT_ROWS,
            Pane::Right => &RIGHT_ROWS,
            Pane::Ops => &OPS_ROWS,
        }
    }
}

fn locate(fi: usize) -> (Pane, usize, usize) {
    for pane in [Pane::Left, Pane::Right, Pane::Ops] {
        for (r, row) in pane.rows().iter().enumerate() {
            if let Some(c) = row.iter().position(|&f| f == fi) {
                return (pane, r, c);
            }
        }
    }
    (Pane::Left, 0, 0)
}

fn visual_position(fi: usize) -> (i32, i32) {
    let (pane, _, column) = locate(fi);
    let x = if pane == Pane::Right {
        3
    } else {
        column as i32
    };
    let y = match fi {
        F_WEAPON1 | F_WEAPON2 | F_WEAPON3 => 0,
        F_EXEC_KEY | F_ROUTER => 1,
        F_ORDER | F_MODE | F_RANDOM => 5,
        F_SWITCH | F_SWITCH_OFF => 8,
        F_SHOOT | F_SHOOT_OFF => 9,
        F_BLOCK_KEY => 1,
        F_INVENTORY => 2,
        F_BLOCK_MODE => 3,
        F_QUICK_KEY => 8,
        F_QUICK_EQUIP => 9,
        F_QUICK_RECOVER => 10,
        _ => 13,
    };
    (x, y)
}

fn nearest_field(current: usize, mut candidate: impl FnMut(usize) -> bool) -> Option<usize> {
    let (current_x, current_y) = visual_position(current);
    TAB_ORDER
        .into_iter()
        .filter(|&field| field != current && candidate(field))
        .min_by_key(|&field| {
            let (x, y) = visual_position(field);
            (
                (y - current_y).unsigned_abs(),
                (x - current_x).unsigned_abs(),
                field,
            )
        })
}

fn ops_up_target(field: usize) -> Option<usize> {
    match field {
        A_EXPORT => Some(F_SHOOT),
        A_LOAD | A_ROUTER => Some(F_SHOOT_OFF),
        A_WEBSITE | A_LANG => Some(F_QUICK_RECOVER),
        _ => None,
    }
}

fn ops_down_target(pane: Pane, column: usize) -> Option<usize> {
    match (pane, column) {
        (Pane::Left, 0) => Some(A_EXPORT),
        (Pane::Left, _) => Some(A_ROUTER),
        (Pane::Right, _) => Some(A_WEBSITE),
        (Pane::Ops, _) => None,
    }
}

fn binding_value(cfg: &Config, fi: usize) -> &str {
    match fi {
        F_WEAPON1 => &cfg.weapon_slot1,
        F_WEAPON2 => &cfg.weapon_slot2,
        F_WEAPON3 => &cfg.weapon_slot3,
        F_EXEC_KEY => &cfg.execution_hotkey,
        F_ROUTER => &cfg.router_hotkey,
        F_BLOCK_KEY => &cfg.block_hotkey,
        F_INVENTORY => &cfg.inventory_hotkey,
        F_QUICK_KEY => &cfg.quick_attack_hotkey,
        _ => "",
    }
}

fn binding_label(fi: usize) -> &'static str {
    match fi {
        F_WEAPON1 => tr("zwt.mainpage.field.weapon_slot1"),
        F_WEAPON2 => tr("zwt.mainpage.field.weapon_slot2"),
        F_WEAPON3 => tr("zwt.mainpage.field.weapon_slot3"),
        F_EXEC_KEY => tr("zwt.mainpage.field.execution_hotkey"),
        F_ROUTER => tr("zwt.mainpage.keybind.quick_switch"),
        F_BLOCK_KEY => tr("zwt.mainpage.keybind.block"),
        F_INVENTORY => tr("zwt.mainpage.field.inventory"),
        F_QUICK_KEY => tr("zwt.mainpage.keybind.quick_attack"),
        _ => "",
    }
}

#[derive(Clone, Copy, PartialEq)]
enum FieldKind {
    Binding,
    Number,
    Order,
    Toggle,
    Action,
}

#[derive(Clone, PartialEq)]
enum Mode {
    Normal,
    Capture { field: usize },
    Edit { field: usize, buf: String },
    OrderEdit { field: usize, buf: String },
}

#[derive(Clone, Copy, PartialEq)]
#[allow(dead_code)]
enum MsgKind {
    Info,
    Ok,
    Err,
}

#[allow(dead_code)]
struct StatusMsg {
    text: String,
    kind: MsgKind,
}

#[derive(Clone, Copy)]
enum DialogKind {
    Export,
    Load,
    Router,
}

pub(super) struct RouterEntry {
    pub(super) path: PathBuf,
    pub(super) valid: bool,
    error: String,
}

pub(super) struct App {
    pub(super) cfg: Config,
    shared: Arc<Mutex<Config>>,
    pub(super) engine: Arc<Engine>,
    pub(super) blocked: Arc<AtomicBool>,
    block_tx: mpsc::Sender<bool>,
    msg_rx: mpsc::Receiver<EngineMsg>,
    interacting: Arc<AtomicBool>,
    pub(super) config_source: Option<PathBuf>,
    config_mtime: Option<SystemTime>,
    watched_path: WatchedPath,
    router_path: Option<PathBuf>,
    session_path: PathBuf,
    pub(super) router_files: Vec<RouterEntry>,
    pub(super) router_index: usize,
    focus: usize,
    mode: Mode,
    #[allow(dead_code)]
    status: Option<StatusMsg>,
    should_quit: bool,
    saved_lang: Option<Lang>,
    reload_pending: bool,
    pub(super) view_scroll: Cell<(u16, u16)>,
    pub(super) top_link: Cell<Option<Rect>>,
}

impl App {
    pub(super) fn new() -> Self {
        let lang_override = lang::init();
        let shared = Arc::new(Mutex::new(Config::default()));
        let engine = Arc::new(Engine::new(shared.clone()));
        let blocked = engine.paused_flag();
        let interacting = Arc::new(AtomicBool::new(false));
        let watched_path: WatchedPath = Arc::new(Mutex::new(None));
        let (tx, msg_rx) = mpsc::channel();
        let (block_tx, block_rx) = mpsc::channel::<bool>();
        let (attack_tx, attack_rx) = mpsc::channel::<()>();
        let _listener = engine::start_listener(
            engine.clone(),
            interacting.clone(),
            tx.clone(),
            block_tx.clone(),
            attack_tx,
        );
        let _quick_attack = engine::start_quick_attack(engine.clone(), tx.clone(), attack_rx);
        let _blocker = engine::start_block(engine.clone(), blocked.clone(), tx.clone(), block_rx);
        let _watcher = watcher::start_watcher(watched_path.clone(), tx);
        let mut app = App {
            cfg: Config::default(),
            shared,
            engine,
            blocked,
            block_tx,
            msg_rx,
            interacting,
            config_source: None,
            config_mtime: None,
            watched_path,
            router_path: None,
            session_path: session::state_path(),
            router_files: Vec::new(),
            router_index: 0,
            focus: 0,
            mode: Mode::Normal,
            status: None,
            should_quit: false,
            saved_lang: None,
            reload_pending: false,
            view_scroll: Cell::new((0, 0)),
            top_link: Cell::new(None),
        };
        app.restore_session(lang_override);
        if app.status.is_none() {
            app.status = Some(StatusMsg {
                text: tr("zwt.mainpage.hint.initial").into(),
                kind: MsgKind::Info,
            });
        }
        app.touch_config_mtime();
        app.note_config_source();
        app
    }

    fn restore_session(&mut self, lang_override: Option<Lang>) {
        let Some(state) = session::load_from(&self.session_path) else {
            self.load_default_config();
            return;
        };
        self.saved_lang = state.language;
        if lang_override.is_none()
            && let Some(l) = state.language
        {
            Lang::set(l);
        }
        self.restore_with_state(state);
    }

    fn restore_with_state(&mut self, state: session::SessionState) {
        if let Some(rp) = &state.last_router {
            let rp = PathBuf::from(rp);
            if rp.exists()
                && let Err(e) = self.load_router_path(&rp)
            {
                self.status = Some(StatusMsg {
                    text: tfmt!("zwt.message.preset_restore_failed", e),
                    kind: MsgKind::Err,
                });
            }
        }
        let applied = if let Some(cp) = &state.last_config {
            let cp = PathBuf::from(cp);
            if cp.exists() {
                self.apply_config_path(&cp).is_ok()
            } else {
                false
            }
        } else {
            false
        };
        if !applied {
            if let Some(idx) = self.router_files.iter().position(|e| e.valid) {
                let p = self.router_files[idx].path.clone();
                if self.apply_config_path(&p).is_ok() {
                    self.router_index = idx;
                } else {
                    self.load_default_config();
                }
            } else {
                self.load_default_config();
            }
        }
        if !self.router_files.is_empty() {
            if let Some(cp) = self.config_source.as_ref()
                && let Some(idx) = self.router_files.iter().position(|e| {
                    e.valid
                        && e.path
                            .to_string_lossy()
                            .eq_ignore_ascii_case(&cp.to_string_lossy())
                })
            {
                self.router_index = idx;
                self.save_session();
                return;
            }
            let recorded = state.router_index;
            self.router_index =
                if recorded < self.router_files.len() && self.router_files[recorded].valid {
                    recorded
                } else {
                    self.router_files.iter().position(|e| e.valid).unwrap_or(0)
                };
        }
        self.save_session();
    }

    fn load_default_config(&mut self) {
        let default_path = Path::new("zwtcfg.json");
        if default_path.exists() {
            match config::load_from_path(default_path) {
                Ok(cfg) => {
                    self.cfg = cfg;
                    self.config_source = Some(default_path.to_path_buf());
                    self.note_config_source();
                    self.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.auto_loaded", default_path.display()),
                        kind: MsgKind::Ok,
                    });
                }
                Err(e) => {
                    self.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.auto_load_failed", e),
                        kind: MsgKind::Err,
                    });
                }
            }
        } else {
            match config::save_to_path(&self.cfg, default_path) {
                Ok(()) => {
                    self.config_source = Some(default_path.to_path_buf());
                    self.note_config_source();
                    self.status = Some(StatusMsg {
                        text: tfmt!(
                            "zwt.message.default_config_generated",
                            default_path.display()
                        ),
                        kind: MsgKind::Ok,
                    });
                }
                Err(e) => {
                    self.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.default_config_generation_failed", e),
                        kind: MsgKind::Err,
                    });
                }
            }
        }
    }

    fn save_session(&mut self) {
        let state = session::SessionState {
            last_config: self.config_source.as_ref().map(|p| p.display().to_string()),
            last_router: self.router_path.as_ref().map(|p| p.display().to_string()),
            router_index: self.router_index,
            language: self.saved_lang,
        };
        if let Err(e) = session::save_to(&self.session_path, &state) {
            self.status = Some(StatusMsg {
                text: tfmt!("zwt.message.session_save_failed", e),
                kind: MsgKind::Err,
            });
        }
    }

    fn handle_event(&mut self, ev: Event) -> Option<DialogKind> {
        if let Event::Key(k) = &ev
            && k.kind != KeyEventKind::Press
        {
            return None;
        }
        if let Event::Key(k) = &ev
            && k.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(k.code, KeyCode::Char('q') | KeyCode::Char('Q'))
        {
            self.should_quit = true;
            return None;
        }
        match self.mode.clone() {
            Mode::Capture { field } => self.handle_capture(field, ev),
            Mode::Edit { field, buf } => self.handle_edit(field, buf, ev),
            Mode::OrderEdit { .. } => None,
            Mode::Normal => self.handle_normal(ev),
        }
    }

    fn handle_capture(&mut self, _field: usize, _ev: Event) -> Option<DialogKind> {
        None
    }

    fn capture_button(&mut self, b: rdev::Button) {
        let Mode::Capture { field } = self.mode.clone() else {
            return;
        };
        let Some(name) = keymap::rdev_button_name(b) else {
            self.status = Some(StatusMsg {
                text: tr("zwt.message.mouse_button_unknown").into(),
                kind: MsgKind::Info,
            });
            return;
        };
        if name == "MB1" && !HOTKEY_FIELDS.contains(&field) {
            self.status = Some(StatusMsg {
                text: tr("zwt.message.left_button_hotkey_only").into(),
                kind: MsgKind::Info,
            });
        } else {
            self.bind(field, name);
        }
    }

    fn bind(&mut self, field: usize, name: String) {
        let name = keymap::normalize_binding(&name);
        let previous = binding_value(&self.cfg, field).to_string();
        let swapped_with = self.find_binding_conflict_field(field, &name);
        if let Some(other) = swapped_with {
            let mut candidate = self.cfg.clone();
            set_binding_value(&mut candidate, other, previous);
            set_binding_value(&mut candidate, field, name.clone());
            if candidate.validate().is_err() {
                self.status = Some(StatusMsg {
                    text: tfmt!("zwt.message.bind_failed", name, binding_label(other)),
                    kind: MsgKind::Err,
                });
                return;
            }
            self.cfg = candidate;
        } else {
            self.set_binding(field, name);
        }
        self.mode = Mode::Normal;
        self.status = Some(StatusMsg {
            text: if let Some(other) = swapped_with {
                tfmt!(
                    "zwt.message.bindings_swapped",
                    binding_label(field),
                    binding_label(other)
                )
            } else {
                tr("zwt.message.binding_saved").into()
            },
            kind: MsgKind::Ok,
        });
        self.auto_save();
    }

    #[cfg(test)]
    fn find_binding_conflict(&self, field: usize, name: &str) -> Option<&'static str> {
        self.find_binding_conflict_field(field, name)
            .map(binding_label)
    }

    fn find_binding_conflict_field(&self, field: usize, name: &str) -> Option<usize> {
        const HOTKEYS: [usize; 4] = HOTKEY_FIELDS;
        let name = keymap::normalize_binding(name);
        if field == F_INVENTORY {
            return HOTKEYS
                .into_iter()
                .find(|&idx| binding_value(&self.cfg, idx) == name);
        }
        if !TRIGGER_FIELDS.contains(&field) {
            return None;
        }
        let mut others: Vec<usize> = TRIGGER_FIELDS
            .iter()
            .copied()
            .filter(|&i| i != field)
            .collect();
        if HOTKEYS.contains(&field) {
            others.push(F_INVENTORY);
        }
        others
            .into_iter()
            .find(|&idx| binding_value(&self.cfg, idx) == name)
    }

    fn order_edit_key(&mut self, field: usize, k: rdev::Key) {
        let buf = match &self.mode {
            Mode::OrderEdit { buf, .. } => buf.clone(),
            _ => return,
        };
        match k {
            rdev::Key::Escape => {
                self.mode = Mode::Normal;
                self.status = None;
            }
            rdev::Key::Backspace => {
                let mut buf = buf;
                buf.pop();
                self.mode = Mode::OrderEdit { field, buf };
            }
            rdev::Key::Return => {
                if is_valid_order(&buf) {
                    self.cfg.execution_order = buf;
                    self.mode = Mode::Normal;
                    self.status = Some(StatusMsg {
                        text: tr("zwt.message.order_updated").into(),
                        kind: MsgKind::Ok,
                    });
                    self.auto_save();
                } else {
                    self.status = Some(StatusMsg {
                        text: tr("zwt.message.order_invalid").into(),
                        kind: MsgKind::Err,
                    });
                }
            }
            rdev::Key::KeyA | rdev::Key::KeyB | rdev::Key::KeyC => {
                let up = match k {
                    rdev::Key::KeyA => 'A',
                    rdev::Key::KeyB => 'B',
                    _ => 'C',
                };
                if buf.len() < 3 && !buf.contains(up) {
                    let mut buf = buf;
                    buf.push(up);
                    self.mode = Mode::OrderEdit { field, buf };
                    self.status = None;
                }
            }
            _ => {}
        }
    }

    fn handle_edit(&mut self, field: usize, buf: String, ev: Event) -> Option<DialogKind> {
        let mut buf = buf;
        if let Event::Key(k) = ev {
            match k.code {
                KeyCode::Char(c) if c.is_ascii_digit() && buf.len() < 7 => buf.push(c),
                KeyCode::Backspace => {
                    buf.pop();
                }
                KeyCode::Enter => {
                    let v = if buf.is_empty() {
                        0
                    } else {
                        buf.parse::<u64>().unwrap_or(u64::MAX)
                    };
                    let is_interval = matches!(field, F_SWITCH | F_SHOOT);
                    let error = if is_interval && v == 0 {
                        Some(tr("zwt.message.interval_zero").to_string())
                    } else if v > MAX_INTERVAL_MS {
                        Some(tfmt!("zwt.message.value_too_large", MAX_INTERVAL_MS))
                    } else {
                        None
                    };
                    if let Some(text) = error {
                        self.status = Some(StatusMsg {
                            text,
                            kind: MsgKind::Err,
                        });
                        self.mode = Mode::Edit { field, buf };
                        return None;
                    }
                    self.set_numeric(field, v);
                    self.mode = Mode::Normal;
                    self.status = Some(StatusMsg {
                        text: tr("zwt.message.value_updated").into(),
                        kind: MsgKind::Ok,
                    });
                    self.auto_save();
                    return None;
                }
                KeyCode::Esc => {
                    self.mode = Mode::Normal;
                    self.status = None;
                    return None;
                }
                _ => {}
            }
        }
        self.mode = Mode::Edit { field, buf };
        None
    }

    fn handle_normal(&mut self, ev: Event) -> Option<DialogKind> {
        if let Event::Key(k) = ev {
            match k.code {
                KeyCode::Tab => self.move_tab(1),
                KeyCode::BackTab => self.move_tab(-1),
                KeyCode::Right => self.move_horizontal(1),
                KeyCode::Left => self.move_horizontal(-1),
                KeyCode::Up => self.move_vertical(-1),
                KeyCode::Down => self.move_vertical(1),
                KeyCode::Enter => {
                    return self.confirm();
                }
                _ => {}
            }
        }
        None
    }

    fn confirm(&mut self) -> Option<DialogKind> {
        self.status = None;
        match self.focus {
            f if BINDING_FIELDS.contains(&f) => {
                self.mode = Mode::Capture { field: f };
                None
            }
            F_ORDER => {
                self.mode = Mode::OrderEdit {
                    field: F_ORDER,
                    buf: self.cfg.execution_order.clone(),
                };
                None
            }
            F_MODE => {
                self.cfg.execution_mode = match self.cfg.execution_mode {
                    ExecutionMode::Hold => ExecutionMode::Toggle,
                    ExecutionMode::Toggle => ExecutionMode::Hold,
                };
                let label = if self.cfg.execution_mode == ExecutionMode::Hold {
                    tr("zwt.common.hold")
                } else {
                    tr("zwt.common.toggle")
                };
                self.status = Some(StatusMsg {
                    text: tfmt!("zwt.message.execution_mode_changed", label),
                    kind: MsgKind::Ok,
                });
                self.auto_save();
                None
            }
            F_RANDOM => {
                self.cfg.random_execution = !self.cfg.random_execution;
                let on = if self.cfg.random_execution {
                    tr("zwt.common.on")
                } else {
                    tr("zwt.common.off")
                };
                self.status = Some(StatusMsg {
                    text: tfmt!("zwt.message.random_order_changed", on),
                    kind: MsgKind::Ok,
                });
                self.auto_save();
                None
            }
            F_BLOCK_MODE => {
                self.cfg.block_mode = match self.cfg.block_mode {
                    ExecutionMode::Hold => ExecutionMode::Toggle,
                    ExecutionMode::Toggle => ExecutionMode::Hold,
                };
                let label = if self.cfg.block_mode == ExecutionMode::Hold {
                    tr("zwt.common.hold")
                } else {
                    tr("zwt.common.toggle")
                };
                self.status = Some(StatusMsg {
                    text: tfmt!("zwt.message.block_mode_changed", label),
                    kind: MsgKind::Ok,
                });
                self.auto_save();
                None
            }
            f if NUMERIC_FIELDS.contains(&f) => {
                let v = self.numeric_value(f);
                self.mode = Mode::Edit {
                    field: f,
                    buf: v.to_string(),
                };
                None
            }
            A_EXPORT => Some(DialogKind::Export),
            A_LOAD => Some(DialogKind::Load),
            A_ROUTER => Some(DialogKind::Router),
            A_WEBSITE => {
                match open_website() {
                    Ok(()) => {
                        self.status = Some(StatusMsg {
                            text: tr("zwt.message.website_opened").into(),
                            kind: MsgKind::Ok,
                        });
                    }
                    Err(error) => {
                        self.status = Some(StatusMsg {
                            text: tfmt!("zwt.message.website_open_failed", error),
                            kind: MsgKind::Err,
                        });
                    }
                }
                None
            }
            A_LANG => {
                self.switch_language();
                None
            }
            _ => None,
        }
    }

    fn switch_language(&mut self) {
        let new = Lang::toggle();
        self.saved_lang = Some(new);
        let text = match new {
            Lang::En => tr("zwt.message.language_switched_en"),
            Lang::Zh => tr("zwt.message.language_switched_zh"),
        };
        self.status = Some(StatusMsg {
            text: text.into(),
            kind: MsgKind::Ok,
        });
        self.save_session();
    }

    fn move_tab(&mut self, dir: i32) {
        self.status = None;
        let pos = TAB_ORDER.iter().position(|&f| f == self.focus).unwrap_or(0);
        let next = (pos as i32 + dir).rem_euclid(TAB_ORDER.len() as i32) as usize;
        self.focus = TAB_ORDER[next];
    }

    fn move_horizontal(&mut self, dir: i32) {
        self.status = None;
        let (pane, r, c) = locate(self.focus);
        let row = pane.rows()[r];
        let nc = c as i32 + dir;
        if (0..row.len() as i32).contains(&nc) {
            self.focus = row[nc as usize];
            return;
        }
        if pane == Pane::Ops {
            return;
        }
        let target_pane = if pane == Pane::Left {
            Pane::Right
        } else {
            Pane::Left
        };
        if let Some(target) = nearest_field(self.focus, |field| locate(field).0 == target_pane) {
            self.focus = target;
        }
    }

    fn move_vertical(&mut self, dir: i32) {
        self.status = None;
        let (pane, _, c) = locate(self.focus);
        let (_, current_y) = visual_position(self.focus);
        if let Some(target) = nearest_field(self.focus, |field| {
            let (candidate_pane, _, _) = locate(field);
            let (_, candidate_y) = visual_position(field);
            candidate_pane == pane
                && if dir < 0 {
                    candidate_y < current_y
                } else {
                    candidate_y > current_y
                }
        }) {
            self.focus = target;
            return;
        }
        let target = if pane == Pane::Ops && dir < 0 {
            ops_up_target(self.focus)
        } else if pane != Pane::Ops && dir > 0 {
            ops_down_target(pane, c)
        } else {
            None
        };
        if let Some(target) = target {
            self.focus = target;
        }
    }

    fn sync_engine(&mut self) {
        *self
            .shared
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = self.cfg.clone();
    }

    fn touch_config_mtime(&mut self) {
        self.config_mtime = self
            .config_source
            .as_ref()
            .and_then(|p| fs::metadata(p).ok())
            .and_then(|m| m.modified().ok());
    }

    fn note_config_source(&mut self) {
        *self
            .watched_path
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = self.config_source.clone();
    }

    fn auto_save(&mut self) {
        let path = self
            .config_source
            .clone()
            .unwrap_or_else(|| PathBuf::from("zwtcfg.json"));
        let mut backed_up: Option<String> = None;
        if self.reload_pending && path.exists() {
            let bak = format!("{}.bak", path.display());
            if fs::copy(&path, &bak).is_ok() {
                backed_up = Some(bak);
            }
        }
        self.reload_pending = false;
        if let Err(e) = config::save_to_path(&self.cfg, &path) {
            self.status = Some(StatusMsg {
                text: tfmt!("zwt.message.auto_save_failed", e),
                kind: MsgKind::Err,
            });
        } else if let Some(bak) = backed_up {
            self.status = Some(StatusMsg {
                text: tfmt!("zwt.message.external_edit_backup", bak),
                kind: MsgKind::Info,
            });
        }
        self.touch_config_mtime();
        self.sync_engine();
    }

    fn hot_read(&mut self) {
        let Some(src) = self.config_source.clone() else {
            self.reload_pending = false;
            return;
        };
        let mtime = match fs::metadata(&src).and_then(|m| m.modified()) {
            Ok(t) => t,
            Err(_) => {
                if self.config_mtime.is_some() {
                    self.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.config_deleted", src.display()),
                        kind: MsgKind::Err,
                    });
                    self.config_mtime = None;
                }
                return;
            }
        };
        if Some(mtime) == self.config_mtime {
            return;
        }
        match config::load_from_path(&src) {
            Ok(cfg) => {
                self.cfg = cfg;
                self.config_source = Some(src.clone());
                self.note_config_source();
                self.config_mtime = Some(mtime);
                self.reload_pending = false;
                self.sync_engine();
                self.status = Some(StatusMsg {
                    text: tfmt!("zwt.message.hot_reloaded", src.display()),
                    kind: MsgKind::Ok,
                });
            }
            Err(e) => {
                self.reload_pending = true;
                self.status = Some(StatusMsg {
                    text: tfmt!("zwt.message.hot_load_failed", e),
                    kind: MsgKind::Err,
                });
            }
        }
    }

    fn export_config_dialog(&mut self) {
        let default_name = self
            .config_source
            .as_ref()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "zwtcfg.json".to_string());
        let file = rfd::FileDialog::new()
            .set_title(tr("zwt.mainpage.action.export"))
            .set_file_name(default_name.as_str())
            .save_file();
        match file {
            Some(path) => match config::save_to_path(&self.cfg, &path) {
                Ok(()) => {
                    self.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.exported_to", path.display()),
                        kind: MsgKind::Ok,
                    })
                }
                Err(e) => {
                    self.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.export_failed", e),
                        kind: MsgKind::Err,
                    })
                }
            },
            None => {
                self.status = Some(StatusMsg {
                    text: tr("zwt.message.export_cancelled").into(),
                    kind: MsgKind::Info,
                })
            }
        }
    }

    fn load_config_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title(tr("zwt.mainpage.action.load"))
            .pick_file();
        match file {
            Some(path) => match self.apply_config_path(&path) {
                Ok(()) => {
                    self.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.config_loaded", path.display()),
                        kind: MsgKind::Ok,
                    })
                }
                Err(e) => {
                    self.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.load_failed", e),
                        kind: MsgKind::Err,
                    })
                }
            },
            None => {
                self.status = Some(StatusMsg {
                    text: tr("zwt.message.load_cancelled").into(),
                    kind: MsgKind::Info,
                })
            }
        }
    }

    fn apply_config_path(&mut self, path: &Path) -> Result<(), String> {
        let cfg = config::load_from_path(path)?;
        self.cfg = cfg;
        self.config_source = Some(path.to_path_buf());
        self.note_config_source();
        self.touch_config_mtime();
        self.sync_engine();
        self.save_session();
        Ok(())
    }

    fn load_router_path(&mut self, path: &Path) -> Result<(), String> {
        let text =
            fs::read_to_string(path).map_err(|e| tfmt!("zwt.message.preset_read_failed", e))?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
        let items = router::parse_router_yaml(&text)
            .map_err(|e| tfmt!("zwt.message.preset_parse_failed", e))?;
        let mut entries: Vec<RouterEntry> = Vec::with_capacity(items.len());
        let mut invalid: Vec<(usize, String)> = Vec::new();
        for item in items {
            let p = router::resolve_config_path(path, &item.name);
            let error = validate_router_entry(&p);
            let valid = error.is_empty();
            if !valid {
                invalid.push((
                    item.line,
                    format!("{} {}: {}", router::INVALID_MARK, item.name, error),
                ));
            }
            entries.push(RouterEntry {
                path: p,
                valid,
                error,
            });
        }
        if !invalid.is_empty() {
            let rewritten = router::rewrite_with_markers(&text, &invalid);
            fs::write(path, rewritten)
                .map_err(|e| tfmt!("zwt.message.preset_marker_write_failed", e))?;
        }
        self.router_files = entries;
        self.router_path = Some(path.to_path_buf());
        if let Some(first_valid) = self.router_files.iter().position(|e| e.valid) {
            self.router_index = first_valid;
            let p = self.router_files[first_valid].path.clone();
            if let Err(e) = self.apply_config_path(&p) {
                self.status = Some(StatusMsg {
                    text: tfmt!("zwt.message.preset_partial_load", first_valid + 1, e),
                    kind: MsgKind::Err,
                });
            }
        }
        self.save_session();
        Ok(())
    }

    fn load_router_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .set_title(tr("zwt.dialog.load_preset"))
            .set_file_name("zwtcfg_router.yaml")
            .pick_file();
        let Some(path) = file else {
            self.status = Some(StatusMsg {
                text: tr("zwt.message.preset_load_cancelled").into(),
                kind: MsgKind::Info,
            });
            return;
        };
        match self.load_router_path(&path) {
            Ok(()) => {
                let n_total = self.router_files.len();
                let n_invalid = self.router_files.iter().filter(|e| !e.valid).count();
                self.status = Some(StatusMsg {
                    text: tfmt!(
                        "zwt.message.preset_loaded",
                        path.display(),
                        n_total,
                        n_invalid
                    ),
                    kind: if n_invalid == 0 {
                        MsgKind::Ok
                    } else {
                        MsgKind::Info
                    },
                });
            }
            Err(e) => {
                self.status = Some(StatusMsg {
                    text: tfmt!("zwt.message.preset_load_failed", e),
                    kind: MsgKind::Err,
                });
            }
        }
    }

    fn router_next(&mut self) {
        if self.router_files.is_empty() {
            self.status = Some(StatusMsg {
                text: tr("zwt.message.no_preset_loaded").into(),
                kind: MsgKind::Err,
            });
            return;
        }
        let n = self.router_files.len();
        let mut attempts = 0;
        let mut idx = self.router_index;
        while attempts < n {
            idx = (idx + 1) % n;
            attempts += 1;
            let path = self.router_files[idx].path.clone();
            match config::load_from_path(&path) {
                Ok(cfg) => {
                    self.router_files[idx].valid = true;
                    self.router_files[idx].error = String::new();
                    self.router_index = idx;
                    self.cfg = cfg;
                    self.config_source = Some(path.clone());
                    self.note_config_source();
                    self.touch_config_mtime();
                    self.sync_engine();
                    self.save_session();
                    self.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.quick_switch", idx + 1, n, path.display()),
                        kind: MsgKind::Ok,
                    });
                    return;
                }
                Err(e) => {
                    self.router_files[idx].valid = false;
                    self.router_files[idx].error = e;
                }
            }
        }
        self.status = Some(StatusMsg {
            text: tr("zwt.message.quick_switch_failed").into(),
            kind: MsgKind::Err,
        });
    }

    pub(super) fn release_block(&self) {
        self.engine.stop();
        let _ = self.block_tx.send(false);
        engine::release_block_button_now();
        self.engine.set_paused(false);
    }

    fn set_binding(&mut self, field: usize, name: String) {
        set_binding_value(&mut self.cfg, field, name);
    }

    fn numeric_value(&self, field: usize) -> u64 {
        match field {
            F_QUICK_EQUIP => self.cfg.quick_attack_equip_ms,
            F_QUICK_RECOVER => self.cfg.quick_attack_recover_ms,
            F_SWITCH => self.cfg.weapon_switch_interval_ms,
            F_SWITCH_OFF => self.cfg.weapon_switch_interval_offset_ms,
            F_SHOOT => self.cfg.shoot_interval_ms,
            F_SHOOT_OFF => self.cfg.shoot_interval_offset_ms,
            _ => 0,
        }
    }

    fn set_numeric(&mut self, field: usize, v: u64) {
        match field {
            F_QUICK_EQUIP => self.cfg.quick_attack_equip_ms = v,
            F_QUICK_RECOVER => self.cfg.quick_attack_recover_ms = v,
            F_SWITCH => self.cfg.weapon_switch_interval_ms = v,
            F_SWITCH_OFF => self.cfg.weapon_switch_interval_offset_ms = v,
            F_SHOOT => self.cfg.shoot_interval_ms = v,
            F_SHOOT_OFF => self.cfg.shoot_interval_offset_ms = v,
            _ => {}
        }
    }

    fn field(&self, fi: usize) -> (&'static str, String, FieldKind) {
        match fi {
            F_WEAPON1 => (
                tr("zwt.mainpage.keybind.slot1"),
                self.cfg.weapon_slot1.clone(),
                FieldKind::Binding,
            ),
            F_WEAPON2 => (
                tr("zwt.mainpage.keybind.slot2"),
                self.cfg.weapon_slot2.clone(),
                FieldKind::Binding,
            ),
            F_WEAPON3 => (
                tr("zwt.mainpage.keybind.slot3"),
                self.cfg.weapon_slot3.clone(),
                FieldKind::Binding,
            ),
            F_EXEC_KEY => (
                tr("zwt.mainpage.keybind.execution"),
                self.cfg.execution_hotkey.clone(),
                FieldKind::Binding,
            ),
            F_ROUTER => (
                tr("zwt.mainpage.keybind.quick_switch"),
                self.cfg.router_hotkey.clone(),
                FieldKind::Binding,
            ),
            F_BLOCK_KEY => (
                tr("zwt.mainpage.keybind.block"),
                self.cfg.block_hotkey.clone(),
                FieldKind::Binding,
            ),
            F_INVENTORY => (
                tr("zwt.mainpage.keybind.inventory"),
                self.cfg.inventory_hotkey.clone(),
                FieldKind::Binding,
            ),
            F_QUICK_KEY => (
                tr("zwt.mainpage.keybind.quick_attack"),
                self.cfg.quick_attack_hotkey.clone(),
                FieldKind::Binding,
            ),
            F_BLOCK_MODE => (
                tr("zwt.mainpage.setting.block_mode"),
                if self.cfg.block_mode == ExecutionMode::Hold {
                    tr("zwt.common.hold").to_string()
                } else {
                    tr("zwt.common.toggle").to_string()
                },
                FieldKind::Toggle,
            ),
            F_QUICK_EQUIP => (
                tr("zwt.mainpage.setting.quick_equip"),
                self.cfg.quick_attack_equip_ms.to_string(),
                FieldKind::Number,
            ),
            F_QUICK_RECOVER => (
                tr("zwt.mainpage.setting.quick_recover"),
                self.cfg.quick_attack_recover_ms.to_string(),
                FieldKind::Number,
            ),
            F_ORDER => (
                tr("zwt.mainpage.setting.execution_set"),
                self.cfg.execution_order.clone(),
                FieldKind::Order,
            ),
            F_MODE => (
                tr("zwt.mainpage.setting.execution_mode"),
                if self.cfg.execution_mode == ExecutionMode::Hold {
                    tr("zwt.common.hold").to_string()
                } else {
                    tr("zwt.common.toggle").to_string()
                },
                FieldKind::Toggle,
            ),
            F_RANDOM => (
                tr("zwt.mainpage.setting.random_order"),
                if self.cfg.random_execution {
                    tr("zwt.common.on").to_string()
                } else {
                    tr("zwt.common.off").to_string()
                },
                FieldKind::Toggle,
            ),
            F_SWITCH => (
                tr("zwt.mainpage.setting.switch_interval"),
                self.cfg.weapon_switch_interval_ms.to_string(),
                FieldKind::Number,
            ),
            F_SWITCH_OFF => (
                tr("zwt.mainpage.setting.switch_jitter"),
                self.cfg.weapon_switch_interval_offset_ms.to_string(),
                FieldKind::Number,
            ),
            F_SHOOT => (
                tr("zwt.mainpage.setting.shoot_interval"),
                self.cfg.shoot_interval_ms.to_string(),
                FieldKind::Number,
            ),
            F_SHOOT_OFF => (
                tr("zwt.mainpage.setting.shoot_jitter"),
                self.cfg.shoot_interval_offset_ms.to_string(),
                FieldKind::Number,
            ),
            A_EXPORT => (
                tr("zwt.mainpage.action.export"),
                String::new(),
                FieldKind::Action,
            ),
            A_LOAD => (
                tr("zwt.mainpage.action.load"),
                String::new(),
                FieldKind::Action,
            ),
            A_ROUTER => (
                tr("zwt.mainpage.action.preset"),
                String::new(),
                FieldKind::Action,
            ),
            A_WEBSITE => (
                tr("zwt.mainpage.action.website"),
                String::new(),
                FieldKind::Action,
            ),
            A_LANG => (
                tr("zwt.common.switch_language"),
                String::new(),
                FieldKind::Action,
            ),
            _ => unreachable!(),
        }
    }

    pub(super) fn is_active(&self, fi: usize) -> bool {
        match &self.mode {
            Mode::Normal => self.focus == fi,
            Mode::Capture { field } => *field == fi,
            Mode::Edit { field, .. } => *field == fi,
            Mode::OrderEdit { field, .. } => *field == fi,
        }
    }

    fn is_capture(&self, fi: usize) -> bool {
        matches!(&self.mode, Mode::Capture { field } if *field == fi)
    }

    pub(super) fn field_span(&self, fi: usize) -> Span<'static> {
        let active = self.is_active(fi);
        let (label, mut value, kind) = self.field(fi);

        let style = if active {
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };

        let text = match kind {
            FieldKind::Binding => {
                if self.is_capture(fi) {
                    value = tr("zwt.mainpage.prompt.capture_binding").to_string();
                } else if value.is_empty() {
                    value = tr("zwt.common.unbound").to_string();
                }
                format!("{label}: {value}")
            }
            FieldKind::Number => {
                if let Mode::Edit { field, buf } = &self.mode
                    && *field == fi
                {
                    value = format!("{buf}▌");
                }
                if is_offset_field(fi) {
                    value = format!("±{value}");
                }
                format!("{label}: {value}")
            }
            FieldKind::Order => {
                if let Mode::OrderEdit { field, buf } = &self.mode
                    && *field == fi
                {
                    value = format!("{buf}▌");
                }
                format!("{label}: {value}")
            }
            FieldKind::Toggle => format!("{label}: {value}"),
            FieldKind::Action => format!("[ {label} ]"),
        };
        Span::styled(text, style)
    }
}

fn is_offset_field(fi: usize) -> bool {
    matches!(fi, F_SWITCH_OFF | F_SHOOT_OFF)
}

fn set_binding_value(cfg: &mut Config, field: usize, name: String) {
    match field {
        F_WEAPON1 => cfg.weapon_slot1 = name,
        F_WEAPON2 => cfg.weapon_slot2 = name,
        F_WEAPON3 => cfg.weapon_slot3 = name,
        F_EXEC_KEY => cfg.execution_hotkey = name,
        F_ROUTER => cfg.router_hotkey = name,
        F_BLOCK_KEY => cfg.block_hotkey = name,
        F_INVENTORY => cfg.inventory_hotkey = name,
        F_QUICK_KEY => cfg.quick_attack_hotkey = name,
        _ => {}
    }
}

fn validate_router_entry(path: &Path) -> String {
    if !path.exists() {
        return tr("zwt.common.file_missing").into();
    }
    match config::load_from_path(path) {
        Ok(_) => String::new(),
        Err(e) => e,
    }
}

fn open_website() -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};

    let operation: Vec<u16> = OsStr::new("open")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let url: Vec<u16> = OsStr::new(WEBSITE_URL)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let result = unsafe {
        winapi::um::shellapi::ShellExecuteW(
            null_mut(),
            operation.as_ptr(),
            url.as_ptr(),
            null(),
            null(),
            1,
        )
    };
    let code = result as isize;
    if code <= 32 {
        Err(format!("ShellExecuteW error code {code}"))
    } else {
        Ok(())
    }
}

fn is_valid_order(s: &str) -> bool {
    if s.is_empty() || s.len() > 3 {
        return false;
    }
    let mut seen = [false; 3];
    for c in s.bytes() {
        let idx = match c {
            b'A' => 0,
            b'B' => 1,
            b'C' => 2,
            _ => return false,
        };
        if seen[idx] {
            return false;
        }
        seen[idx] = true;
    }
    true
}

fn write_top_link(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &App,
) -> io::Result<()> {
    let Some(area) = app.top_link.get() else {
        return Ok(());
    };
    let sequence = terminal_hyperlink(TOP_BAR_URL);
    execute!(
        terminal.backend_mut(),
        MoveTo(area.x, area.y),
        SetForegroundColor(CrosstermColor::DarkGrey),
        Print(sequence),
        ResetColor,
    )
}

fn terminal_hyperlink(url: &str) -> String {
    format!("\x1b]8;;{url}\x1b\\{url}\x1b]8;;\x1b\\")
}

pub(super) fn run(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    let mut last_reload_retry = std::time::Instant::now();
    loop {
        app.interacting
            .store(app.mode != Mode::Normal, Ordering::Relaxed);

        terminal.draw(|f| ui(f, app))?;
        write_top_link(terminal, app)?;
        if event::poll(Duration::from_millis(30))? {
            let ev = event::read()?;
            let dlg = app.handle_event(ev);
            app.interacting
                .store(app.mode != Mode::Normal, Ordering::Relaxed);
            if let Some(dk) = dlg {
                app.interacting.store(true, Ordering::Relaxed);
                match dk {
                    DialogKind::Export => app.export_config_dialog(),
                    DialogKind::Load => app.load_config_dialog(),
                    DialogKind::Router => app.load_router_dialog(),
                }
                app.interacting
                    .store(app.mode != Mode::Normal, Ordering::Relaxed);
            }
        }
        if app.reload_pending && last_reload_retry.elapsed() >= Duration::from_millis(500) {
            last_reload_retry = std::time::Instant::now();
            app.hot_read();
        }
        while let Ok(msg) = app.msg_rx.try_recv() {
            match msg {
                EngineMsg::Toggled(on) => {
                    app.status = Some(StatusMsg {
                        text: if on {
                            tr("zwt.message.execution_started").into()
                        } else {
                            tr("zwt.message.execution_stopped").into()
                        },
                        kind: if on { MsgKind::Ok } else { MsgKind::Info },
                    });
                }
                EngineMsg::StartQueued => {
                    app.status = Some(StatusMsg {
                        text: tr("zwt.message.block_queued").into(),
                        kind: MsgKind::Info,
                    });
                }
                EngineMsg::QuickAttack => {
                    app.status = Some(StatusMsg {
                        text: tr("zwt.message.quick_attack_performed").into(),
                        kind: MsgKind::Info,
                    });
                }
                EngineMsg::RouterNext => {
                    app.router_next();
                }
                EngineMsg::BlockState(on) => {
                    app.status = Some(StatusMsg {
                        text: if on {
                            tr("zwt.message.block_started").into()
                        } else {
                            tr("zwt.message.block_ended").into()
                        },
                        kind: if on { MsgKind::Ok } else { MsgKind::Info },
                    });
                }
                EngineMsg::ListenerFailed(e) => {
                    app.status = Some(StatusMsg {
                        text: tfmt!("zwt.message.listener_failed", e),
                        kind: MsgKind::Err,
                    });
                }
                EngineMsg::ConfigReload => {
                    app.hot_read();
                }
                EngineMsg::CaptureKey(k) => {
                    let target = match &app.mode {
                        Mode::Capture { field } => Some((*field, true)),
                        Mode::OrderEdit { field, .. } => Some((*field, false)),
                        _ => None,
                    };
                    if let Some((field, is_capture)) = target {
                        if is_capture {
                            if k == rdev::Key::Escape {
                                app.mode = Mode::Normal;
                                app.status = None;
                            } else if let Some(name) = keymap::rdev_key_name(k) {
                                app.bind(field, name);
                            }
                        } else {
                            app.order_edit_key(field, k);
                        }
                    }
                }
                EngineMsg::CaptureButton(b) => {
                    app.capture_button(b);
                }
            }
        }
        if app.should_quit {
            app.release_block();
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests/test_ui.rs"]
mod tests;
