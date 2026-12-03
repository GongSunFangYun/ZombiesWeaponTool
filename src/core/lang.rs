use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Zh,
    En,
}

#[derive(Clone, Copy)]
struct Translation {
    key: &'static str,
    zh: &'static str,
    en: &'static str,
}

static TRANSLATIONS: &[Translation] = &[
    Translation {
        key: "zwt.status.blocking",
        zh: "● 正在格挡",
        en: "● Blocking",
    },
    Translation {
        key: "zwt.status.preset",
        zh: " | 预设: ",
        en: " | Preset: ",
    },
    Translation {
        key: "zwt.status.config",
        zh: " | 配置文件: ",
        en: " | Config: ",
    },
    Translation {
        key: "zwt.mainpage.section.assist",
        zh: " 辅助功能 ",
        en: " Assist ",
    },
    Translation {
        key: "zwt.mainpage.section.execution_order",
        zh: " 执行顺序 ",
        en: " Execution Order ",
    },
    Translation {
        key: "zwt.mainpage.section.key_bindings",
        zh: " 按键绑定 ",
        en: " Key Bindings ",
    },
    Translation {
        key: "zwt.mainpage.section.operations",
        zh: " 操作 ",
        en: " Operations ",
    },
    Translation {
        key: "zwt.mainpage.section.timing",
        zh: " 时间配置(ms) ",
        en: " Timing Config (ms) ",
    },
    Translation {
        key: "zwt.common.switch_language",
        zh: "切换语言",
        en: "Switch Language",
    },
    Translation {
        key: "zwt.mainpage.hint.initial",
        zh: "Tab 切换项目, Enter 编辑/确认, 执行热键 启动/停止操作, Ctrl+Q 退出",
        en: "Tab to switch field, Enter to edit/confirm, execution hotkey to start/stop, Ctrl+Q to exit",
    },
    Translation {
        key: "zwt.preset.error.empty",
        zh: "预设文件列表为空",
        en: "preset file list is empty",
    },
    Translation {
        key: "zwt.config.error.order_duplicate",
        zh: "execution_order 含重复字符 {}",
        en: "execution_order contains duplicate char {}",
    },
    Translation {
        key: "zwt.config.error.order_invalid",
        zh: "execution_order 含非法字符 {}，只允许 A/B/C",
        en: "execution_order contains invalid char {}; only A/B/C allowed",
    },
    Translation {
        key: "zwt.config.error.order_length",
        zh: "execution_order 长度须在 1~3 之间，当前: {}",
        en: "execution_order length must be 1~3, current: {}",
    },
    Translation {
        key: "zwt.config.error.shoot_interval_zero",
        zh: "shoot_interval 不能为 0，请设置一个正整数（单位 ms）",
        en: "shoot_interval cannot be 0; set a positive integer (ms)",
    },
    Translation {
        key: "zwt.config.error.switch_interval_zero",
        zh: "switch_interval 不能为 0，请设置一个正整数（单位 ms）",
        en: "switch_interval cannot be 0; set a positive integer (ms)",
    },
    Translation {
        key: "zwt.config.error.interval_too_large",
        zh: "{} 不能超过 {} ms，当前: {}",
        en: "{} cannot exceed {} ms, current: {}",
    },
    Translation {
        key: "zwt.config.error.inventory_self_trigger",
        zh: "{} 与 inventory_hotkey 绑定了相同的输入 {}（会自触发）",
        en: "{} and inventory_hotkey share the same input {} (would self-trigger)",
    },
    Translation {
        key: "zwt.config.error.binding_duplicate",
        zh: "{} 与 {} 绑定了相同的输入: {}",
        en: "{} and {} are bound to the same input: {}",
    },
    Translation {
        key: "zwt.config.error.binding_unknown",
        zh: "{} 的绑定名无法识别: {}",
        en: "{} has an unrecognized binding name: {}",
    },
    Translation {
        key: "zwt.status.stopped",
        zh: "○ 停止操作",
        en: "○ Stopped",
    },
    Translation {
        key: "zwt.status.running",
        zh: "● 正在执行",
        en: "● Running",
    },
    Translation {
        key: "zwt.status.quick_attack",
        zh: "● 快速攻击",
        en: "● Attacking",
    },
    Translation {
        key: "zwt.mainpage.setting.random_order",
        zh: "乱序执行",
        en: "Random Order",
    },
    Translation {
        key: "zwt.message.random_order_changed",
        zh: "乱序执行：{}",
        en: "Random order: {}",
    },
    Translation {
        key: "zwt.message.session_save_failed",
        zh: "保存会话状态失败: {}",
        en: "Failed to save session state: {}",
    },
    Translation {
        key: "zwt.message.listener_failed",
        zh: "全局输入监听启动失败，热键与按键捕获不可用: {}",
        en: "Global input hook failed; hotkeys and key capture are unavailable: {}",
    },
    Translation {
        key: "zwt.common.off",
        zh: "关闭",
        en: "Off",
    },
    Translation {
        key: "zwt.message.preset_marker_write_failed",
        zh: "写入无效预设标记失败: {}",
        en: "Failed to write invalid preset marker: {}",
    },
    Translation {
        key: "zwt.common.toggle",
        zh: "切换",
        en: "Toggle",
    },
    Translation {
        key: "zwt.mainpage.setting.block_mode",
        zh: "快速格挡方式",
        en: "Quick Block Mode",
    },
    Translation {
        key: "zwt.message.block_mode_changed",
        zh: "快速格挡方式已切换为{}",
        en: "Quick block mode switched to {}",
    },
    Translation {
        key: "zwt.mainpage.keybind.block",
        zh: "快速格挡绑定",
        en: "Quick Block Binding",
    },
    Translation {
        key: "zwt.mainpage.setting.switch_interval",
        zh: "切枪基础延迟(ms)",
        en: "Base Switch Delay (ms)",
    },
    Translation {
        key: "zwt.mainpage.setting.switch_jitter",
        zh: "切枪延迟偏移量(ms)",
        en: "Switch Delay Offset (ms)",
    },
    Translation {
        key: "zwt.message.external_edit_backup",
        zh: "外部修改无效已被覆盖，原文件已备份到 {}",
        en: "The invalid external edit was overwritten; a copy was kept at {}",
    },
    Translation {
        key: "zwt.message.export_failed",
        zh: "导出失败: {}",
        en: "Export failed: {}",
    },
    Translation {
        key: "zwt.mainpage.action.export",
        zh: "导出配置",
        en: "Export Config",
    },
    Translation {
        key: "zwt.mainpage.setting.shoot_interval",
        zh: "射击基础延迟(ms)",
        en: "Base Shoot Delay (ms)",
    },
    Translation {
        key: "zwt.mainpage.setting.shoot_jitter",
        zh: "射击延迟偏移量(ms)",
        en: "Shoot Delay Offset (ms)",
    },
    Translation {
        key: "zwt.message.left_button_hotkey_only",
        zh: "左键只能绑定为热键，这里请按键盘按键或其它鼠标键",
        en: "The left button can only be a hotkey; press a key or another mouse button here",
    },
    Translation {
        key: "zwt.message.export_cancelled",
        zh: "已取消导出",
        en: "Export cancelled",
    },
    Translation {
        key: "zwt.message.load_cancelled",
        zh: "已取消读取",
        en: "Load cancelled",
    },
    Translation {
        key: "zwt.message.preset_load_cancelled",
        zh: "已取消载入预设",
        en: "Preset load cancelled",
    },
    Translation {
        key: "zwt.common.exported",
        zh: "已导出",
        en: "Exported",
    },
    Translation {
        key: "zwt.message.exported_to",
        zh: "已导出到 {}",
        en: "Exported to {}",
    },
    Translation {
        key: "zwt.message.hot_reloaded",
        zh: "已热读取外部修改 {}（运行中已生效）",
        en: "Hot-loaded external change {} (applied while running)",
    },
    Translation {
        key: "zwt.message.default_config_generated",
        zh: "已生成默认配置 {}",
        en: "Generated default config {}",
    },
    Translation {
        key: "zwt.message.auto_loaded",
        zh: "已自动加载 {}",
        en: "Auto-loaded {}",
    },
    Translation {
        key: "zwt.message.config_loaded",
        zh: "已读取 {} (当前行为基于该配置)",
        en: "Loaded {} (current behavior is based on this config)",
    },
    Translation {
        key: "zwt.message.preset_loaded",
        zh: "已载入预设 {} ({} 个配置，{} 个无效)",
        en: "Preset loaded {} ({} configs, {} invalid)",
    },
    Translation {
        key: "zwt.message.preset_partial_load",
        zh: "已载入预设但加载 #{} 失败: {}",
        en: "Preset loaded but failed to load #{}: {}",
    },
    Translation {
        key: "zwt.session.error.serialize",
        zh: "序列化会话状态失败: {}",
        en: "Session serialization failed: {}",
    },
    Translation {
        key: "zwt.config.error.serialize",
        zh: "序列化失败: {}",
        en: "Serialization failed: {}",
    },
    Translation {
        key: "zwt.common.on",
        zh: "开启",
        en: "On",
    },
    Translation {
        key: "zwt.mainpage.setting.quick_recover",
        zh: "快速攻击后恢复延迟(ms)",
        en: "Quick Attack Post-Hit Recovery (ms)",
    },
    Translation {
        key: "zwt.mainpage.setting.quick_equip",
        zh: "快速攻击前等待延迟(ms)",
        en: "Quick Attack Pre-Hit Delay (ms)",
    },
    Translation {
        key: "zwt.message.quick_attack_performed",
        zh: "快速攻击已执行",
        en: "Quick attack performed",
    },
    Translation {
        key: "zwt.mainpage.keybind.quick_attack",
        zh: "快速攻击绑定",
        en: "Quick Attack Binding",
    },
    Translation {
        key: "zwt.message.execution_stopped",
        zh: "执行已停止",
        en: "Execution stopped",
    },
    Translation {
        key: "zwt.message.execution_started",
        zh: "执行已开始 (切到游戏窗口生效)",
        en: "Execution started (switch to the game window to take effect)",
    },
    Translation {
        key: "zwt.mainpage.setting.execution_mode",
        zh: "执行方式",
        en: "Execution Mode",
    },
    Translation {
        key: "zwt.message.execution_mode_changed",
        zh: "执行方式已切换为{}",
        en: "Execution mode switched to {}",
    },
    Translation {
        key: "zwt.mainpage.field.execution_hotkey",
        zh: "执行宏绑定",
        en: "Macro Binding",
    },
    Translation {
        key: "zwt.mainpage.keybind.execution",
        zh: "执行宏绑定",
        en: "Macro Binding",
    },
    Translation {
        key: "zwt.mainpage.setting.execution_set",
        zh: "执行集合",
        en: "Execution Set",
    },
    Translation {
        key: "zwt.message.order_updated",
        zh: "执行顺序已更新",
        en: "Execution order updated",
    },
    Translation {
        key: "zwt.message.order_invalid",
        zh: "执行顺序无效: 从 A/B/C 选 1~3 个，每个最多一次 (如 A, AB, ABC)",
        en: "Invalid execution order: pick 1~3 from A/B/C, each at most once (e.g. A, AB, ABC)",
    },
    Translation {
        key: "zwt.mainpage.prompt.capture_binding",
        zh: "按下一个按键或鼠标键...",
        en: "Press a key or mouse button...",
    },
    Translation {
        key: "zwt.message.binding_saved",
        zh: "按键已绑定",
        en: "Key bound",
    },
    Translation {
        key: "zwt.message.bindings_swapped",
        zh: "已交换 {} 与 {} 的绑定",
        en: "Swapped bindings for {} and {}",
    },
    Translation {
        key: "zwt.message.value_updated",
        zh: "数值已更新",
        en: "Value updated",
    },
    Translation {
        key: "zwt.message.value_too_large",
        zh: "数值过大，最大 {} ms",
        en: "Value too large; maximum is {} ms",
    },
    Translation {
        key: "zwt.common.file_missing",
        zh: "文件不存在",
        en: "File does not exist",
    },
    Translation {
        key: "zwt.common.unbound",
        zh: "未绑定",
        en: "Unbound",
    },
    Translation {
        key: "zwt.message.no_preset_loaded",
        zh: "未载入预设 (zwtcfg_router.yaml)，请先在操作中载入",
        en: "No preset loaded (zwtcfg_router.yaml); load one from Operations first",
    },
    Translation {
        key: "zwt.message.block_started",
        zh: "快速格挡已启动 (切枪/连点已暂停, 长按右键中)",
        en: "Quick block engaged (switch/autoclick paused, holding right button)",
    },
    Translation {
        key: "zwt.message.block_ended",
        zh: "快速格挡已结束 (恢复切枪/连点)",
        en: "Quick block released (switch/autoclick resumed)",
    },
    Translation {
        key: "zwt.message.block_queued",
        zh: "快速格挡进行中: 执行已排队, 格挡结束后自动开始 (再按一次可取消)",
        en: "Quick block is active: execution queued, it starts when block ends (press again to cancel)",
    },
    Translation {
        key: "zwt.mainpage.field.weapon_slot1",
        zh: "武器槽#1",
        en: "Weapon Slot #1",
    },
    Translation {
        key: "zwt.mainpage.keybind.slot1",
        zh: "武器槽#1绑定",
        en: "Weapon Slot #1",
    },
    Translation {
        key: "zwt.mainpage.field.weapon_slot2",
        zh: "武器槽#2",
        en: "Weapon Slot #2",
    },
    Translation {
        key: "zwt.mainpage.keybind.slot2",
        zh: "武器槽#2绑定",
        en: "Weapon Slot #2",
    },
    Translation {
        key: "zwt.mainpage.field.weapon_slot3",
        zh: "武器槽#3",
        en: "Weapon Slot #3",
    },
    Translation {
        key: "zwt.mainpage.keybind.slot3",
        zh: "武器槽#3绑定",
        en: "Weapon Slot #3",
    },
    Translation {
        key: "zwt.message.hot_load_failed",
        zh: "热读取失败（保持当前配置，稍后重试）: {}",
        en: "Hot-load failed (keeping current config, will retry): {}",
    },
    Translation {
        key: "zwt.mainpage.field.inventory",
        zh: "近战武器槽绑定",
        en: "Melee Slot Binding",
    },
    Translation {
        key: "zwt.mainpage.keybind.inventory",
        zh: "近战武器槽绑定",
        en: "Melee Slot Binding",
    },
    Translation {
        key: "zwt.message.default_config_generation_failed",
        zh: "生成默认配置失败: {}",
        en: "Failed to generate default config: {}",
    },
    Translation {
        key: "zwt.preset.error.non_list_item",
        zh: "第 {} 行: config 列表中出现非列表项 {}",
        en: "line {}: non-list item in config list {}",
    },
    Translation {
        key: "zwt.preset.error.duplicate_config",
        zh: "第 {} 行: 出现重复的 config 键",
        en: "line {}: duplicate config key",
    },
    Translation {
        key: "zwt.preset.error.unrecognized_config",
        zh: "第 {} 行: 无法识别的配置 {}，预期为 config 文件列表",
        en: "line {}: unrecognized config {}, expected a config file list",
    },
    Translation {
        key: "zwt.preset.error.inline_list_unclosed",
        zh: "第 {} 行: 流式列表未闭合 (缺少 ])",
        en: "line {}: inline list not closed (missing ])",
    },
    Translation {
        key: "zwt.message.bind_failed",
        zh: "绑定失败: {} 已被 {} 使用",
        en: "Bind failed: {} already used by {}",
    },
    Translation {
        key: "zwt.message.auto_save_failed",
        zh: "自动保存失败: {}",
        en: "Auto-save failed: {}",
    },
    Translation {
        key: "zwt.message.auto_load_failed",
        zh: "自动加载 zwtcfg.json 失败: {}",
        en: "Failed to auto-load zwtcfg.json: {}",
    },
    Translation {
        key: "zwt.message.preset_restore_failed",
        zh: "自动恢复预设失败（跳过）: {}",
        en: "Auto-restore preset failed (skipped): {}",
    },
    Translation {
        key: "zwt.message.mouse_button_unknown",
        zh: "该鼠标键无法识别（支持左/右/中键和 MB4/MB5 侧键）",
        en: "That mouse button isn't recognised (left/right/middle and MB4/MB5 are supported)",
    },
    Translation {
        key: "zwt.message.load_failed",
        zh: "读取失败: {}",
        en: "Load failed: {}",
    },
    Translation {
        key: "zwt.message.preset_read_failed",
        zh: "读取预设文件失败: {}",
        en: "Failed to read preset file: {}",
    },
    Translation {
        key: "zwt.mainpage.action.load",
        zh: "读取配置",
        en: "Load Config",
    },
    Translation {
        key: "zwt.message.preset_parse_failed",
        zh: "预设文件语法/规范错误: {}",
        en: "Preset file syntax/spec error: {}",
    },
    Translation {
        key: "zwt.mainpage.action.preset",
        zh: "载入预设",
        en: "Load Preset",
    },
    Translation {
        key: "zwt.mainpage.action.website",
        zh: "在线帮助",
        en: "Online Help",
    },
    Translation {
        key: "zwt.message.website_opened",
        zh: "已在浏览器打开在线帮助",
        en: "Opened online help in your browser",
    },
    Translation {
        key: "zwt.message.website_open_failed",
        zh: "打开在线帮助失败: {}",
        en: "Failed to open online help: {}",
    },
    Translation {
        key: "zwt.message.preset_load_failed",
        zh: "载入预设失败: {}",
        en: "Preset load failed: {}",
    },
    Translation {
        key: "zwt.dialog.load_preset",
        zh: "载入预设配置",
        en: "Load Preset Config",
    },
    Translation {
        key: "zwt.message.quick_switch",
        zh: "速切: {}/{} -> {}",
        en: "Quick-switch: {}/{} -> {}",
    },
    Translation {
        key: "zwt.message.quick_switch_failed",
        zh: "速切失败: 预设中所有配置均无效",
        en: "Quick-switch failed: all preset configs are invalid",
    },
    Translation {
        key: "zwt.mainpage.keybind.quick_switch",
        zh: "速切配置绑定",
        en: "Preset Switch Binding",
    },
    Translation {
        key: "zwt.message.config_deleted",
        zh: "配置文件 {} 已被删除（保持当前配置）",
        en: "Config file {} was deleted (keeping current config)",
    },
    Translation {
        key: "zwt.common.hold",
        zh: "长按",
        en: "Hold",
    },
    Translation {
        key: "zwt.message.interval_zero",
        zh: "间隔不能为 0，请输入一个正整数（单位 ms）",
        en: "Interval cannot be 0; enter a positive integer (ms)",
    },
    Translation {
        key: "zwt.common.default_config",
        zh: "默认配置",
        en: "default config",
    },
    Translation {
        key: "zwt.message.language_switched_zh",
        zh: "语言已切换为中文",
        en: "Language switched to Chinese",
    },
    Translation {
        key: "zwt.message.language_switched_en",
        zh: "语言已切换为英文",
        en: "Language switched to English",
    },
];

