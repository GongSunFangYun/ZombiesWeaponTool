use super::*;

fn names(items: &[RouterItem]) -> Vec<&str> {
    items.iter().map(|i| i.name.as_str()).collect()
}

#[test]
fn parses_block_list() {
    let yaml = "\
# 预设配置
config:
 - first.json
 - second.json

 - third.json
";
    let items = parse_router_yaml(yaml).unwrap();
    assert_eq!(
        names(&items),
        vec!["first.json", "second.json", "third.json"]
    );
    assert_eq!(items[0].line, 2);
    assert_eq!(items[1].line, 3);
    assert_eq!(items[2].line, 5);
}

#[test]
fn parses_inline_flow_list() {
    let items = parse_router_yaml("config: [a.json, b.json, c.json]").unwrap();
    assert_eq!(names(&items), vec!["a.json", "b.json", "c.json"]);
}

#[test]
fn parses_single_value() {
    let items = parse_router_yaml("config: only.json").unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "only.json");
}

#[test]
fn parses_quoted_windows_and_parent_relative_paths() {
    let yaml = r#"config:

- "C:\Users\bilis\Desktop\1.json"
- "../main.json"
"#;
    let items = parse_router_yaml(yaml).unwrap();
    assert_eq!(
        names(&items),
        vec![r"C:\Users\bilis\Desktop\1.json", "../main.json"]
    );
}

#[test]
fn resolves_absolute_and_preset_relative_paths() {
    let preset = Path::new(r"D:\profiles\zwtcfg_router.yaml");
    assert_eq!(
        resolve_config_path(preset, r"C:\Users\bilis\Desktop\1.json"),
        PathBuf::from(r"C:\Users\bilis\Desktop\1.json")
    );
    assert_eq!(
        resolve_config_path(preset, "../main.json"),
        PathBuf::from(r"D:\main.json")
    );
    assert_eq!(
        resolve_config_path(preset, "child/config.json"),
        PathBuf::from(r"D:\profiles\child\config.json")
    );
}

#[test]
fn strips_quotes_and_whitespace() {
    let yaml = "config:\n - \"x y.json\"\n - 'z.json'\n -  spaced.json \n";
    let items = parse_router_yaml(yaml).unwrap();
    assert_eq!(names(&items), vec!["x y.json", "z.json", "spaced.json"]);
}

#[test]
fn empty_or_missing_config_returns_error() {
    assert!(parse_router_yaml("").is_err());
    assert!(parse_router_yaml("# 只有注释\n").is_err());
    assert!(parse_router_yaml("other: 1\n").is_err());
}

#[test]
fn rejects_unexpected_top_level_key() {
    let err = parse_router_yaml("foo: bar\nconfig:\n - a.json\n").unwrap_err();
    assert!(err.contains('1'), "err: {err}");
}

#[test]
fn rejects_non_list_item_in_block() {
    let err = parse_router_yaml("config:\n - a.json\nother: 1\n").unwrap_err();
    assert!(err.contains('3'), "err: {err}");
}

#[test]
fn rejects_unclosed_flow_list() {
    assert!(parse_router_yaml("config: [a.json, b.json\n").is_err());
}

#[test]
fn rejects_duplicate_config_key() {
    let err = parse_router_yaml("config:\n - a.json\nconfig:\n - b.json\n").unwrap_err();
    assert!(err.contains('3'), "err: {err}");
}

#[test]
fn rewrite_inserts_clears_and_dedups_markers() {
    let original = "config:\n - ok.json\n - bad.json\n - ok2.json\n";
    let markers = vec![(2, "# [无效] bad.json: 文件不存在".to_string())];
    let out = rewrite_with_markers(original, &markers);
    assert_eq!(
        out,
        "config:\n - ok.json\n# [无效] bad.json: 文件不存在\n - bad.json\n - ok2.json\n"
    );

    let again = rewrite_with_markers(&out, &[(3, "# [无效] bad.json: 文件不存在".to_string())]);
    assert_eq!(again, out);

    let fixed = rewrite_with_markers(&out, &[]);
    assert_eq!(fixed, "config:\n - ok.json\n - bad.json\n - ok2.json\n");
}

#[test]
fn tolerates_bom_and_inline_comments() {
    let items = parse_router_yaml("\u{feff}config:\n - a.json # first\n - b.json\n").unwrap();
    assert_eq!(names(&items), vec!["a.json", "b.json"]);
    let items = parse_router_yaml("config: [a.json, b.json] # all\n").unwrap();
    assert_eq!(names(&items), vec!["a.json", "b.json"]);
}

#[test]
fn rewrite_preserves_crlf_and_clears_new_markers() {
    let original = "config:\r\n - ok.json\r\n - bad.json\r\n";
    let marker = format!("{} bad.json: x", INVALID_MARK);
    let out = rewrite_with_markers(original, &[(2, marker)]);
    assert!(out.contains("\r\n") && !out.replace("\r\n", "").contains('\n'));
    let cleared = rewrite_with_markers(&out, &[]);
    assert_eq!(cleared, original);
}
