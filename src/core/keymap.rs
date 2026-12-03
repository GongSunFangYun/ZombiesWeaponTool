use rdev::{Button, EventType, Key};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

const TAP_DELAY: Duration = Duration::from_millis(8);

const NUM_KEYS: [Key; 10] = [
    Key::Num0,
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
];

const LETTER_KEYS: [Key; 26] = [
    Key::KeyA,
    Key::KeyB,
    Key::KeyC,
    Key::KeyD,
    Key::KeyE,
    Key::KeyF,
    Key::KeyG,
    Key::KeyH,
    Key::KeyI,
    Key::KeyJ,
    Key::KeyK,
    Key::KeyL,
    Key::KeyM,
    Key::KeyN,
    Key::KeyO,
    Key::KeyP,
    Key::KeyQ,
    Key::KeyR,
    Key::KeyS,
    Key::KeyT,
    Key::KeyU,
    Key::KeyV,
    Key::KeyW,
    Key::KeyX,
    Key::KeyY,
    Key::KeyZ,
];

const F_KEYS: [Key; 12] = [
    Key::F1,
    Key::F2,
    Key::F3,
    Key::F4,
    Key::F5,
    Key::F6,
    Key::F7,
    Key::F8,
    Key::F9,
    Key::F10,
    Key::F11,
    Key::F12,
];

fn main_key(name: &str) -> Option<Key> {
    let n = name.to_ascii_uppercase();
    if n.len() == 1 {
        let b = n.as_bytes()[0];
        match b {
            b'0'..=b'9' => return Some(NUM_KEYS[(b - b'0') as usize]),
            b'A'..=b'Z' => return Some(LETTER_KEYS[(b - b'A') as usize]),
            _ => {}
        }
    }
    if let Some(f) = n.strip_prefix('F').and_then(|s| s.parse::<usize>().ok())
        && (1..=12).contains(&f)
    {
        return Some(F_KEYS[f - 1]);
    }
    match n.as_str() {
        "LALT" | "ALT" => Some(Key::Alt),
        "RALT" | "ALTGR" => Some(Key::AltGr),
        "LSHIFT" | "SHIFT" => Some(Key::ShiftLeft),
        "RSHIFT" => Some(Key::ShiftRight),
        "LCTRL" | "CTRL" => Some(Key::ControlLeft),
        "RCTRL" => Some(Key::ControlRight),
        "LWIN" | "WIN" => Some(Key::MetaLeft),
        "RWIN" => Some(Key::MetaRight),
        "TAB" => Some(Key::Tab),
        "SPACE" => Some(Key::Space),
        "ENTER" => Some(Key::Return),
        "BACKSPACE" => Some(Key::Backspace),
        "DEL" | "DELETE" => Some(Key::Delete),
        "INSERT" => Some(Key::Insert),
        "HOME" => Some(Key::Home),
        "END" => Some(Key::End),
        "PAGEUP" => Some(Key::PageUp),
        "PAGEDOWN" => Some(Key::PageDown),
        "ARROW_LEFT" => Some(Key::LeftArrow),
        "ARROW_RIGHT" => Some(Key::RightArrow),
        "ARROW_UP" => Some(Key::UpArrow),
        "ARROW_DOWN" => Some(Key::DownArrow),
        "CAPSLOCK" => Some(Key::CapsLock),
        "SCROLLLOCK" => Some(Key::ScrollLock),
        "NUMLOCK" => Some(Key::NumLock),
        "PRINTSCREEN" => Some(Key::PrintScreen),
        "PAUSE" => Some(Key::Pause),
        "PERIOD" => Some(Key::Dot),
        "COMMA" => Some(Key::Comma),
        "SLASH" => Some(Key::Slash),
        "BACKSLASH" => Some(Key::BackSlash),
        "MINUS" => Some(Key::Minus),
        "EQUALS" => Some(Key::Equal),
        "LBRACKET" => Some(Key::LeftBracket),
        "RBRACKET" => Some(Key::RightBracket),
        "SEMICOLON" => Some(Key::SemiColon),
        "APOSTROPHE" => Some(Key::Quote),
        "GRAVE" => Some(Key::BackQuote),
        _ => None,
    }
}

pub fn binding_main_key(name: &str) -> Option<Key> {
    name.split('+')
        .next_back()
        .map(str::trim)
        .and_then(main_key)
}