static LANG: AtomicU8 = AtomicU8::new(1);

thread_local! {
    static TEST_OVERRIDE: Cell<Option<Lang>> = const { Cell::new(None) };
}

fn translations() -> &'static HashMap<&'static str, &'static Translation> {
    static INDEX: OnceLock<HashMap<&'static str, &'static Translation>> = OnceLock::new();
    INDEX.get_or_init(|| {
        TRANSLATIONS
            .iter()
            .map(|translation| (translation.key, translation))
            .collect()
    })
}

impl Lang {
    #[inline]
    pub fn get() -> Self {
        TEST_OVERRIDE.with(|test| match test.get() {
            Some(lang) => lang,
            None => {
                if LANG.load(Ordering::Relaxed) == 0 {
                    Lang::Zh
                } else {
                    Lang::En
                }
            }
        })
    }

    #[inline]
    pub fn set(self) {
        let value = if self == Lang::Zh { 0 } else { 1 };
        TEST_OVERRIDE.with(|test| {
            if test.get().is_some() {
                test.set(Some(self));
            } else {
                LANG.store(value, Ordering::Relaxed);
            }
        });
    }

    #[cfg(test)]
    #[inline]
    pub fn test_set(self) {
        TEST_OVERRIDE.with(|test| test.set(Some(self)));
    }

