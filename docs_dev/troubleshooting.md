---
title: Troubleshooting
description: Troubleshooting for ZombiesWeaponTool hotkeys, configuration, presets and blocking.
order: 6
---

# Troubleshooting

## Global hotkeys do not respond

Confirm that the input listener is running, then check whether another program is intercepting the same key or mouse button. See [Key bindings](./workflows.md#key-bindings).

## The macro suddenly stops starting during play

Check whether block was left active and review the key bindings for conflicts. See [Execution behavior](./workflows.md#execution-behavior).

## The configuration keeps reloading

Check the JSON syntax and field types. When an external file fails to load, the program keeps the current settings and continues retrying. See [Automatic saving and external edits](./configuration.md#automatic-saving-and-external-edits).

## A preset entry is skipped

Confirm that the target JSON exists and passes validation. Relative paths resolve from the directory that contains the preset YAML. See [YAML preset files](./configuration.md#yaml-preset-files).

## The macro does not start during block

Execution requests made during block are queued and start only after block ends. Quick attack is not accepted during block. See [Quick block](./workflows.md#quick-block).

## Online help does not open

Confirm that Windows has a default browser configured and that the help page is reachable from the current network.

## Capturing a binding fails

If the captured input is already used by another field, the program swaps the bindings automatically. If the change still fails, check whether the swapped configuration is valid and whether the melee slot binding conflicts with the macro, preset switch, quick block or quick attack binding.

## The original configuration is missing after startup

The program restores the last used configuration first. If that file no longer exists, it tries the last loaded preset and finally falls back to `zwtcfg.json` in the working directory. See [Session memory](./configuration.md#session-memory).
