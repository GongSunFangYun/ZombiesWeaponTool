# ZombiesWeaponTool

[![GitHub release](https://img.shields.io/github/v/release/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()
[![Downloads](https://img.shields.io/github/downloads/GongSunFangYun/ZombiesWeaponTool/total?style=flat-square)]()
[![Stars](https://img.shields.io/github/stars/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()
[![Forks](https://img.shields.io/github/forks/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()
[![Issues](https://img.shields.io/github/issues/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()
[![License](https://img.shields.io/github/license/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()

A Windows terminal macro controller for repeatable weapon switching, right-click output, quick blocking and quick attacks. It was built for the Zombies minigame on the Hypixel Minecraft server, with a focus on reducing the mental load of repeated input so players can spend more attention on movement, positioning and decisions.

Current version: `1.3.0`

[简体中文](README_ZHS.md) | [Online help](https://zombiesweapontool.dpdns.org) | [Latest release](https://github.com/GongSunFangYun/ZombiesWeaponTool/releases/latest)

![ZombiesWeaponTool English interface](docs_dev/assets/software_eng.png)

## What it does

- Switches the configured weapon slots on an independent schedule.
- Clicks the right mouse button at a separate configured rhythm.
- Supports hold and toggle execution modes.
- Supports fixed or randomized weapon-slot order.
- Provides quick blocking without leaving the previous macro state behind.
- Provides one-shot quick attacks with configurable pre-hit and recovery delays.
- Switches between multiple JSON configurations through a YAML preset list.
- Saves edits automatically and reloads valid external changes while running.
- Provides Simplified Chinese and English interfaces.

## Requirements

- Windows 10 or Windows 11.
- Windows Terminal, WezTerm, Alacritty or another terminal that supports ANSI output and alternate-screen mode.
- A mouse and keyboard that expose the side buttons through standard Windows XBUTTON events if you want to use `MB4` or `MB5`.

## Quick start

1. Download the latest build from the [releases page](https://github.com/GongSunFangYun/ZombiesWeaponTool/releases/latest).
2. Launch the executable from Windows Terminal or double-click it.
3. Set the weapon-slot, melee-slot and macro bindings to match the game.
4. Set the base switch delay, base shoot delay and their offsets.
5. Test the macro binding in a safe window before using it in the game.
6. For detailed setup and troubleshooting, open the [online help](https://zombiesweapontool.dpdns.org).

## Interface controls

| Input | Action |
| --- | --- |
| `Tab` | Move focus forward through the fields in order |
| `Shift+Tab` | Move focus backward through the fields in order |
| `Arrow keys` | Move focus to the nearest field in that visual direction |
| `Enter` | Capture a binding, edit a value, switch a setting or run an operation |
| `Esc` | Cancel binding capture or numeric editing |
| `Ctrl+Q` | Stop all automation and quit the program |

When a binding is captured, the next key or mouse button is assigned immediately. If that input is already used by another field, the interface swaps the two bindings automatically. If the resulting configuration is invalid, the change is rejected and the reason is shown.

## Default bindings

| Field | Default | Purpose |
| --- | --- | --- |
| Weapon slot 1 | `2` | Inventory key used by slot A |
| Weapon slot 2 | `3` | Inventory key used by slot B |
| Weapon slot 3 | `4` | Inventory key used by slot C |
| Macro Binding | `LALT` | Start or stop the weapon-switch and shoot macro |
| Preset Switch Binding | `RALT` | Advance to the next valid preset configuration |
| Quick Block Binding | `MB4` | Start or end quick blocking |
| Quick Attack Binding | `MB5` | Run one quick attack |
| Melee Slot Binding | `1` | Select the melee weapon slot before quick block or quick attack |

`MB1` is accepted only for hotkey-style bindings. It is not accepted for weapon-slot or melee-slot fields.

## Timing and modes

| Setting | Default | Meaning |
| --- | --- | --- |
| Execution mode | `toggle` | Toggle starts or stops the macro on each press. Hold runs while the macro binding is held |
| Execution set | `ABC` | Weapon slots and order used by the macro. Use one to three unique characters from A, B and C |
| Random Order | `Off` | Randomize the selected weapon slots at the start of each round |
| Base Switch Delay | `120 ms` | Base delay between weapon-slot inputs |
| Switch Delay Offset | `20 ms` | Random amount added to or subtracted from each switch delay |
| Base Shoot Delay | `75 ms` | Base delay between right-click inputs |
| Shoot Delay Offset | `10 ms` | Random amount added to or subtracted from each shoot delay |
| Quick Block Mode | `toggle` | Toggle uses separate presses to start and end block. Hold keeps block active while the binding is held |
| Quick Attack Pre-Hit Delay | `100 ms` | Delay after selecting the melee slot before the left click. The runtime cap is 1000 ms |
| Quick Attack Post-Hit Recovery | `50 ms` | Delay after the left click before restoring the previous macro state |

The effective offset never exceeds the base delay. The base switch delay and base shoot delay must be greater than zero. Timing values are capped at `600000 ms`.

## Execution behavior

### Weapon-switch and shoot macro

The macro uses two independent schedules. One schedule taps the next weapon-slot binding. The other taps the right mouse button. Weapon slots advance according to the execution set. When Random Order is enabled, the selected slots are shuffled again at the start of each round.

### Quick block

Quick block pauses macro input, taps the melee weapon slot binding, holds the right mouse button and then restores the previous running state when block ends.

| Mode | Behavior |
| --- | --- |
| `toggle` | Press once to start block and press again to end it |
| `hold` | Keep block active while the Quick Block Binding is held |

### Quick attack

Quick attack temporarily pauses the macro, taps the melee weapon slot binding, waits for the pre-hit delay, clicks the left mouse button once, waits for the post-hit recovery delay and then restores the previous running state.

Quick attacks are ignored while blocking. An execution request made during blocking is kept queued and starts after block ends.

## Status indicators

| State | Color | Meaning |
| --- | --- | --- |
| `○ Stopped` | Red | No macro, quick block or quick attack is active |
| `● Running` | Green | The weapon-switch and shoot macro is running |
| `● Quick attack` | Blue | A quick attack is in progress |
| `● Blocking` | Yellow | Quick block is active and macro input is paused |

When a preset is loaded, the status line lists its entries. The active entry is highlighted and invalid entries are shown in red.

## Configuration file

The active configuration is a JSON file. Missing fields use their default values, and edits made in the interface are written back immediately.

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

The execution set can contain only `A`, `B` and `C`. Each character may appear at most once, and the final length must be between one and three characters.

## Preset file

A preset is a YAML file containing a `config` list. Each item points to a JSON configuration. Relative paths resolve from the directory containing the YAML file. Absolute paths are used exactly as written.

```yaml
config:
  - "zwtcfg.json"
  - "../main.json"
  - "C:\Users\Public\Profiles\third.json"
```

When a preset is loaded, the first valid configuration becomes active. The Preset Switch Binding advances to the next valid entry and returns to the beginning after the last one. Invalid entries remain visible in the status line and are skipped.

## Saving and recovery

- Interface edits are saved to the active JSON file immediately.
- Valid external file changes are loaded while the program is running.
- Invalid external changes keep the current settings active while the program retries the file.
- If an invalid external change is followed by a save in the interface, the program tries to create a `.bak` copy first.
- Session data is stored in `%USERPROFILE%\.zwt` and records the last configuration, preset file, preset position and interface language.

If the last configuration is unavailable, the program falls back to the first valid preset entry and then to `zwtcfg.json` in the working directory. If `zwtcfg.json` does not exist, a default configuration is generated.

## Help and language

The online help is available at:

<https://zombiesweapontool.dpdns.org>

The program follows the system language on first launch and falls back to English when the language is unsupported. The interface can be switched between English and Simplified Chinese from the Operations area, and the choice is remembered in the session file.

The language can also be overridden at launch:

```powershell
ZombiesWeaponTool.exe --lang zh
ZombiesWeaponTool.exe --lang=en
$env:ZWT_LANG = "zh"
```

`zh` and `en` are case-insensitive. Common variants such as `zh-cn`, `zh_cn` and `en-us` are accepted.

## Build from source

```powershell
cargo run
cargo test
cargo clippy -- -D warnings
cargo build --release
```

The release executable is written to `target\release\ZombiesWeaponTool.exe`. The window title is shown as `ZombiesWeaponTool v1.3.0`.

## Documentation source

The VitePress documentation source is stored in `docs_dev`. Running `npm run docs:build` from that directory writes the GitHub Pages output to `docs`.

```powershell
cd docs_dev
npm install
npm run docs:dev
npm run docs:build
```

## Responsible use

This tool automates keyboard and mouse input. Such automation may conflict with a server's rules or terms of service. Check the rules that apply to Hypixel and any other server you use. Account bans, punishments and other losses caused by using this tool are the user's responsibility. The author and contributors accept no liability.

© GongSunFangYun | <https://github.com/GongSunFangYun/ZombiesWeaponTool>
