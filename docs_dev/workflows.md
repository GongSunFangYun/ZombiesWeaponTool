---
title: Workflow
description: ZombiesWeaponTool interface controls, bindings, execution behavior and runtime states.
order: 2
---

# Workflow

This page explains the interface, bindings and timing settings, operation buttons, execution behavior and runtime states. For configuration structure and file handling, see [Configuration Files and Presets](./configuration.md).

## Interface controls

ZombiesWeaponTool follows the interaction conventions used by most terminal applications. The interface works like a guided form: most actions start by moving focus to the target field and pressing Enter.

| Input | Action |
| --- | --- |
| `Tab` | Move focus forward through the fields in order |
| `Shift+Tab` | Move focus backward through the fields in order |
| `↑` `↓` `←` `→` | Move focus to the nearest field in that visual direction |
| `Enter` | Capture a binding, edit a number, switch a setting or run the current operation |
| `Esc` | Cancel key capture or numeric editing |
| `Ctrl+Q` | Stop all automation and quit the program |

### Editing values

Move focus to a numeric field and press Enter to begin editing. Type the new value and press Enter again to submit it. Press Esc to discard the change.

The base switch delay and base shoot delay must be greater than zero. Every timing value has an upper limit of 600000 milliseconds.

### Capturing bindings

Move focus to a binding field and press Enter, then press the target keyboard key or mouse button. The binding is saved immediately.

While binding mode is active, input is handled by the interface and does not trigger the macro. Press Esc to leave binding mode and keep the previous binding.

If the captured binding is already used by another field, the program swaps the two bindings. For example, if Quick Attack uses `MB5` and Quick Block uses `MB4`, assigning `MB4` to Quick Attack automatically moves Quick Block to `MB5`. If the resulting configuration is invalid, the change is rejected and the reason is shown.

### Quitting the program

Use `Ctrl+Q` to quit ZombiesWeaponTool. All automation stops when the program exits.

## Key bindings

| Field | Default | Purpose |
| --- | --- | --- |
| Weapon slot 1 | `2` | Inventory key used by slot A in the execution set |
| Weapon slot 2 | `3` | Inventory key used by slot B in the execution set |
| Weapon slot 3 | `4` | Inventory key used by slot C in the execution set |
| Macro Binding | `LALT` | Start or stop the weapon-switch and shoot macro |
| Preset Switch Binding | `RALT` | Advance to the next valid preset configuration |
| Quick Block Binding | `MB4` | Start or end block according to the selected quick block mode |
| Quick Attack Binding | `MB5` | Run one quick attack sequence |
| Melee Slot Binding | `1` | Select the melee weapon slot before quick block or quick attack |

MB1 can be used for binding fields, but not for weapon-slot or melee-slot fields. The quick attack binding can be left empty only by editing the JSON file directly.

::: warning Binding conflicts
Weapon-slot bindings and other bindings must not conflict with each other. The melee slot binding must not equal the macro, preset switch, quick block or quick attack binding. Duplicate input captured in the interface triggers an automatic swap; manual JSON edits must still keep every binding unique.
:::

## Timing and mode settings

| Setting | Default | Meaning |
| --- | --- | --- |
| Execution mode | `toggle` | Toggle starts or stops the macro on each press. Hold runs the macro while the macro binding is held and stops when released |
| Execution set | `ABC` | Weapon-slot order used by the macro. Enter one to three unique characters from A, B and C, such as `A`, `BA` or `ACB` |
| Random Order | `Off` | Randomize the selected weapon slots at the start of each round |
| Base Switch Delay | `120` | Base delay between weapon-slot inputs in milliseconds |
| Switch Delay Offset | `20` | Random variation added to or subtracted from each switch delay in milliseconds |
| Base Shoot Delay | `75` | Base delay between right-click inputs in milliseconds |
| Shoot Delay Offset | `10` | Random variation added to or subtracted from each shoot delay in milliseconds |
| Quick Block Mode | `toggle` | Toggle uses separate presses to start and end block. Hold keeps block active while the binding is held |
| Quick Attack Pre-Hit Delay | `100` | Delay after selecting the melee weapon slot before the left click. The runtime cap is 1000 milliseconds |
| Quick Attack Post-Hit Recovery | `50` | Delay after the left click before restoring the previous macro state |

The effective random offset never exceeds the base delay. The switch and shoot base delays cannot be zero.

## Operation buttons

| Button | Result |
| --- | --- |
| Export config | Write the current configuration to a JSON file without changing the active configuration file |
| Load config | Validate a JSON file and make it the active configuration |
| Load preset | Validate a YAML preset and load its first valid configuration |
| Online help | Open this help page in the default browser |
| Switch language | Switch the program language between Simplified Chinese and English |

For JSON fields, preset paths and automatic saving, see [Configuration Files and Presets](./configuration.md).

## Execution behavior

### Weapon-switch and shoot macro

Pressing the macro binding starts two independent schedules. One switches weapon slots, while the other delivers right-click input. Weapon slots advance according to the order and number of entries in the execution set. When Random Order is enabled, the selected slots are randomized again at the start of each round.

| Random Order | Execution set | Possible first 12 weapon switches |
| --- | --- | --- |
| On | `ABC` | `BACACBCBBCBA` |
| Off | `ABC` | `ABCABCABCABC` |

### Quick block

Quick block pauses the macro and follows this cycle: tap the melee weapon slot binding, hold the right mouse button, release it when block ends, then restore the previous running state.

| Quick Block Mode | Behavior |
| --- | --- |
| `toggle` | Press once to start block and press again to end it |
| `hold` | Keep block active while the Quick Block Binding is held and cancel it when released |

### Quick attack

Quick attack temporarily pauses the macro and follows this cycle: tap the melee weapon slot binding, wait for the pre-hit delay, click the left mouse button once, wait for the post-hit recovery delay, then restore the previous running state.

The pre-hit delay gives the game time to switch to the melee weapon slot. The post-hit recovery delay prevents the macro from immediately resuming weapon switching and right-click output after the attack. The runtime cap for the pre-hit delay is 1000 milliseconds.

A quick attack triggered during block is ignored because the game does not allow both actions at once. An execution request made during block is kept queued and starts after block ends.

## Runtime states

The status line displays only one current state at a time.

| State | Color | Meaning |
| --- | --- | --- |
| <span class="status-stop">○ Stopped</span> | Red | No macro, block or quick attack is active |
| <span class="status-run">● Running</span> | Green | The weapon-switch and shoot macro is running |
| <span class="status-attack">● Quick attack</span> | Blue | A quick attack sequence is in progress |
| <span class="status-block">● Blocking</span> | Yellow | Block is active and macro input is paused |

After a preset is loaded, the status line lists its entries. The current entry is highlighted, and invalid entries are shown in red. For abnormal states, see [Troubleshooting](./troubleshooting.md).