    #[cfg(test)]
    #[inline]
    pub fn test_clear() {
        TEST_OVERRIDE.with(|test| test.set(None));
    }

    #[inline]
    pub fn other(self) -> Self {
        match self {
            Lang::Zh => Lang::En,
            Lang::En => Lang::Zh,
        }
    }

    #[inline]
    pub fn toggle() -> Self {
        let new = Lang::get().other();
        new.set();
        new
    }
}

#[inline]
pub fn tr(key: &'static str) -> &'static str {
    let Some(translation) = translations().get(key).copied() else {
        return key;
    };
    match Lang::get() {
        Lang::Zh => translation.zh,
        Lang::En => translation.en,
    }
}

pub fn fmt(key: &'static str, args: &[String]) -> String {
    let template = tr(key);
    if args.is_empty() {
        return template.to_string();
    }
    let mut out =
        String::with_capacity(template.len() + args.iter().map(String::len).sum::<usize>() + 8);
    let mut rest = template;
    let mut index = 0;
    while let Some(position) = rest.find("{}") {
        out.push_str(&rest[..position]);
        if let Some(argument) = args.get(index) {
            out.push_str(argument);
        }
        index += 1;
        rest = &rest[position + 2..];
    }
    out.push_str(rest);
    out
}

#[macro_export]
macro_rules! tfmt {
    ($key:literal $(, $arg:expr)* $(,)?) => {
        {
            let args: Vec<String> = vec![$($arg.to_string()),*];
            $crate::core::lang::fmt($key, &args)
        }
    };
}

pub fn init() -> Option<Lang> {
    if let Ok(value) = std::env::var("ZWT_LANG")
        && let Some(lang) = parse_lang(&value)
    {
        lang.set();
        return Some(lang);
    }
    if let Some(lang) = parse_cli_lang() {
        lang.set();
        return Some(lang);
    }
    system_language().set();
    None
}

fn system_language() -> Lang {
    const PRIMARY_LANGUAGE_MASK: u16 = 0x03ff;
    const PRIMARY_LANGUAGE_CHINESE: u16 = 0x04;
    let language_id = unsafe { winapi::um::winnls::GetUserDefaultUILanguage() };
    if language_id & PRIMARY_LANGUAGE_MASK == PRIMARY_LANGUAGE_CHINESE {
        Lang::Zh
    } else {
        Lang::En
    }
}

fn parse_lang(value: &str) -> Option<Lang> {
    let normalized = value.trim().to_ascii_lowercase().replace('_', "-");
    if normalized == "zh"
        || normalized.starts_with("zh-")
        || normalized == "chinese"
        || normalized == "中文"
    {
        Some(Lang::Zh)
    } else if normalized == "en"
        || normalized.starts_with("en-")
        || normalized == "english"
        || normalized == "英文"
    {
        Some(Lang::En)
    } else {
        None
    }
}

fn parse_cli_lang() -> Option<Lang> {
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "--lang" || argument == "-lang" {
            if let Some(value) = arguments.next()
                && let Some(lang) = parse_lang(&value)
            {
                return Some(lang);
            }
        } else if let Some(value) = argument.strip_prefix("--lang=") {
            return parse_lang(value);
        } else if let Some(value) = argument.strip_prefix("--lang:") {
            return parse_lang(value);
        }
    }
    None
}

#[cfg(test)]
#[path = "../tests/test_lang.rs"]
mod tests;
