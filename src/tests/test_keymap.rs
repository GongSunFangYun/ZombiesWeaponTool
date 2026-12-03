use super::*;

#[test]
fn all_five_mouse_buttons_round_trip() {
    for (name, b) in [
        ("MB1", Button::Left),
        ("MB2", Button::Right),
        ("MB3", Button::Middle),
        ("MB4", Button::Unknown(1)),
        ("MB5", Button::Unknown(2)),
    ] {
        assert_eq!(binding_to_button(name), Some(b), "{name}");
        assert_eq!(rdev_button_name(b).as_deref(), Some(name));
        assert!(is_valid_binding(name));
    }
    assert_eq!(
        binding_to_button("mb3"),
        Some(Button::Middle),
        "case-insensitive"
    );
    assert_eq!(binding_to_button("MB6"), None);
}

#[test]
fn mouse_aliases_normalize_to_canonical_names() {
    for (alias, canon) in [
        ("Middle", "MB3"),
        (" mmb ", "MB3"),
        ("Mouse4", "MB4"),
        ("XButton1", "MB4"),
        ("xbutton2", "MB5"),
        ("Mouse5", "MB5"),
        ("LMB", "MB1"),
        ("rmb", "MB2"),
    ] {
        assert_eq!(normalize_binding(alias), canon, "{alias}");
        assert!(binding_to_button(alias).is_some(), "{alias}");
    }
    assert_eq!(normalize_binding(" ctrl + 1 "), "CTRL+1");
    assert_eq!(normalize_binding("lalt"), "LALT");
    assert_eq!(normalize_binding("back"), "BACK");
}

#[test]
fn failed_release_is_parked_and_retried() {
    let et = EventType::KeyRelease(Key::Num2);
    PENDING_RELEASE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clear();
    if simulate_press(&et) {
        return;
    }
    assert!(!release_reliably(&et));
    assert!(!release_reliably(&et));
    assert_eq!(
        PENDING_RELEASE.lock().unwrap().len(),
        1,
        "parked exactly once"
    );
    assert_eq!(release_stuck(), 1, "still undeliverable, still parked");
    assert_eq!(PENDING_RELEASE.lock().unwrap().len(), 1);
    PENDING_RELEASE.lock().unwrap().clear();
    assert_eq!(release_stuck(), 0, "nothing pending: no-op");
}

#[test]
fn main_key_parses_digits_letters_fkeys() {
    assert_eq!(main_key("2"), Some(Key::Num2));
    assert_eq!(main_key("3"), Some(Key::Num3));
    assert_eq!(main_key("A"), Some(Key::KeyA));
    assert_eq!(main_key("Z"), Some(Key::KeyZ));
    assert_eq!(main_key("F5"), Some(Key::F5));
    assert_eq!(main_key("F12"), Some(Key::F12));
}

#[test]
fn main_key_parses_named_keys() {
    assert_eq!(main_key("LALT"), Some(Key::Alt));
    assert_eq!(main_key("RALT"), Some(Key::AltGr));
    assert_eq!(main_key("TAB"), Some(Key::Tab));
    assert_eq!(main_key("ENTER"), Some(Key::Return));
    assert_eq!(main_key("ARROW_LEFT"), Some(Key::LeftArrow));
    assert_eq!(main_key("SPACE"), Some(Key::Space));
}

#[test]
fn binding_main_key_strips_combo_prefix() {
    assert_eq!(binding_main_key("LALT"), Some(Key::Alt));
    assert_eq!(binding_main_key("CTRL+1"), Some(Key::Num1));
    assert_eq!(binding_main_key("ALT+F5"), Some(Key::F5));
}

#[test]
fn mouse_buttons() {
    assert_eq!(binding_to_button("MB1"), Some(Button::Left));
    assert_eq!(binding_to_button("MB2"), Some(Button::Right));
    assert_eq!(binding_to_button("MB3"), Some(Button::Middle));
    assert_eq!(binding_to_button("MB4"), Some(Button::Unknown(1)));
    assert_eq!(binding_to_button("MB5"), Some(Button::Unknown(2)));
    assert_eq!(rdev_button_name(Button::Unknown(1)).as_deref(), Some("MB4"));
    assert_eq!(rdev_button_name(Button::Unknown(2)).as_deref(), Some("MB5"));
    assert_eq!(rdev_button_name(Button::Left).as_deref(), Some("MB1"));
    assert_eq!(rdev_button_name(Button::Unknown(9)), None);
    assert_eq!(binding_to_button("2"), None);
}

#[test]
fn chord_parses() {
    let (mods, main) = parse_chord("CTRL+1").unwrap();
    assert_eq!(mods, vec![Key::ControlLeft]);
    assert_eq!(main, Key::Num1);
}

#[test]
fn rdev_key_name_maps_back() {
    assert_eq!(rdev_key_name(Key::Num2).as_deref(), Some("2"));
    assert_eq!(rdev_key_name(Key::KeyA).as_deref(), Some("A"));
    assert_eq!(rdev_key_name(Key::F5).as_deref(), Some("F5"));
    assert_eq!(rdev_key_name(Key::Alt).as_deref(), Some("LALT"));
    assert_eq!(rdev_key_name(Key::AltGr).as_deref(), Some("RALT"));
    assert_eq!(rdev_key_name(Key::Escape), None);
}

#[test]
fn tap_binding_invalid_name_returns_false() {
    let result = tap_binding("INVALID_KEY_NAME_XYZ");
    assert!(!result);
}

#[test]
fn tap_binding_empty_returns_false() {
    let result = tap_binding("");
    assert!(!result);
}

#[test]
fn bare_modifier_names_are_valid_keys() {
    assert!(parse_chord("ALT").is_some());
    assert_eq!(parse_chord("CTRL").unwrap().1, Key::ControlLeft);
    assert_eq!(main_key("LSHIFT"), Some(Key::ShiftLeft));
    assert_eq!(rdev_key_name(Key::ShiftLeft).as_deref(), Some("LSHIFT"));
    assert_eq!(binding_main_key("CTRL+SHIFT+F5"), Some(Key::F5));
}

#[test]
fn bindings_are_case_and_space_insensitive() {
    assert_eq!(normalize_binding(" ctrl + 1 "), "CTRL+1");
    assert_eq!(binding_to_button("mb4"), Some(Button::Unknown(1)));
    assert!(is_valid_binding("mb5"));
    assert!(is_valid_binding("lalt"));
    assert!(is_valid_binding("ctrl+1"));
    assert!(!is_valid_binding("LALTT"));
    assert!(!is_valid_binding(""));
    assert!(!is_valid_binding("1+CTRL"));
}
