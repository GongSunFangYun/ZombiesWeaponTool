use super::*;

fn snap(p: &str, t: Option<u64>) -> Option<(PathBuf, Option<SystemTime>)> {
    Some((
        PathBuf::from(p),
        t.map(|s| SystemTime::UNIX_EPOCH + Duration::from_secs(s)),
    ))
}

#[test]
fn first_path_resets_without_notify() {
    let (s, n) = decide(
        &None,
        Some(PathBuf::from("a.json")),
        Some(SystemTime::UNIX_EPOCH),
    );
    assert_eq!(s, snap("a.json", Some(0)));
    assert!(!n);
}

#[test]
fn no_path_clears_snapshot() {
    let (s, n) = decide(&snap("a.json", Some(1)), None, None);
    assert_eq!(s, None);
    assert!(!n);
}

#[test]
fn same_path_unchanged_no_notify() {
    let (s, n) = decide(
        &snap("a.json", Some(1)),
        Some(PathBuf::from("a.json")),
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1)),
    );
    assert_eq!(s, snap("a.json", Some(1)));
    assert!(!n);
}

#[test]
fn same_path_changed_notifies() {
    let (s, n) = decide(
        &snap("a.json", Some(1)),
        Some(PathBuf::from("a.json")),
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(2)),
    );
    assert_eq!(s, snap("a.json", Some(2)));
    assert!(n);
}

#[test]
fn path_switched_resets_without_notify() {
    let (s, n) = decide(
        &snap("a.json", Some(1)),
        Some(PathBuf::from("b.json")),
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1)),
    );
    assert_eq!(s, snap("b.json", Some(1)));
    assert!(!n);
}

#[test]
fn file_deleted_notifies() {
    let (s, n) = decide(
        &snap("a.json", Some(1)),
        Some(PathBuf::from("a.json")),
        None,
    );
    assert_eq!(s, snap("a.json", None));
    assert!(n);
}

#[test]
fn watcher_thread_notifies_on_file_change() {
    use std::sync::mpsc;
    use std::thread;

    let dir = std::env::temp_dir().join("zwt_watcher_test");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("cfg.json");
    std::fs::write(&file, r#"{"execution_order":"A"}"#).unwrap();

    let watched: WatchedPath = Arc::new(Mutex::new(Some(file.clone())));
    let (tx, rx) = mpsc::channel();
    let _thread = start_watcher(watched, tx);

    thread::sleep(Duration::from_millis(250));
    std::fs::write(&file, r#"{"execution_order":"AB"}"#).unwrap();

    let got = rx
        .recv_timeout(Duration::from_secs(3))
        .expect("should get ConfigReload");
    assert!(matches!(got, EngineMsg::ConfigReload));

    let _ = std::fs::remove_dir_all(&dir);
}
