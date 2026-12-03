use super::*;
use ratatui::backend::TestBackend;

fn test_app() -> App {
    Lang::test_set(Lang::Zh);
    let shared = Arc::new(Mutex::new(Config::default()));
    let (_tx, msg_rx) = mpsc::channel();
    let (block_tx, _block_rx) = mpsc::channel();
    App {
        cfg: Config::default(),
        shared: shared.clone(),
        engine: Arc::new(Engine::new(shared)),
        blocked: Arc::new(AtomicBool::new(false)),
        block_tx,
        msg_rx,
        interacting: Arc::new(AtomicBool::new(false)),
        config_source: None,
        config_mtime: None,
        watched_path: Arc::new(Mutex::new(None)),
        router_path: None,
        session_path: std::env::temp_dir().join("zwt_test_state"),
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
    }
}

fn entry(name: &str) -> RouterEntry {
    RouterEntry {
        path: PathBuf::from(name),
        valid: true,
        error: String::new(),
    }
}

fn is_cjk(c: char) -> bool {
    let cp = c as u32;
    matches!(
        cp,
        0x1100..=0x115F
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
    )
}

fn buffer_rows(buf: &ratatui::buffer::Buffer) -> Vec<String> {
    let (w, h) = (buf.area.width as usize, buf.area.height as usize);
    (0..h)
        .map(|y| {
            let mut out = String::new();
            let mut skip_next = false;
            for x in 0..w {
                if skip_next {
                    skip_next = false;
                    continue;
                }
                let Some(cell) = buf.cell((x as u16, y as u16)) else {
                    continue;
                };
                let s = cell.symbol();
                if s.is_empty() {
                    continue;
                }
                let ch = s.chars().next().unwrap();
                out.push(ch);
                if is_cjk(ch) {
                    skip_next = true;
                }
            }
            out
        })
        .collect()
}

#[test]
fn renders_full_ui_with_annotations() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let app = test_app();
    terminal.draw(|f| ui(f, &app)).unwrap();

    let rows = buffer_rows(terminal.backend().buffer());
    let text = rows.join("\n");
    assert!(
        text.contains(TOP_BAR_PREFIX) && text.contains(TOP_BAR_URL),
        "open-source repo URL not rendered"
    );
    assert!(!text.contains('▄'), "Creeper not removed");
    assert!(text.contains("武器槽#1绑定"), "config area not rendered");
}

#[test]
fn status_line_shows_config_and_router() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut app = test_app();

    app.config_source = Some(PathBuf::from("zwtcfg.json"));
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(
        text.contains("○ 停止操作 | 配置文件: zwtcfg.json"),
        "single config not shown: {text}"
    );

    app.router_files = vec![
        entry("first.json"),
        entry("second.json"),
        entry("third.json"),
    ];
    app.router_index = 1;
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(text.contains("预设"), "预设标识未显示: {text}");
    assert!(
        text.contains("first.json") && text.contains("second.json") && text.contains("third.json"),
        "预设列表不完整: {text}"
    );
}

#[test]
fn router_field_and_action_render() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut app = test_app();
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(
        text.contains("速切配置绑定: RALT"),
        "quick-switch default not rendered: {text}"
    );
    assert!(
        text.contains("载入预设"),
        "load-router action not rendered: {text}"
    );

    app.cfg.router_hotkey = "G".into();
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(
        text.contains("速切配置绑定: G"),
        "binding not rendered: {text}"
    );
}

#[test]
fn router_invalid_entry_renders_red() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut app = test_app();
    app.router_files = vec![
        entry("ok.json"),
        RouterEntry {
            path: PathBuf::from("bad.json"),
            valid: false,
            error: "文件不存在".into(),
        },
    ];
    app.router_index = 0;
    terminal.draw(|f| ui(f, &app)).unwrap();
    let buf = terminal.backend().buffer();

    let rows = buffer_rows(buf);
    let row = rows
        .iter()
        .position(|r| r.contains("bad.json"))
        .expect("bad.json should appear on the status line");
    let mut text = String::new();
    let mut pos_of_b = None;
    let mut skip_next = false;
    for x in 0..buf.area.width {
        if skip_next {
            skip_next = false;
            continue;
        }
        let Some(cell) = buf.cell((x, row as u16)) else {
            continue;
        };
        let s = cell.symbol();
        if s.is_empty() {
            continue;
        }
        let ch = s.chars().next().unwrap();
        text.push(ch);
        if text.ends_with("bad.json") {
            pos_of_b = Some(x - 7);
        }
        if is_cjk(ch) {
            skip_next = true;
        }
    }
    let x = pos_of_b.expect("bad.json text not located");
    assert_eq!(
        buf.cell((x, row as u16)).unwrap().fg,
        Color::Red,
        "invalid entry should render red"
    );
}

