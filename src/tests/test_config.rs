use super::*;

#[test]
fn default_config_is_valid() {
    assert!(Config::default().validate().is_ok());
}

#[test]
fn execution_mode_round_trips_and_defaults_to_toggle() {
    let json = serde_json::to_string(&Config::default()).unwrap();
    assert!(
        json.contains("\"execution_mode\":\"toggle\""),
        "got: {json}"
    );
    assert!(json.contains("\"router_hotkey\":\"RALT\""), "got: {json}");

    let c: Config =
        serde_json::from_str("{\"execution_order\":\"AB\",\"execution_mode\":\"hold\"}").unwrap();
    assert_eq!(c.execution_mode, ExecutionMode::Hold);

    let c: Config = serde_json::from_str("{\"execution_order\":\"ABC\"}").unwrap();
    assert_eq!(c.execution_mode, ExecutionMode::Toggle);
    assert_eq!(c.execution_mode, ExecutionMode::default());
}

#[test]
fn block_fields_round_trip_and_default() {
    let json = serde_json::to_string(&Config::default()).unwrap();
    assert!(json.contains("\"block_hotkey\":\"MB4\""), "got: {json}");
    assert!(json.contains("\"inventory_hotkey\":\"1\""), "got: {json}");
    assert!(json.contains("\"block_mode\":\"toggle\""), "got: {json}");

    let c: Config = serde_json::from_str("{\"execution_order\":\"AB\"}").unwrap();
    assert_eq!(c.block_mode, ExecutionMode::Toggle);
    assert_eq!(c.block_hotkey, "MB4");
    assert_eq!(c.inventory_hotkey, "1");
    assert!(c.validate().is_ok());

    let c: Config =
        serde_json::from_str("{\"execution_order\":\"A\",\"block_mode\":\"hold\"}").unwrap();
    assert_eq!(c.block_mode, ExecutionMode::Hold);
}

#[test]
fn quick_attack_fields_round_trip_and_default() {
    let json = serde_json::to_string(&Config::default()).unwrap();
    assert!(
        json.contains("\"quick_attack_hotkey\":\"MB5\""),
        "got: {json}"
    );
    assert!(json.contains("\"quick_attack_recover\":50"), "got: {json}");
    assert!(json.contains("\"quick_attack_equip\":100"), "got: {json}");
    let c: Config =
        serde_json::from_str("{\"execution_order\":\"AB\",\"block_hotkey\":\"MB5\"}").unwrap();
    assert_eq!(c.quick_attack_hotkey, "");
    assert_eq!(c.quick_attack_recover_ms, 50);
    assert_eq!(c.quick_attack_equip_ms, 100);
    assert!(c.validate().is_ok());
    let mut c = Config::default();
    c.quick_attack_hotkey.clear();
    c.quick_attack_recover_ms = 0;
    assert!(c.validate().is_ok());
    c.quick_attack_recover_ms = MAX_INTERVAL_MS + 1;
    assert!(c.validate().is_err());
}

#[test]
fn quick_attack_hotkey_accepts_every_mouse_button() {
    for b in ["MB1", "MB2", "MB3", "MB4", "MB5"] {
        let mut c = Config::default();
        c.block_hotkey = "F7".into();
        c.quick_attack_hotkey = b.into();
        assert!(c.validate().is_ok(), "{b} must be allowed for quick attack");
    }
}

#[test]
fn quick_attack_hotkey_conflicts_are_rejected() {
    let mut c = Config::default();
    c.quick_attack_hotkey = c.block_hotkey.clone();
    assert!(c.validate().is_err());
    let mut c = Config::default();
    c.quick_attack_hotkey = c.inventory_hotkey.clone();
    assert!(c.validate().is_err());
    for b in ["MB1", "MB2", "MB3"] {
        let mut c = Config::default();
        c.execution_hotkey = b.into();
        assert!(c.validate().is_ok(), "{b}");
    }
}

#[test]
fn validate_rejects_zero_shoot_interval() {
    let mut c = Config::default();
    c.shoot_interval_ms = 0;
    assert!(c.validate().is_err());
}

#[test]
fn validate_rejects_zero_switch_interval() {
    let mut c = Config::default();
    c.weapon_switch_interval_ms = 0;
    assert!(c.validate().is_err());
}

#[test]
fn validate_rejects_empty_order() {
    let mut c = Config::default();
    c.execution_order = String::new();
    assert!(c.validate().is_err());
}

#[test]
fn validate_rejects_order_too_long() {
    let mut c = Config::default();
    c.execution_order = "ABCA".into();
    assert!(c.validate().is_err());
}

#[test]
fn validate_rejects_invalid_order_char() {
    let mut c = Config::default();
    c.execution_order = "AXB".into();
    let err = c.validate().unwrap_err();
    assert!(err.contains('X'));
}

#[test]
fn validate_rejects_duplicate_order_char() {
    let mut c = Config::default();
    c.execution_order = "AAB".into();
    let err = c.validate().unwrap_err();
    assert!(err.contains('A'));
}

#[test]
fn validate_accepts_all_valid_orders() {
    for order in &["A", "B", "C", "AB", "AC", "BC", "ABC", "BAC", "CBA"] {
        let mut c = Config::default();
        c.execution_order = order.to_string();
        assert!(c.validate().is_ok(), "order {:?} should be valid", order);
    }
}

#[test]
fn validate_rejects_unrecognized_binding() {
    let mut c = Config::default();
    c.execution_hotkey = "LALTT".into();
    assert!(c.validate().unwrap_err().contains("execution_hotkey"));
}

#[test]
fn validate_rejects_duplicate_triggers_and_self_trigger() {
    let mut c = Config::default();
    c.router_hotkey = c.execution_hotkey.clone();
    assert!(c.validate().is_err());

    let mut c = Config::default();
    c.inventory_hotkey = c.block_hotkey.clone();
    assert!(c.validate().is_err());

    let mut c = Config::default();
    c.block_hotkey = "MB2".into();
    assert!(c.validate().is_ok());

    let mut c = Config::default();
    c.inventory_hotkey = c.weapon_slot1.clone();
    assert!(c.validate().is_ok());
}

#[test]
fn validate_rejects_huge_intervals() {
    let mut c = Config::default();
    c.shoot_interval_ms = u64::MAX;
    assert!(c.validate().is_err());
}

#[test]
fn load_normalizes_bindings_and_strips_bom() {
    let dir = std::env::temp_dir().join("zwt_cfg_bom_test");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("c.json");
    std::fs::write(
        &p,
        "\u{feff}{\"execution_hotkey\":\" lalt \",\"block_hotkey\":\"mb5\"}",
    )
    .unwrap();
    let c = load_from_path(&p).unwrap();
    assert_eq!(c.execution_hotkey, "LALT");
    assert_eq!(c.block_hotkey, "MB5");
    let _ = std::fs::remove_dir_all(&dir);
}
