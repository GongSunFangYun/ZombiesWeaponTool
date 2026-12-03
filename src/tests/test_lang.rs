use super::*;
use std::collections::HashSet;

#[test]
fn defaults_to_english() {
    Lang::test_clear();
    assert_eq!(Lang::get(), Lang::En);
}

#[test]
fn tr_switches_with_lang() {
    Lang::test_set(Lang::Zh);
    assert_eq!(tr("zwt.common.exported"), "已导出");
    Lang::test_set(Lang::En);
    assert_eq!(tr("zwt.common.exported"), "Exported");
    Lang::test_clear();
}

#[test]
fn switch_button_uses_current_language_label() {
    Lang::test_set(Lang::Zh);
    assert_eq!(tr("zwt.common.switch_language"), "切换语言");
    Lang::test_set(Lang::En);
    assert_eq!(tr("zwt.common.switch_language"), "Switch Language");
    Lang::test_clear();
}

#[test]
fn toggle_flips_language() {
    Lang::test_set(Lang::En);
    assert_eq!(Lang::toggle(), Lang::Zh);
    assert_eq!(Lang::get(), Lang::Zh);
    assert_eq!(Lang::toggle(), Lang::En);
    Lang::test_clear();
}

#[test]
fn parse_lang_variants() {
    assert_eq!(parse_lang("zh"), Some(Lang::Zh));
    assert_eq!(parse_lang("ZH-CN"), Some(Lang::Zh));
    assert_eq!(parse_lang("en"), Some(Lang::En));
    assert_eq!(parse_lang("EN_us"), Some(Lang::En));
    assert_eq!(parse_lang("fr"), None);
}

#[test]
fn formatted_tr_template() {
    Lang::test_set(Lang::En);
    let s = fmt("zwt.message.exported_to", &["/tmp/x.json".to_string()]);
    assert_eq!(s, "Exported to /tmp/x.json");
    Lang::test_clear();
}

#[test]
fn unknown_locale_falls_back_to_english() {
    assert_eq!(parse_lang("fr").unwrap_or(Lang::En), Lang::En);
}

#[test]
fn slot_label_uses_requested_translation_key() {
    Lang::test_set(Lang::Zh);
    assert_eq!(tr("zwt.mainpage.keybind.slot1"), "武器槽#1绑定");
    Lang::test_set(Lang::En);
    assert_eq!(tr("zwt.mainpage.keybind.slot1"), "Weapon Slot #1");
    Lang::test_clear();
}

#[test]
fn translation_table_has_unique_keys_and_complete_values() {
    let mut keys = HashSet::new();
    for translation in TRANSLATIONS {
        assert!(
            !translation.zh.is_empty(),
            "{} is missing Chinese",
            translation.key
        );
        assert!(
            !translation.en.is_empty(),
            "{} is missing English",
            translation.key
        );
        assert!(
            keys.insert(translation.key),
            "duplicate key {}",
            translation.key
        );
    }
}