pub fn normalize_binding(name: &str) -> String {
    let n = name
        .split('+')
        .map(|p| p.trim().to_ascii_uppercase())
        .collect::<Vec<_>>()
        .join("+");
    mouse_alias(&n).map(str::to_string).unwrap_or(n)
}

fn mouse_alias(upper: &str) -> Option<&'static str> {
    Some(match upper {
        "MB1" | "LMB" | "MOUSE1" | "LEFTCLICK" => "MB1",
        "MB2" | "RMB" | "MOUSE2" | "RIGHTCLICK" => "MB2",
        "MB3" | "MMB" | "MOUSE3" | "MIDDLE" | "MIDDLECLICK" => "MB3",
        "MB4" | "MOUSE4" | "XBUTTON1" | "XBUTTON_1" => "MB4",
        "MB5" | "MOUSE5" | "XBUTTON2" | "XBUTTON_2" => "MB5",
        _ => return None,
    })
}

pub fn is_valid_binding(name: &str) -> bool {
    binding_to_button(name).is_some() || parse_chord(name).is_some()
}

pub fn rdev_key_name(k: Key) -> Option<String> {
    use rdev::Key as K;
    let s = match k {
        K::Num0 => "0",
        K::Num1 => "1",
        K::Num2 => "2",
        K::Num3 => "3",
        K::Num4 => "4",
        K::Num5 => "5",
        K::Num6 => "6",
        K::Num7 => "7",
        K::Num8 => "8",
        K::Num9 => "9",
        K::KeyA => "A",
        K::KeyB => "B",
        K::KeyC => "C",
        K::KeyD => "D",
        K::KeyE => "E",
        K::KeyF => "F",
        K::KeyG => "G",
        K::KeyH => "H",
        K::KeyI => "I",
        K::KeyJ => "J",
        K::KeyK => "K",
        K::KeyL => "L",
        K::KeyM => "M",
        K::KeyN => "N",
        K::KeyO => "O",
        K::KeyP => "P",
        K::KeyQ => "Q",
        K::KeyR => "R",
        K::KeyS => "S",
        K::KeyT => "T",
        K::KeyU => "U",
        K::KeyV => "V",
        K::KeyW => "W",
        K::KeyX => "X",
        K::KeyY => "Y",
        K::KeyZ => "Z",
        K::F1 => "F1",
        K::F2 => "F2",
        K::F3 => "F3",
        K::F4 => "F4",
        K::F5 => "F5",
        K::F6 => "F6",
        K::F7 => "F7",
        K::F8 => "F8",
        K::F9 => "F9",
        K::F10 => "F10",
        K::F11 => "F11",
        K::F12 => "F12",
        K::Alt => "LALT",
        K::AltGr => "RALT",
        K::ShiftLeft => "LSHIFT",
        K::ShiftRight => "RSHIFT",
        K::ControlLeft => "LCTRL",
        K::ControlRight => "RCTRL",
        K::MetaLeft => "LWIN",
        K::MetaRight => "RWIN",
        K::Tab => "TAB",
        K::Space => "SPACE",
        K::Return => "ENTER",
        K::Backspace => "BACKSPACE",
        K::Delete => "DEL",
        K::Insert => "INSERT",
        K::Home => "HOME",
        K::End => "END",
        K::PageUp => "PAGEUP",
        K::PageDown => "PAGEDOWN",
        K::LeftArrow => "ARROW_LEFT",
        K::RightArrow => "ARROW_RIGHT",
        K::UpArrow => "ARROW_UP",
        K::DownArrow => "ARROW_DOWN",
        K::CapsLock => "CAPSLOCK",
        K::ScrollLock => "SCROLLLOCK",
        K::NumLock => "NUMLOCK",
        K::PrintScreen => "PRINTSCREEN",
        K::Pause => "PAUSE",
        K::Dot => "PERIOD",
        K::Comma => "COMMA",
        K::Slash => "SLASH",
        K::BackSlash => "BACKSLASH",
        K::Minus => "MINUS",
        K::Equal => "EQUALS",
        K::LeftBracket => "LBRACKET",
        K::RightBracket => "RBRACKET",
        K::SemiColon => "SEMICOLON",
        K::Quote => "APOSTROPHE",
        K::BackQuote => "GRAVE",
        _ => return None,
    };
    Some(s.to_string())
}

