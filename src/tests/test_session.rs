use super::*;

#[test]
fn round_trip_persists_all_fields() {
    let dir = std::env::temp_dir().join("zwt_session_test");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(".zwt");
    let st = SessionState {
        last_config: Some("D:\\game\\configs\\second.json".into()),
        last_router: Some("D:\\game\\zwtcfg_router.yaml".into()),
        router_index: 2,
        language: Some(Lang::En),
    };
    save_to(&path, &st).unwrap();
    assert_eq!(load_from(&path), Some(st));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_file_returns_none() {
    let path = std::env::temp_dir().join("zwt_missing_test").join(".zwt");
    assert_eq!(load_from(&path), None);
}

#[test]
fn corrupt_file_returns_none() {
    let dir = std::env::temp_dir().join("zwt_corrupt_test");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(".zwt");
    fs::write(&path, "{ not valid json }").unwrap();
    assert_eq!(load_from(&path), None);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn defaults_are_empty_and_safe() {
    let st = SessionState::default();
    assert_eq!(st.last_config, None);
    assert_eq!(st.last_router, None);
    assert_eq!(st.router_index, 0);
}