#[test]
fn router_next_skips_invalid_and_cycles() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_router_test");
    fs::create_dir_all(&dir).unwrap();
    let good1 = dir.join("good1.json");
    let bad = dir.join("bad.json");
    let good2 = dir.join("good2.json");
    fs::write(
        &good1,
        r#"{"execution_order":"A","execution_hotkey":"LALT"}"#,
    )
    .unwrap();
    fs::write(
        &good2,
        r#"{"execution_order":"B","execution_hotkey":"LALT"}"#,
    )
    .unwrap();

    let mut app = test_app();
    app.router_files = vec![
        RouterEntry {
            path: good1.clone(),
            valid: true,
            error: String::new(),
        },
        RouterEntry {
            path: bad.clone(),
            valid: false,
            error: "文件不存在".into(),
        },
        RouterEntry {
            path: good2.clone(),
            valid: true,
            error: String::new(),
        },
    ];
    app.router_index = 0;
    app.router_next();
    assert_eq!(app.router_index, 2, "should skip invalid entries");
    assert_eq!(app.cfg.execution_order, "B", "should load #3's config");
    app.router_next();
    assert_eq!(app.router_index, 0, "should cycle back to the first");
    assert_eq!(app.cfg.execution_order, "A", "应加载 #1 的配置");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn hot_read_reloads_external_change() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_hotread_test");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("cfg.json");
    fs::write(
        &path,
        r#"{"execution_order":"A","execution_hotkey":"LALT"}"#,
    )
    .unwrap();

    let mut app = test_app();
    app.config_source = Some(path.clone());
    app.config_mtime = Some(SystemTime::UNIX_EPOCH);
    app.hot_read();
    assert_eq!(
        app.cfg.execution_order, "A",
        "hot-read should load external content"
    );
    assert!(app.config_mtime.is_some(), "should record a new mtime");

    fs::write(
        &path,
        r#"{"execution_order":"B","execution_hotkey":"LALT"}"#,
    )
    .unwrap();
    app.config_mtime = Some(SystemTime::UNIX_EPOCH);
    app.hot_read();
    assert_eq!(
        app.cfg.execution_order, "B",
        "second hot-read should update"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn hot_read_ignores_unchanged_file() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_hotread_unchanged");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("cfg.json");
    fs::write(
        &path,
        r#"{"execution_order":"A","execution_hotkey":"LALT"}"#,
    )
    .unwrap();

    let mut app = test_app();
    app.config_source = Some(path.clone());
    app.config_mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
    app.cfg.execution_order = "C".into();
    app.hot_read();
    assert_eq!(
        app.cfg.execution_order, "C",
        "unchanged mtime should not reload"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn hot_read_keeps_current_on_corrupt() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_hotread_corrupt");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("cfg.json");
    fs::write(&path, r#"{"execution_order":"A"}"#).unwrap();

    let mut app = test_app();
    app.config_source = Some(path.clone());
    app.config_mtime = Some(SystemTime::UNIX_EPOCH);
    app.cfg.execution_order = "ABC".into();
    fs::write(&path, "{not valid json}").unwrap();
    app.hot_read();
    assert_eq!(
        app.cfg.execution_order, "ABC",
        "corrupt file should not overwrite"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn auto_save_writes_to_current_source() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_hotsave_test");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("custom.json");
    fs::write(
        &path,
        r#"{"execution_order":"A","execution_hotkey":"LALT"}"#,
    )
    .unwrap();

    let mut app = test_app();
    app.config_source = Some(path.clone());
    app.cfg.execution_order = "ABC".into();
    app.cfg.execution_hotkey = "F6".into();
    app.auto_save();

    let text = fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("ABC"),
        "save target should be config_source: {text}"
    );
    assert!(
        text.contains("F6"),
        "save target should be config_source: {text}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn execution_mode_renders_without_inline_warning() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut app = test_app();
    app.focus = F_MODE;
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(
        text.contains("执行方式: 切换"),
        "default mode not rendered: {text}"
    );
    assert!(!text.contains("切换执行方式仅需点击热键"), "{text}");

    app.cfg.execution_mode = ExecutionMode::Hold;
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(text.contains("执行方式: 长按"), "hold not rendered: {text}");
    assert!(!text.contains("长按执行方式需要持续按住热键"), "{text}");
}

#[test]
fn banner_art_unified() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let app = test_app();
    terminal.draw(|f| ui(f, &app)).unwrap();
    let rows = buffer_rows(terminal.backend().buffer());
    let art_row = rows[1].trim_start_matches('│');
    assert!(
        art_row.contains("_____") && art_row.contains("_____           _"),
        "banner art line wrong: {:?}",
        art_row
    );
}

#[test]
fn top_bar_records_clickable_url_region() {
    let backend = TestBackend::new(140, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let app = test_app();
    terminal.draw(|f| ui(f, &app)).unwrap();

    let link = app.top_link.get().expect("top bar URL region missing");
    assert_eq!(link.width as usize, TOP_BAR_URL.chars().count());
    let rows = buffer_rows(terminal.backend().buffer());
    assert!(rows[link.y as usize].contains(TOP_BAR_URL));
}

#[test]
fn top_bar_url_uses_osc8_hyperlink_sequence() {
    let sequence = terminal_hyperlink(TOP_BAR_URL);
    assert_eq!(
        sequence,
        format!("\x1b]8;;{TOP_BAR_URL}\x1b\\{TOP_BAR_URL}\x1b]8;;\x1b\\")
    );
}

#[test]
fn load_router_path_loads_and_applies_first_valid() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_load_router_test");
    fs::create_dir_all(&dir).unwrap();
    let cfg1 = dir.join("one.json");
    let cfg2 = dir.join("two.json");
    fs::write(
        &cfg1,
        r#"{"execution_order":"A","execution_hotkey":"LALT"}"#,
    )
    .unwrap();
    fs::write(
        &cfg2,
        r#"{"execution_order":"B","execution_hotkey":"LALT"}"#,
    )
    .unwrap();
    let yaml = dir.join("router.yaml");
    fs::write(&yaml, "config:\n  - one.json\n  - two.json\n").unwrap();

    let mut app = test_app();
    app.session_path = dir.join("state.json");
    app.load_router_path(&yaml).unwrap();

    assert_eq!(app.router_path.as_deref(), Some(yaml.as_path()));
    assert_eq!(app.router_files.len(), 2);
    assert_eq!(
        app.router_index, 0,
        "should highlight the first valid entry"
    );
    assert_eq!(
        app.cfg.execution_order, "A",
        "should auto-load the first valid config"
    );
    assert_eq!(app.config_source.as_deref(), Some(cfg1.as_path()));

    let state = session::load_from(&app.session_path).expect("session should be written");
    assert_eq!(state.last_router.as_deref(), Some(yaml.to_str().unwrap()));
    assert_eq!(state.last_config.as_deref(), Some(cfg1.to_str().unwrap()));
    assert_eq!(state.router_index, 0);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn load_router_path_supports_absolute_and_preset_relative_paths() {
    use std::fs;

    let root = std::env::temp_dir().join("zwt_preset_mixed_paths");
    let _ = fs::remove_dir_all(&root);
    let profiles = root.join("profiles");
    fs::create_dir_all(&profiles).unwrap();

    let absolute = root.join("absolute.json");
    let relative = root.join("main.json");
    fs::write(
        &absolute,
        r#"{"execution_order":"A","execution_hotkey":"LALT"}"#,
    )
    .unwrap();
    fs::write(
        &relative,
        r#"{"execution_order":"B","execution_hotkey":"LALT"}"#,
    )
    .unwrap();

    let yaml = profiles.join("preset.yaml");
    fs::write(
        &yaml,
        format!(
            "config:\n\n- \"{}\"\n- \"../main.json\"\n",
            absolute.display()
        ),
    )
    .unwrap();

    let mut app = test_app();
    app.session_path = root.join("state.json");
    app.load_router_path(&yaml).unwrap();

    assert_eq!(app.router_files.len(), 2);
    assert_eq!(app.router_files[0].path, absolute);
    assert_eq!(app.router_files[1].path, relative);
    assert!(app.router_files.iter().all(|entry| entry.valid));
    assert_eq!(app.config_source.as_deref(), Some(absolute.as_path()));

    app.router_next();
    assert_eq!(app.config_source.as_deref(), Some(relative.as_path()));
    assert_eq!(app.cfg.execution_order, "B");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn load_router_path_writes_invalid_markers() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_router_markers");
    fs::create_dir_all(&dir).unwrap();
    let good = dir.join("good.json");
    fs::write(&good, r#"{"execution_order":"A"}"#).unwrap();
    let yaml = dir.join("router.yaml");
    fs::write(&yaml, "config:\n  - good.json\n  - missing.json\n").unwrap();

    let mut app = test_app();
    app.session_path = dir.join("state.json");
    app.load_router_path(&yaml).unwrap();

    assert_eq!(app.router_files.len(), 2);
    assert!(app.router_files[0].valid);
    assert!(
        !app.router_files[1].valid,
        "missing file should be marked invalid"
    );
    assert_eq!(app.router_index, 0);

    let text = fs::read_to_string(&yaml).unwrap();
    assert!(
        text.contains(router::INVALID_MARK),
        "should write an invalid marker: {text}"
    );
    assert!(
        text.contains("missing.json"),
        "marker should point at the missing file: {text}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn load_router_path_spec_error_keeps_old_router() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_router_spec_err");
    fs::create_dir_all(&dir).unwrap();
    let yaml = dir.join("router.yaml");
    fs::write(&yaml, "config: a.json\nconfig: b.json\n").unwrap();

    let mut app = test_app();
    app.router_files = vec![entry("old.json")];
    app.router_path = Some(PathBuf::from("old.yaml"));

    let err = app.load_router_path(&yaml).unwrap_err();
    assert!(err.contains("重复"), "error should state the reason: {err}");
    assert_eq!(
        app.router_files.len(),
        1,
        "spec error must not modify the old router"
    );
    assert_eq!(app.router_path.as_deref(), Some(Path::new("old.yaml")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn restore_with_state_restores_router_and_config() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_restore_test");
    fs::create_dir_all(&dir).unwrap();
    let cfg1 = dir.join("one.json");
    let cfg2 = dir.join("two.json");
    fs::write(&cfg1, r#"{"execution_order":"A"}"#).unwrap();
    fs::write(&cfg2, r#"{"execution_order":"B"}"#).unwrap();
    let yaml = dir.join("router.yaml");
    fs::write(&yaml, "config:\n  - one.json\n  - two.json\n").unwrap();

    let mut app = test_app();
    app.session_path = dir.join("state.json");
    let state = session::SessionState {
        last_config: Some(cfg2.to_str().unwrap().to_string()),
        last_router: Some(yaml.to_str().unwrap().to_string()),
        router_index: 0,
        language: None,
    };
    app.restore_with_state(state);

    assert_eq!(app.router_files.len(), 2, "router should auto-reload");
    assert_eq!(
        app.config_source.as_deref(),
        Some(cfg2.as_path()),
        "should restore the last config"
    );
    assert_eq!(app.cfg.execution_order, "B");
    assert_eq!(
        app.router_index, 1,
        "highlight should align to the restored config"
    );
}

#[test]
fn restore_with_state_falls_back_when_config_missing() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_restore_fallback");
    fs::create_dir_all(&dir).unwrap();
    let cfg1 = dir.join("one.json");
    fs::write(&cfg1, r#"{"execution_order":"A"}"#).unwrap();
    let yaml = dir.join("router.yaml");
    fs::write(&yaml, "config:\n  - one.json\n").unwrap();

    let mut app = test_app();
    app.session_path = dir.join("state.json");
    let state = session::SessionState {
        last_config: Some(dir.join("gone.json").to_str().unwrap().to_string()),
        last_router: Some(yaml.to_str().unwrap().to_string()),
        router_index: 0,
        language: None,
    };
    app.restore_with_state(state);

    assert_eq!(
        app.config_source.as_deref(),
        Some(cfg1.as_path()),
        "应回退到预设第一有效"
    );
    assert_eq!(app.router_index, 0);
    assert_eq!(app.cfg.execution_order, "A");
}

#[test]
fn restore_session_reads_state_file() {
    use std::fs;
    let dir = std::env::temp_dir().join("zwt_restore_session");
    fs::create_dir_all(&dir).unwrap();
    let cfg1 = dir.join("one.json");
    fs::write(&cfg1, r#"{"execution_order":"A"}"#).unwrap();
    let yaml = dir.join("router.yaml");
    fs::write(&yaml, "config:\n  - one.json\n").unwrap();

    let mut app = test_app();
    let state_path = dir.join("state.json");
    app.session_path = state_path.clone();
    let state = session::SessionState {
        last_config: Some(cfg1.to_str().unwrap().to_string()),
        last_router: Some(yaml.to_str().unwrap().to_string()),
        router_index: 0,
        language: None,
    };
    session::save_to(&state_path, &state).unwrap();

    app.restore_session(None);

    assert_eq!(
        app.router_files.len(),
        1,
        "startup should auto-reload the router"
    );
    assert_eq!(app.config_source.as_deref(), Some(cfg1.as_path()));
}

#[test]
fn language_action_uses_current_language_label() {
    let backend = TestBackend::new(140, 36);
    let mut terminal = Terminal::new(backend).unwrap();

    Lang::test_set(Lang::Zh);
    let app = test_app();
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(
        text.contains("[ 切换语言 ]"),
        "Chinese UI should use the Chinese label: {text}"
    );

    Lang::test_set(Lang::En);
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(
        text.contains("[ Switch Language ]"),
        "English UI should use the English label: {text}"
    );

    Lang::test_clear();
}

#[test]
fn switch_language_toggles_and_persists() {
    let mut app = test_app();
    let dir = std::env::temp_dir().join("zwt_lang_persist");
    std::fs::create_dir_all(&dir).unwrap();
    app.session_path = dir.join("state.json");

    Lang::test_set(Lang::Zh);
    app.switch_language();
    assert_eq!(Lang::get(), Lang::En, "should switch to English");
    let state = session::load_from(&app.session_path).expect("session should be written");
    assert_eq!(
        state.language,
        Some(Lang::En),
        "session should record English"
    );

    app.switch_language();
    assert_eq!(Lang::get(), Lang::Zh, "should switch back to Chinese");
    let state = session::load_from(&app.session_path).expect("session should be written");
    assert_eq!(
        state.language,
        Some(Lang::Zh),
        "session should record Chinese"
    );

    let _ = std::fs::remove_dir_all(&dir);
    Lang::test_clear();
}

#[test]
fn block_row_renders_with_defaults() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let app = test_app();
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");

    assert!(
        text.contains("快速格挡"),
        "block block title missing: {text}"
    );
    assert!(
        text.contains("快速格挡绑定: MB4"),
        "block hotkey default not rendered: {text}"
    );
    assert!(
        text.contains("近战武器槽绑定: 1"),
        "inventory default not rendered: {text}"
    );
    assert!(
        text.contains("快速攻击绑定: MB5"),
        "quick attack hotkey not rendered: {text}"
    );
    assert!(
        text.contains(" 辅助功能 ") && text.contains("────"),
        "assist area or divider missing: {text}"
    );
    assert!(
        text.contains("快速攻击后恢复延迟(ms): 50"),
        "recover default missing: {text}"
    );
    assert!(
        text.contains("快速攻击前等待延迟(ms): 100"),
        "equip default missing: {text}"
    );
    assert!(
        text.contains("快速格挡方式: 切换"),
        "block mode default not rendered: {text}"
    );
    assert!(
        !text.contains("格挡右键保持偏移"),
        "removed block hold offset should not render: {text}"
    );
    assert!(
        !text.contains("格挡中"),
        "should not report blocking: {text}"
    );
    assert!(
        !text.contains("[!]"),
        "main page should not render warning hints: {text}"
    );
}

#[test]
fn block_renders_without_inline_warning() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut app = test_app();
    app.focus = F_BLOCK_MODE;
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(!text.contains("快速格挡: 按一次开始格挡"), "{text}");

    app.cfg.block_mode = ExecutionMode::Hold;
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(!text.contains("长按格挡: 按住热键格挡"), "{text}");
}

#[test]
fn status_machine_shows_blocking_state() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut app = test_app();
    app.config_source = Some(PathBuf::from("zwtcfg.json"));
    app.blocked.store(true, Ordering::SeqCst);
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");

    assert!(
        text.contains("● 正在格挡"),
        "blocking indicator missing: {text}"
    );
    assert!(!text.contains(" | ● 格挡中"), "{text}");
    assert!(!text.contains("格挡进行中"), "{text}");
}

#[test]
fn status_machine_shows_quick_attack_state() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let app = test_app();
    app.engine.test_set_quick_attack(true);
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(text.contains("● 快速攻击"), "{text}");
    assert!(!text.contains("○ 停止操作"), "{text}");
}

#[test]
fn block_fields_are_wired_to_config() {
    let mut app = test_app();
    let dir = std::env::temp_dir().join("zwt_block_fields");
    std::fs::create_dir_all(&dir).unwrap();
    app.config_source = Some(dir.join("cfg.json"));

    app.focus = F_BLOCK_KEY;
    assert!(app.confirm().is_none());
    assert!(matches!(app.mode, Mode::Capture { field } if field == F_BLOCK_KEY));
    app.bind(F_BLOCK_KEY, "F8".to_string());
    assert_eq!(app.cfg.block_hotkey, "F8");
    assert!(matches!(app.mode, Mode::Normal));

    app.focus = F_INVENTORY;
    app.confirm();
    app.bind(F_INVENTORY, "2".to_string());
    assert_eq!(
        app.cfg.inventory_hotkey, "2",
        "inventory key should bind despite the clash"
    );

    app.focus = F_BLOCK_MODE;
    app.confirm();
    assert_eq!(
        app.cfg.block_mode,
        ExecutionMode::Hold,
        "toggle should flip to Hold"
    );
    app.confirm();
    assert_eq!(
        app.cfg.block_mode,
        ExecutionMode::Toggle,
        "toggle should flip back"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn block_bindings_participate_in_conflict_check() {
    let app = test_app();
    assert_eq!(
        app.find_binding_conflict(F_BLOCK_KEY, "LALT"),
        Some(tr("zwt.mainpage.field.execution_hotkey"))
    );
    assert_eq!(
        app.find_binding_conflict(F_EXEC_KEY, "MB4"),
        Some(tr("zwt.mainpage.keybind.block"))
    );
    assert_eq!(app.find_binding_conflict(F_BLOCK_KEY, "F7"), None);
    assert_eq!(app.find_binding_conflict(F_INVENTORY, "2"), None);
    let mut app = test_app();
    let dir = std::env::temp_dir().join("zwt_block_conflict");
    std::fs::create_dir_all(&dir).unwrap();
    app.config_source = Some(dir.join("cfg.json"));
    app.focus = F_INVENTORY;
    app.confirm();
    app.bind(F_INVENTORY, "2".to_string());
    assert_eq!(app.cfg.inventory_hotkey, "2");
    assert!(
        matches!(app.mode, Mode::Normal),
        "the bind should be accepted"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn blocking_prevents_execution_start() {
    let app = test_app();
    app.blocked.store(true, Ordering::SeqCst);
    assert!(app.engine.set_paused(true));
    assert!(!app.engine.start(), "start must be refused while blocking");
    assert!(!app.engine.running());

    app.blocked.store(false, Ordering::SeqCst);
    app.engine.set_paused(false);
    assert!(!app.engine.paused_flag().load(Ordering::SeqCst));
}

#[test]
fn macro_left_block_right() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let app = test_app();
    terminal.draw(|f| ui(f, &app)).unwrap();
    let rows = buffer_rows(terminal.backend().buffer());
    let row = rows
        .iter()
        .find(|r| r.contains("执行宏绑定") && r.contains("快速格挡方式"))
        .or_else(|| {
            rows.iter()
                .find(|r| r.contains("武器槽#1绑定") && r.contains("快速格挡绑定"))
        })
        .expect("macro and block fields should share screen rows");
    let l = row
        .find("武器槽#1绑定")
        .or_else(|| row.find("执行宏绑定"))
        .unwrap();
    let r = row
        .find("快速格挡方式")
        .or_else(|| row.find("快速格挡绑定"))
        .unwrap();
    assert!(l < r, "macro pane must be left of the block pane: {row}");
    let text = rows.join("\n");
    assert!(text.contains(" 按键绑定 ") && text.contains(" 辅助功能 "));
}

#[test]
fn small_terminal_renders_scrollable_view() {
    let backend = TestBackend::new(80, 20);
    let mut terminal = Terminal::new(backend).unwrap();
    let app = test_app();
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");
    assert!(text.contains("按键绑定"), "{text}");
    assert!(text.contains("执行宏绑定"), "{text}");
}

#[test]
fn tab_follows_visual_order() {
    let mut app = test_app();
    app.focus = F_ROUTER;
    app.move_tab(1);
    assert_eq!(app.focus, F_ORDER);
    app.focus = F_SHOOT_OFF;
    app.move_tab(1);
    assert_eq!(
        app.focus, F_BLOCK_KEY,
        "left pane is followed by the right pane"
    );
    app.focus = F_BLOCK_MODE;
    app.move_tab(1);
    assert_eq!(
        app.focus, F_QUICK_KEY,
        "the quick-attack box follows the block box"
    );
    app.move_tab(1);
    assert_eq!(app.focus, F_QUICK_EQUIP);
    app.move_tab(1);
    assert_eq!(app.focus, F_QUICK_RECOVER);
    app.move_tab(1);
    assert_eq!(app.focus, A_EXPORT);
    app.focus = A_ROUTER;
    app.move_tab(1);
    assert_eq!(app.focus, A_WEBSITE);
    app.move_tab(1);
    assert_eq!(app.focus, A_LANG);
    app.focus = A_LANG;
    app.move_tab(1);
    assert_eq!(app.focus, F_WEAPON1, "wraps");
    app.move_tab(-1);
    assert_eq!(app.focus, A_LANG);
    let mut seen = TAB_ORDER.to_vec();
    seen.sort();
    assert_eq!(seen, (0..TOTAL_FIELDS).collect::<Vec<_>>());
}

#[test]
fn online_help_action_sits_between_preset_and_language() {
    let backend = TestBackend::new(140, 36);
    let mut terminal = Terminal::new(backend).unwrap();
    let app = test_app();
    terminal.draw(|f| ui(f, &app)).unwrap();
    let text = buffer_rows(terminal.backend().buffer()).join("\n");

    let preset = text.find("[ 载入预设 ]").expect("preset action missing");
    let website = text
        .find("[ 在线帮助 ]")
        .expect("online help action missing");
    let language = text.find("[ 切换语言 ]").expect("language action missing");
    assert!(preset < website, "website must follow preset: {text}");
    assert!(website < language, "website must precede language: {text}");
}

#[test]
fn arrows_hop_between_panes_and_operations() {
    let mut app = test_app();
    app.focus = F_ROUTER;
    app.move_horizontal(1);
    assert_eq!(
        app.focus, F_BLOCK_KEY,
        "right edge enters the vertically nearest right-pane field"
    );
    app.move_horizontal(-1);
    assert_eq!(app.focus, F_ROUTER);
    app.focus = F_SHOOT;
    app.move_vertical(1);
    assert_eq!(
        app.focus, A_EXPORT,
        "down from the last left row enters operations"
    );
    app.move_vertical(-1);
    assert_eq!(app.focus, F_SHOOT, "back up into the left pane");
    app.focus = F_BLOCK_MODE;
    app.move_vertical(1);
    assert_eq!(
        app.focus, F_QUICK_KEY,
        "block box flows into the quick-attack box"
    );
    app.move_vertical(1);
    assert_eq!(app.focus, F_QUICK_EQUIP);
    app.move_vertical(1);
    assert_eq!(app.focus, F_QUICK_RECOVER);
    app.move_vertical(1);
    assert_eq!(app.focus, A_WEBSITE);
    app.move_vertical(-1);
    assert_eq!(
        app.focus, F_QUICK_RECOVER,
        "up from the right half returns to the right pane"
    );
    app.focus = F_BLOCK_KEY;
    app.move_vertical(-1);
    assert_eq!(app.focus, F_BLOCK_KEY, "top edge stays");
}

#[test]
fn focus_moves_to_visually_nearest_field() {
    let mut app = test_app();

    app.focus = F_WEAPON1;
    app.move_horizontal(1);
    assert_eq!(app.focus, F_WEAPON2);

    app.focus = F_SWITCH_OFF;
    app.move_horizontal(1);
    assert_eq!(app.focus, F_QUICK_KEY);
    app.move_horizontal(-1);
    assert_eq!(app.focus, F_SWITCH_OFF);

    app.focus = F_SHOOT_OFF;
    app.move_horizontal(1);
    assert_eq!(app.focus, F_QUICK_EQUIP);
    app.move_horizontal(-1);
    assert_eq!(app.focus, F_SHOOT_OFF);

    app.focus = A_ROUTER;
    app.move_vertical(-1);
    assert_eq!(app.focus, F_SHOOT_OFF);
    app.move_vertical(1);
    assert_eq!(app.focus, A_ROUTER);

    app.focus = A_EXPORT;
    app.move_vertical(-1);
    assert_eq!(app.focus, F_SHOOT);

    app.focus = A_WEBSITE;
    app.move_vertical(-1);
    assert_eq!(app.focus, F_QUICK_RECOVER);

    app.focus = F_RANDOM;
    app.move_vertical(1);
    assert_eq!(app.focus, F_SWITCH_OFF);

    app.focus = F_BLOCK_MODE;
    app.move_vertical(1);
    assert_eq!(app.focus, F_QUICK_KEY);
}

#[test]
fn inventory_cannot_equal_a_hotkey_but_mouse_buttons_are_free() {
    let app = test_app();
    assert_eq!(
        app.find_binding_conflict(F_INVENTORY, "MB4"),
        Some(tr("zwt.mainpage.keybind.block"))
    );
    assert_eq!(
        app.find_binding_conflict(F_EXEC_KEY, "1"),
        Some(tr("zwt.mainpage.field.inventory"))
    );
    assert_eq!(app.find_binding_conflict(F_WEAPON1, "1"), None);
    assert_eq!(app.find_binding_conflict(F_BLOCK_KEY, "MB2"), None);
    assert_eq!(app.find_binding_conflict(F_EXEC_KEY, "mb2"), None);
    assert_eq!(
        app.find_binding_conflict(F_EXEC_KEY, "Middle"),
        None,
        "aliases normalize"
    );
    assert_eq!(app.find_binding_conflict(F_WEAPON1, "MB2"), None);
}

#[test]
fn quick_attack_hotkey_conflicts() {
    let app = test_app();
    assert_eq!(
        app.find_binding_conflict(F_QUICK_KEY, "MB4"),
        Some(tr("zwt.mainpage.keybind.block"))
    );
    assert_eq!(
        app.find_binding_conflict(F_QUICK_KEY, "1"),
        Some(tr("zwt.mainpage.field.inventory"))
    );
    assert_eq!(
        app.find_binding_conflict(F_BLOCK_KEY, "MB5"),
        Some(tr("zwt.mainpage.keybind.quick_attack"))
    );
    for b in ["MB1", "MB2", "MB3", "MB5"] {
        assert_eq!(app.find_binding_conflict(F_QUICK_KEY, b), None, "{b}");
    }
    for b in ["MB1", "MB2", "MB3"] {
        assert_eq!(app.find_binding_conflict(F_EXEC_KEY, b), None, "{b}");
    }
}

#[test]
fn capture_binds_every_mouse_button_for_hotkeys() {
    let mut app = test_app();
    let dir = std::env::temp_dir().join("zwt_capture_btn");
    std::fs::create_dir_all(&dir).unwrap();
    app.config_source = Some(dir.join("cfg.json"));
    app.cfg.quick_attack_hotkey.clear();
    app.cfg.block_hotkey = "F7".into();
    for (button, name) in [
        (rdev::Button::Left, "MB1"),
        (rdev::Button::Right, "MB2"),
        (rdev::Button::Middle, "MB3"),
        (rdev::Button::Unknown(1), "MB4"),
        (rdev::Button::Unknown(2), "MB5"),
    ] {
        app.mode = Mode::Capture { field: F_ROUTER };
        app.capture_button(button);
        assert_eq!(
            app.cfg.router_hotkey, name,
            "{name} must bind to a hotkey field"
        );
        assert!(matches!(app.mode, Mode::Normal), "{name}");
    }
    app.mode = Mode::Capture { field: F_WEAPON1 };
    app.capture_button(rdev::Button::Left);
    assert!(
        matches!(app.mode, Mode::Capture { .. }),
        "MB1 must not bind a weapon slot"
    );
    app.capture_button(rdev::Button::Middle);
    assert_eq!(app.cfg.weapon_slot1, "MB3");
    assert!(matches!(app.mode, Mode::Normal));
    app.mode = Mode::Capture { field: F_BLOCK_KEY };
    app.capture_button(rdev::Button::Unknown(7));
    assert!(matches!(app.mode, Mode::Capture { .. }));
    assert!(app.status.is_some());
    app.mode = Mode::Capture { field: F_QUICK_KEY };
    app.capture_button(rdev::Button::Left);
    assert_eq!(app.cfg.quick_attack_hotkey, "MB1");
    assert!(matches!(app.mode, Mode::Normal));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn side_button_binding_swaps_default_mouse_hotkeys() {
    let mut app = test_app();
    let dir = std::env::temp_dir().join("zwt_side_button_swap");
    std::fs::create_dir_all(&dir).unwrap();
    app.config_source = Some(dir.join("cfg.json"));

    app.mode = Mode::Capture { field: F_QUICK_KEY };
    app.capture_button(rdev::Button::Unknown(1));

    assert_eq!(app.cfg.quick_attack_hotkey, "MB4");
    assert_eq!(app.cfg.block_hotkey, "MB5");
    assert!(matches!(app.mode, Mode::Normal));
    assert!(app.status.as_ref().is_some_and(|status| status.text.contains("交换")));
    assert!(app.cfg.validate().is_ok());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn quick_attack_recover_is_editable_and_may_be_zero() {
    use crossterm::event::{KeyEvent, KeyModifiers};
    let key = |c: KeyCode| Event::Key(KeyEvent::new(c, KeyModifiers::NONE));
    let mut app = test_app();
    let dir = std::env::temp_dir().join("zwt_quick_recover");
    std::fs::create_dir_all(&dir).unwrap();
    app.config_source = Some(dir.join("cfg.json"));
    app.mode = Mode::Edit {
        field: F_QUICK_RECOVER,
        buf: "0".into(),
    };
    app.handle_event(key(KeyCode::Enter));
    assert!(matches!(app.mode, Mode::Normal), "0 is allowed");
    assert_eq!(app.cfg.quick_attack_recover_ms, 0);
    app.set_numeric(F_QUICK_RECOVER, 80);
    assert_eq!(app.numeric_value(F_QUICK_RECOVER), 80);
    app.set_numeric(F_QUICK_EQUIP, 120);
    assert_eq!(app.cfg.quick_attack_equip_ms, 120);
    assert_eq!(app.numeric_value(F_QUICK_EQUIP), 120);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn numeric_edit_rejects_zero_interval_and_huge_values() {
    use crossterm::event::{KeyEvent, KeyModifiers};
    let key = |c: KeyCode| Event::Key(KeyEvent::new(c, KeyModifiers::NONE));
    let mut app = test_app();
    let dir = std::env::temp_dir().join("zwt_numeric_edit");
    std::fs::create_dir_all(&dir).unwrap();
    app.config_source = Some(dir.join("cfg.json"));

    app.mode = Mode::Edit {
        field: F_SHOOT,
        buf: "0".into(),
    };
    app.handle_event(key(KeyCode::Enter));
    assert!(matches!(app.mode, Mode::Edit { .. }), "0 interval rejected");

    app.mode = Mode::Edit {
        field: F_SHOOT_OFF,
        buf: "9999999".into(),
    };
    app.handle_event(key(KeyCode::Enter));
    assert!(matches!(app.mode, Mode::Edit { .. }));
    assert_ne!(app.cfg.shoot_interval_offset_ms, 9_999_999);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn language_override_is_not_persisted() {
    let dir = std::env::temp_dir().join("zwt_lang_override");
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = test_app();
    app.session_path = dir.join("state.json");
    app.saved_lang = Some(Lang::Zh);
    Lang::test_set(Lang::En);
    app.save_session();
    let st = session::load_from(&app.session_path).unwrap();
    assert_eq!(
        st.language,
        Some(Lang::Zh),
        "override must not leak into the session"
    );
    let _ = std::fs::remove_dir_all(&dir);
    Lang::test_clear();
}

#[test]
fn hot_read_retries_until_valid() {
    let dir = std::env::temp_dir().join("zwt_hotread_retry");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("cfg.json");
    let mut app = test_app();
    app.config_source = Some(path.clone());
    app.config_mtime = Some(SystemTime::UNIX_EPOCH);
    std::fs::write(&path, "{ half written").unwrap();
    app.hot_read();
    assert!(app.reload_pending, "failure must schedule a retry");
    std::fs::write(&path, r#"{"execution_order":"B"}"#).unwrap();
    app.hot_read();
    assert!(!app.reload_pending);
    assert_eq!(app.cfg.execution_order, "B");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn auto_save_backs_up_invalid_external_edit() {
    let dir = std::env::temp_dir().join("zwt_autosave_bak");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("cfg.json");
    std::fs::write(&path, "{ user's broken edit").unwrap();
    let mut app = test_app();
    app.config_source = Some(path.clone());
    app.reload_pending = true;
    app.auto_save();
    let bak = format!("{}.bak", path.display());
    assert_eq!(
        std::fs::read_to_string(&bak).unwrap(),
        "{ user's broken edit"
    );
    assert!(!app.reload_pending);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn app_syncs_engine_config_and_watched_source() {
    let mut app = test_app();
    app.cfg.execution_hotkey = "F5".into();
    app.sync_engine();
    assert_eq!(
        app.shared
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .execution_hotkey,
        "F5"
    );

    let source = PathBuf::from("preset.yaml");
    app.config_source = Some(source.clone());
    app.note_config_source();
    assert_eq!(
        app.watched_path
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref(),
        Some(&source)
    );
}

#[test]
fn release_block_lowers_gate_and_stops_engine() {
    let app = test_app();
    app.engine.set_paused(true);
    app.release_block();
    assert!(!app.engine.paused_flag().load(Ordering::SeqCst));
    assert!(!app.engine.running());
}
