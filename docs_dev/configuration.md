---
title: Configuration Files and Presets
description: ZombiesWeaponTool JSON configuration fields and YAML preset path rules.
order: 4
---

# Configuration Files and Presets

This page covers the three kinds of data used by ZombiesWeaponTool: JSON configurations for concrete settings, YAML presets that list multiple configurations, and the `.zwt` session file that remembers the last used location. For bindings and execution behavior, see [Workflow](./workflows.md).

| File | Purpose |
| --- | --- |
| `zwtcfg.json` or a custom JSON file | Stores the active bindings, delays and mode settings |
| YAML preset | Stores a list of JSON configuration paths for preset switching |
| `.zwt` | Stores the last configuration, preset position and interface language |

## JSON configuration

The active configuration is stored in a JSON file. Missing fields use their default values, and edits made in the interface are written back to the active file.

| JSON key | Default | Meaning |
| --- | --- | --- |
| `weapon_slot_1` | `"2"` | Key binding for weapon slot A |
| `weapon_slot_2` | `"3"` | Key binding for weapon slot B |
| `weapon_slot_3` | `"4"` | Key binding for weapon slot C |
| `execution_hotkey` | `"LALT"` | Key used for the macro binding |
| `router_hotkey` | `"RALT"` | Key used to switch preset entries |
| `block_hotkey` | `"MB4"` | Key used for the quick block binding |
| `inventory_hotkey` | `"1"` | Melee weapon slot selected before quick block and quick attack |
| `quick_attack_hotkey` | `"MB5"` | Key used for the quick attack binding |
| `quick_attack_equip` | `100` | Quick attack pre-hit delay |
| `quick_attack_recover` | `50` | Quick attack post-hit recovery delay |
| `execution_order` | `"ABC"` | Weapon-slot order used by the macro |
| `execution_mode` | `"toggle"` | Macro trigger mode, `hold` or `toggle` |
| `random_execution` | `false` | Whether selected weapon slots are randomized each round |
| `block_mode` | `"toggle"` | Quick block mode, `hold` or `toggle` |
| `switch_interval` | `120` | Base switch delay |
| `switch_interval_offset` | `20` | Switch delay offset |
| `shoot_interval` | `75` | Base shoot delay |
| `shoot_interval_offset` | `10` | Shoot delay offset |

The following is a sample configuration file:

```json
{
  "weapon_slot_1": "2",
  "weapon_slot_2": "3",
  "weapon_slot_3": "4",
  "execution_hotkey": "LALT",
  "router_hotkey": "RALT",
  "block_hotkey": "MB4",
  "inventory_hotkey": "1",
  "quick_attack_hotkey": "MB5",
  "quick_attack_equip": 100,
  "quick_attack_recover": 50,
  "execution_order": "ABC",
  "execution_mode": "toggle",
  "random_execution": false,
  "block_mode": "toggle",
  "switch_interval": 120,
  "switch_interval_offset": 20,
  "shoot_interval": 75,
  "shoot_interval_offset": 10
}
```

The execution set can contain only A, B and C. Each character may appear at most once, and the finished string must contain one to three characters.

## YAML preset files

A preset file uses YAML and contains a `config` list, each item points to a JSON configuration.

```yaml
config:
  - "C:\Users\bilis\Desktop\1.json"
  - "../main.json"
  - "configs/second.json"
```

| Rule | Details |
| --- | --- |
| Relative paths | Resolve from the directory that contains the preset YAML. Parent references such as ../ are supported |
| Absolute paths | Point to an exact JSON file on disk. Windows drive paths and UNC paths are supported |
| Quotation | Quote paths that contain spaces or Windows backslashes |
| Invalid entries | Missing files and invalid JSON are marked in the YAML and skipped during quick-switch |
| First load | Opening a preset loads its first valid configuration |
| Quick-switch | The hotkey advances to the next valid entry and returns to the beginning after the last one |

::: warning Invalid entries
Invalid preset entries remain visible in the status line so missing or broken configuration files are easy to locate.
:::

## Session memory

Session information is stored in a `.zwt` JSON file under the user profile directory. `%USERPROFILE%` normally resolves to `C:/Users/<username>`. The program records the following data:

| Data | Purpose |
| --- | --- |
| Last configuration | Restore the most recently used JSON configuration file |
| Last preset | Restore the most recently loaded YAML preset |
| Preset position | Restore the current entry in the preset list |
| Interface language | Restore the previously selected program language |

If the previous configuration is unavailable, the program falls back to the first valid entry in the preset. If the preset is unavailable too, it uses `zwtcfg.json` from the working directory. If that file does not exist either, a default configuration is generated automatically.

## Automatic saving and external edits

Changing a binding, numeric value or mode writes the change to the active JSON file immediately. The active configuration also accepts external edits. A valid external change is loaded while the program is running.

If an external edit is invalid, the program keeps the current settings and keeps trying to read a valid file. If an invalid external edit is followed by a save inside the interface, the program first attempts to create a `.bak` copy before replacing the active configuration file.

If the configuration keeps reloading or a preset entry is skipped, see [Troubleshooting](./troubleshooting.md).
