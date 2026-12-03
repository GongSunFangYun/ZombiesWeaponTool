use super::keymap;
use super::lang::tr;
use crate::tfmt;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

pub const MAX_INTERVAL_MS: u64 = 600_000;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ExecutionMode {
    #[serde(rename = "hold")]
    Hold,
    #[serde(rename = "toggle")]
    #[default]
    Toggle,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    #[serde(rename = "weapon_slot_1")]
    pub weapon_slot1: String,
    #[serde(rename = "weapon_slot_2")]
    pub weapon_slot2: String,
    #[serde(rename = "weapon_slot_3")]
    pub weapon_slot3: String,
    #[serde(rename = "execution_hotkey")]
    pub execution_hotkey: String,
    #[serde(rename = "router_hotkey")]
    pub router_hotkey: String,
    #[serde(rename = "block_hotkey")]
    pub block_hotkey: String,
    #[serde(rename = "inventory_hotkey")]
    pub inventory_hotkey: String,
    #[serde(rename = "quick_attack_hotkey", default = "String::new")]
    pub quick_attack_hotkey: String,
    #[serde(rename = "quick_attack_equip")]
    pub quick_attack_equip_ms: u64,
    #[serde(rename = "quick_attack_recover")]
    pub quick_attack_recover_ms: u64,
    #[serde(rename = "execution_order")]
    pub execution_order: String,
    #[serde(rename = "execution_mode")]
    pub execution_mode: ExecutionMode,
    #[serde(rename = "random_execution")]
    pub random_execution: bool,
    #[serde(rename = "block_mode")]
    pub block_mode: ExecutionMode,
    #[serde(rename = "switch_interval")]
    pub weapon_switch_interval_ms: u64,
    #[serde(rename = "switch_interval_offset")]
    pub weapon_switch_interval_offset_ms: u64,
    #[serde(rename = "shoot_interval")]
    pub shoot_interval_ms: u64,
    #[serde(rename = "shoot_interval_offset")]
    pub shoot_interval_offset_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            weapon_slot1: "2".to_string(),
            weapon_slot2: "3".to_string(),
            weapon_slot3: "4".to_string(),
            execution_hotkey: "LALT".to_string(),
            router_hotkey: "RALT".to_string(),
            block_hotkey: "MB4".to_string(),
            inventory_hotkey: "1".to_string(),
            quick_attack_hotkey: "MB5".to_string(),
            quick_attack_equip_ms: 100,
            quick_attack_recover_ms: 50,
            execution_order: "ABC".to_string(),
            execution_mode: ExecutionMode::Toggle,
            random_execution: false,
            block_mode: ExecutionMode::Toggle,
            weapon_switch_interval_ms: 120,
            weapon_switch_interval_offset_ms: 20,
            shoot_interval_ms: 75,
            shoot_interval_offset_ms: 10,
        }
    }
}

impl Config {
    pub fn normalize(&mut self) {
        for b in [
            &mut self.weapon_slot1,
            &mut self.weapon_slot2,
            &mut self.weapon_slot3,
            &mut self.execution_hotkey,
            &mut self.router_hotkey,
            &mut self.block_hotkey,
            &mut self.inventory_hotkey,
            &mut self.quick_attack_hotkey,
        ] {
            *b = keymap::normalize_binding(b);
        }
        self.execution_order = self.execution_order.trim().to_ascii_uppercase();
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.shoot_interval_ms == 0 {
            return Err(tr("zwt.config.error.shoot_interval_zero").into());
        }
        if self.weapon_switch_interval_ms == 0 {
            return Err(tr("zwt.config.error.switch_interval_zero").into());
        }
        for (key, v) in [
            ("switch_interval", self.weapon_switch_interval_ms),
            (
                "switch_interval_offset",
                self.weapon_switch_interval_offset_ms,
            ),
            ("shoot_interval", self.shoot_interval_ms),
            ("shoot_interval_offset", self.shoot_interval_offset_ms),
            ("quick_attack_equip", self.quick_attack_equip_ms),
            ("quick_attack_recover", self.quick_attack_recover_ms),
        ] {
            if v > MAX_INTERVAL_MS {
                return Err(tfmt!(
                    "zwt.config.error.interval_too_large",
                    key,
                    MAX_INTERVAL_MS,
                    v
                ));
            }
        }
        if self.execution_order.is_empty() || self.execution_order.len() > 3 {
            return Err(tfmt!("zwt.config.error.order_length", self.execution_order));
        }
        let mut seen = [false; 3];
        for b in self.execution_order.bytes() {
            let idx = match b {
                b'A' => 0usize,
                b'B' => 1,
                b'C' => 2,
                other => {
                    return Err(tfmt!("zwt.config.error.order_invalid", other as char));
                }
            };
            if seen[idx] {
                return Err(tfmt!("zwt.config.error.order_duplicate", b as char));
            }
            seen[idx] = true;
        }

        let triggers: [(&str, &str); 7] = [
            ("weapon_slot_1", &self.weapon_slot1),
            ("weapon_slot_2", &self.weapon_slot2),
            ("weapon_slot_3", &self.weapon_slot3),
            ("execution_hotkey", &self.execution_hotkey),
            ("router_hotkey", &self.router_hotkey),
            ("block_hotkey", &self.block_hotkey),
            ("quick_attack_hotkey", &self.quick_attack_hotkey),
        ];
        let inventory = ("inventory_hotkey", self.inventory_hotkey.as_str());
        for (key, v) in triggers.iter().chain(std::iter::once(&inventory)) {
            if !v.is_empty() && !keymap::is_valid_binding(v) {
                return Err(tfmt!("zwt.config.error.binding_unknown", key, v));
            }
        }
        for (i, (ka, va)) in triggers.iter().enumerate() {
            if va.is_empty() {
                continue;
            }
            for (kb, vb) in triggers.iter().skip(i + 1) {
                if va == vb {
                    return Err(tfmt!("zwt.config.error.binding_duplicate", ka, kb, va));
                }
            }
        }
        let hotkeys = &triggers[3..];
        for (k, v) in hotkeys {
            if v.is_empty() {
                continue;
            }
            if *v == inventory.1 {
                return Err(tfmt!("zwt.config.error.inventory_self_trigger", k, v));
            }
        }
        Ok(())
    }
}

pub fn save_to_path(cfg: &Config, path: &Path) -> io::Result<()> {
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| io::Error::other(tfmt!("zwt.config.error.serialize", e)))?;
    fs::write(path, json)
}

pub fn load_from_path(path: &Path) -> Result<Config, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut cfg: Config = serde_json::from_str(text).map_err(|e| e.to_string())?;
    cfg.normalize();
    cfg.validate()?;
    Ok(cfg)
}
#[cfg(test)]
#[path = "../tests/test_config.rs"]
mod tests;
