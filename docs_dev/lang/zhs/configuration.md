---
title: 配置文件与逻辑设定
description: ZombiesWeaponTool 的JSON配置字段与YAML预设路径规则。
order: 4
---

# 配置文件与逻辑设定

本页集中说明ZombiesWeaponTool使用的三类数据：保存具体参数的JSON配置、列出多个配置的YAML预设，以及记录上次使用位置的`.zwt`会话文件。绑定与执行方式见[业务逻辑与界面交互](./workflows.md)。

| 文件 | 作用 |
| --- | --- |
| `zwtcfg.json`或自定义JSON | 保存当前使用的全部绑定、延迟与状态参数 |
| YAML预设文件 | 保存多个JSON配置的路径列表，供速切配置使用 |
| `.zwt` | 记录上次配置、预设位置和界面语言，由程序自动维护 |

## JSON配置文件

当前配置以JSON文件保存，缺失字段会使用默认值，界面中的修改会写回当前配置文件。

| JSON键 | 默认值 | 含义 |
| --- | --- | --- |
| `weapon_slot_1` | `"2"` | 武器槽A的按键绑定 |
| `weapon_slot_2` | `"3"` | 武器槽B的按键绑定 |
| `weapon_slot_3` | `"4"` | 武器槽C的按键绑定 |
| `execution_hotkey` | `"LALT"` | 执行宏绑定的按键 |
| `router_hotkey` | `"RALT"` | 切换预设条目的按键 |
| `block_hotkey` | `"MB4"` | 快速格挡绑定的按键 |
| `inventory_hotkey` | `"1"` | 快速格挡和快速攻击前选择的近战武器槽 |
| `quick_attack_hotkey` | `"MB5"` | 快速攻击绑定的按键 |
| `quick_attack_equip` | `100` | 快速攻击前等待延迟 |
| `quick_attack_recover` | `50` | 快速攻击后恢复延迟 |
| `execution_order` | `"ABC"` | 宏循环使用的武器槽顺序 |
| `execution_mode` | `"toggle"` | 宏触发方式，可选`hold`或`toggle` |
| `random_execution` | `false` | 每轮是否随机打乱已选择的武器槽 |
| `block_mode` | `"toggle"` | 快速格挡执行方式，可选`hold`或`toggle` |
| `switch_interval` | `120` | 切枪基础延迟 |
| `switch_interval_offset` | `20` | 切枪延迟偏移量 |
| `shoot_interval` | `75` | 射击基础延迟 |
| `shoot_interval_offset` | `10` | 射击延迟偏移量 |

下为示例配置文件内容：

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

执行集合只能包含A、B、C，每个字符最多出现一次，最终长度必须为1至3。

## YAML预设文件

预设文件使用YAML格式，包含一个`config`列表，每一项指向一个JSON配置。

```yaml
config:
  - "C:\Users\bilis\Desktop\1.json"
  - "../main.json"
  - "configs/second.json"
```

| 规则 | 说明 |
| --- | --- |
| 相对路径 | 以预设YAML所在目录为基准，并支持使用../返回上级目录 |
| 绝对路径 | 精确指定磁盘上的JSON文件，支持Windows盘符路径和UNC路径 |
| 引号 | 路径包含空格或Windows反斜杠时建议使用引号包裹 |
| 无效条目 | 文件不存在或JSON无效的条目会在YAML中被标记，并在速切时跳过 |
| 首次载入 | 打开预设时会载入第一个有效配置 |
| 速切 | 热键会进入下一个有效条目，到达末尾后回到开头 |

::: warning 无效条目
无效的预设条目会继续显示在状态行中，方便定位缺失或损坏的配置文件。
:::

## 会话记忆

会话信息保存在用户目录的`.zwt` JSON文件中。`%USERPROFILE%`通常对应`C:/Users/<用户名>`。程序会记录以下内容：

| 数据 | 用途 |
| --- | --- |
| 上次配置 | 恢复最近使用的JSON配置文件 |
| 上次预设 | 恢复最近载入的YAML预设 |
| 预设位置 | 恢复预设列表中的当前条目 |
| 界面语言 | 恢复上次选择的程序语言 |

如果上次配置不可用，程序会回退到预设中的第一个有效条目。如果预设也不可用，则使用当前目录的`zwtcfg.json`。如果连`zwtcfg.json`都不存在，程序会自动生成默认配置。

## 自动保存与外部修改

修改按键、数值或状态后，程序会立即写入当前JSON配置文件。当前配置也会接受外部修改，运行期间发现有效修改时会自动加载。

外部修改无效时，程序会保留当前设置，并持续尝试读取有效文件。如果外部修改无效后在界面中保存，程序会尝试先创建`.bak`副本，再替换当前配置文件。

如果配置文件持续重新读取或预设条目被跳过，请参阅[常见问题](./troubleshooting.md)。