fn modifier_key(name: &str) -> Option<Key> {
    match name {
        "CTRL" => Some(Key::ControlLeft),
        "ALT" => Some(Key::Alt),
        "SHIFT" => Some(Key::ShiftLeft),
        "WIN" => Some(Key::MetaLeft),
        _ => None,
    }
}

fn parse_chord(name: &str) -> Option<(Vec<Key>, Key)> {
    let up = name.trim().to_ascii_uppercase();
    let parts: Vec<&str> = up.split('+').map(str::trim).collect();
    let (main_part, mod_parts) = parts.split_last()?;
    let main = main_key(main_part)?;
    let mut mods = Vec::with_capacity(mod_parts.len());
    for p in mod_parts {
        mods.push(modifier_key(p)?);
    }
    Some((mods, main))
}

pub fn binding_to_button(name: &str) -> Option<Button> {
    let up = name.trim().to_ascii_uppercase();
    match mouse_alias(&up)? {
        "MB1" => Some(Button::Left),
        "MB2" => Some(Button::Right),
        "MB3" => Some(Button::Middle),
        "MB4" => Some(Button::Unknown(1)),
        "MB5" => Some(Button::Unknown(2)),
        _ => None,
    }
}

pub fn rdev_button_name(b: Button) -> Option<String> {
    let s = match b {
        Button::Left => "MB1",
        Button::Right => "MB2",
        Button::Middle => "MB3",
        Button::Unknown(1) => "MB4",
        Button::Unknown(2) => "MB5",
        Button::Unknown(_) => return None,
    };
    Some(s.to_string())
}

static PENDING_RELEASE: Mutex<Vec<EventType>> = Mutex::new(Vec::new());

const RELEASE_ATTEMPTS: u32 = 5;

fn release_reliably(et: &EventType) -> bool {
    for attempt in 0..RELEASE_ATTEMPTS {
        if attempt > 0 {
            thread::sleep(Duration::from_millis(2 << attempt.min(3)));
        }
        if simulate_press(et) {
            return true;
        }
    }
    let mut p = PENDING_RELEASE.lock().unwrap_or_else(|e| e.into_inner());
    if !p.contains(et) {
        p.push(*et);
    }
    false
}

pub fn release_stuck() -> usize {
    let list: Vec<EventType> = {
        let mut p = PENDING_RELEASE.lock().unwrap_or_else(|e| e.into_inner());
        if p.is_empty() {
            return 0;
        }
        std::mem::take(&mut *p)
    };
    let mut still = 0;
    for et in list {
        if !release_reliably(&et) {
            still += 1;
        }
    }
    still
}

fn simulate_press(et: &EventType) -> bool {
    match rdev::simulate(et) {
        Ok(()) => true,
        Err(_e) => {
            #[cfg(debug_assertions)]
            eprintln!("[keymap] simulate failed: {:?} — {:?}", et, _e);
            false
        }
    }
}

pub fn tap_binding(name: &str) -> bool {
    tap_binding_hold(name, TAP_DELAY)
}

pub fn tap_binding_hold(name: &str, hold: Duration) -> bool {
    release_stuck();
    if let Some(btn) = binding_to_button(name) {
        let ok1 = simulate_press(&EventType::ButtonPress(btn));
        thread::sleep(hold);
        let ok2 = release_reliably(&EventType::ButtonRelease(btn));
        return ok1 && ok2;
    }

    let Some((mods, main)) = parse_chord(name) else {
        return false;
    };

    let mut pressed_mods: Vec<Key> = Vec::with_capacity(mods.len());
    for m in &mods {
        if simulate_press(&EventType::KeyPress(*m)) {
            pressed_mods.push(*m);
        } else {
            for pm in pressed_mods.iter().rev() {
                release_reliably(&EventType::KeyRelease(*pm));
            }
            return false;
        }
    }

    let main_ok = simulate_press(&EventType::KeyPress(main));
    thread::sleep(hold);
    let main_released = release_reliably(&EventType::KeyRelease(main));

    for m in pressed_mods.iter().rev() {
        release_reliably(&EventType::KeyRelease(*m));
    }

    main_ok && main_released
}
#[cfg(test)]
#[path = "../tests/test_keymap.rs"]
mod tests;
