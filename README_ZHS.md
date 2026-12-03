# ZombiesWeaponTool

[![GitHub release](https://img.shields.io/github/v/release/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()
[![Downloads](https://img.shields.io/github/downloads/GongSunFangYun/ZombiesWeaponTool/total?style=flat-square)]()
[![Stars](https://img.shields.io/github/stars/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()
[![Forks](https://img.shields.io/github/forks/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()
[![Issues](https://img.shields.io/github/issues/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()
[![License](https://img.shields.io/github/license/GongSunFangYun/ZombiesWeaponTool?style=flat-square)]()

ZombiesWeaponTool是一个运行在Windows终端中的宏软件，面向Minecraft服务器Hypixel中的小游戏Zombies。它把切枪和右键连点拆成两条独立的调度，并提供快速格挡、快速攻击和多配置预设，让玩家不必反复执行相同的按键操作，从而把更多注意力留给走位、选点和临场判断。

当前版本：`1.3.0`

[English](README.md) | [在线帮助](https://zombiesweapontool.dpdns.org) | [最新发布版](https://github.com/GongSunFangYun/ZombiesWeaponTool/releases/latest)

![ZombiesWeaponTool中文界面](docs_dev/assets/software_chs.png)

## 功能概览

- 按独立时间表循环切换武器槽，并以另一条时间表执行右键连点。
- 支持切换和长按两种执行方式，也支持固定顺序和乱序执行。
- 快速格挡会暂停宏输入，并保持右键格挡，不丢失原来的运行状态。
- 快速攻击会在攻击前选择近战武器槽，并在攻击后恢复到原来的运行状态。
- 通过YAML预设管理多个JSON配置，预设支持相对路径和绝对路径。
- 修改会自动保存，运行期间也会读取有效的外部文件修改。
- 界面支持简体中文和英文，首次启动时跟随系统语言。

## 环境要求

- Windows 10或Windows 11。
- Windows Terminal、WezTerm、Alacritty或其他支持ANSI输出和备用屏幕的终端。
- 使用`MB4`或`MB5`时，鼠标和键盘驱动需要把侧键作为标准Windows XBUTTON事件上报。

## 快速开始

1. 从[最新发布版](https://github.com/GongSunFangYun/ZombiesWeaponTool/releases/latest)下载构建。
2. 使用Windows Terminal启动，或者直接双击可执行文件。
3. 把武器槽、近战武器槽和执行宏绑定设置为游戏内实际使用的按键。
4. 根据操作习惯设置切枪基础延迟、射击基础延迟及其偏移量。
5. 先在安全窗口测试热键与宏，再进入游戏使用。
6. 需要完整说明时，打开[在线帮助](https://zombiesweapontool.dpdns.org)。

## 界面操作

| 按键 | 作用 |
| --- | --- |
| `Tab` | 按顺序向前移动焦点 |
| `Shift+Tab` | 按顺序向后移动焦点 |
| `↑` `↓` `←` `→` | 按界面布局移动到视觉上最近的可聚焦字段 |
| `Enter` | 绑定按键、编辑数值、切换状态或执行当前操作 |
| `Esc` | 取消按键绑定或数值编辑，不会退出程序 |
| `Ctrl+Q` | 停止全部自动化操作并退出程序 |

绑定字段进入捕获状态后，下一次键盘按键或鼠标按钮输入会立即写入该字段。如果该输入已被其他字段使用，程序会自动交换两个字段的绑定；如果交换后的配置不合法，本次修改会被拒绝并显示原因。

## 默认绑定

| 项目 | 默认值 | 作用 |
| --- | --- | --- |
| 武器槽#1 | `2` | 执行集合中A槽使用的物品栏按键 |
| 武器槽#2 | `3` | 执行集合中B槽使用的物品栏按键 |
| 武器槽#3 | `4` | 执行集合中C槽使用的物品栏按键 |
| 执行宏绑定 | `LALT` | 启动或停止切枪与射击宏 |
| 速切配置绑定 | `RALT` | 切换到预设中的下一个有效配置 |
| 快速格挡绑定 | `MB4` | 启动或结束快速格挡 |
| 快速攻击绑定 | `MB5` | 执行一次快速攻击 |
| 近战武器槽绑定 | `1` | 在快速格挡或快速攻击前选择近战武器槽 |

`MB1`只能用于热键类绑定，不能用于武器槽或近战武器槽。`MB4`和`MB5`默认分配给快速格挡与快速攻击；如果鼠标侧键没有反应，请先确认按键未被其他绑定占用，并检查鼠标是否正常上报XBUTTON事件。

## 延迟与执行方式

| 设置项 | 默认值 | 含义 |
| --- | --- | --- |
| 执行方式 | 切换 | 切换模式下每次按下执行宏绑定会启动或停止宏；长按模式下按住执行宏绑定时运行，松开后停止 |
| 执行集合 | `ABC` | 宏使用的武器槽及顺序，可填写1至3个不重复的A、B或C |
| 乱序执行 | 关闭 | 每轮开始时随机打乱执行集合中的武器槽顺序 |
| 切枪基础延迟 | `120 ms` | 两次武器槽输入之间的基础等待时间 |
| 切枪延迟偏移量 | `20 ms` | 每次切枪时在基础延迟上随机增加或减少的时间 |
| 射击基础延迟 | `75 ms` | 两次右键输入之间的基础等待时间 |
| 射击延迟偏移量 | `10 ms` | 每次射击时在基础延迟上随机增加或减少的时间 |
| 快速格挡方式 | 切换 | 切换模式下分别按下开始和结束格挡；长按模式下按住绑定时保持格挡 |
| 快速攻击前等待延迟 | `100 ms` | 选中近战武器槽后，等待指定时间再点击左键，运行时最多等待1000毫秒 |
| 快速攻击后恢复延迟 | `50 ms` | 左键点击后的等待时间，结束后恢复之前的宏状态 |

实际使用的随机偏移不会超过基础延迟。切枪基础延迟和射击基础延迟必须大于0，所有延迟值的上限为600000毫秒。

## 执行逻辑

### 切枪与射击宏

宏启动后会分别调度武器槽输入和右键输入。武器槽按执行集合中的顺序推进；关闭乱序执行时重复同一顺序，开启乱序执行时每轮开始时重新打乱所选武器槽。

### 快速格挡

快速格挡会暂停宏输入，按一次近战武器槽绑定，持续按住右键，并在格挡结束后释放右键和恢复之前的运行状态。

| 快速格挡方式 | 行为 |
| --- | --- |
| 切换 | 按一次开始格挡，再按一次结束格挡 |
| 长按 | 按住快速格挡绑定时保持格挡，松开后结束格挡 |

### 快速攻击

快速攻击会暂时暂停宏，按一次近战武器槽绑定，等待快速攻击前等待延迟，点击一次左键，再等待快速攻击后恢复延迟，最后恢复之前的运行状态。

快速攻击前等待延迟用于留出切换到近战武器的游戏时间，快速攻击后恢复延迟用于避免左键点击后立刻恢复切枪和连点。格挡期间触发的快速攻击会被忽略；格挡期间收到的执行请求会保留，并在格挡结束后启动。

## 状态指示

| 状态 | 颜色 | 含义 |
| --- | --- | --- |
| `○ 停止操作` | 红色 | 没有宏、快速格挡或快速攻击正在执行 |
| `● 正在执行` | 绿色 | 切枪与射击宏正在运行 |
| `● 快速攻击` | 蓝色 | 快速攻击正在执行 |
| `● 正在格挡` | 黄色 | 快速格挡正在生效，宏输入已暂停 |

载入预设后，状态行会列出预设条目。当前条目会高亮显示，无效条目会以红色显示。

## 配置文件

当前配置保存为JSON文件。缺失字段会使用默认值，界面中的修改会立即写回当前配置文件。

| JSON键 | 默认值 | 含义 |
| --- | --- | --- |
| `weapon_slot_1` | `"2"` | 武器槽A的按键绑定 |
| `weapon_slot_2` | `"3"` | 武器槽B的按键绑定 |
| `weapon_slot_3` | `"4"` | 武器槽C的按键绑定 |
| `execution_hotkey` | `"LALT"` | 执行宏绑定 |
| `router_hotkey` | `"RALT"` | 速切配置绑定 |
| `block_hotkey` | `"MB4"` | 快速格挡绑定 |
| `inventory_hotkey` | `"1"` | 近战武器槽绑定 |
| `quick_attack_hotkey` | `"MB5"` | 快速攻击绑定 |
| `quick_attack_equip` | `100` | 快速攻击前等待延迟 |
| `quick_attack_recover` | `50` | 快速攻击后恢复延迟 |
| `execution_order` | `"ABC"` | 宏使用的武器槽及顺序 |
| `execution_mode` | `"toggle"` | 宏执行方式，可选`hold`或`toggle` |
| `random_execution` | `false` | 是否在每轮开始时打乱武器槽顺序 |
| `block_mode` | `"toggle"` | 快速格挡方式，可选`hold`或`toggle` |
| `switch_interval` | `120` | 切枪基础延迟 |
| `switch_interval_offset` | `20` | 切枪延迟偏移量 |
| `shoot_interval` | `75` | 射击基础延迟 |
| `shoot_interval_offset` | `10` | 射击延迟偏移量 |

示例：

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

## 预设文件

预设是一个YAML文件，使用`config`列表保存多个JSON配置的路径。相对路径以预设文件所在目录为基准，绝对路径按原样使用。

```yaml
config:
  - "zwtcfg.json"
  - "../main.json"
  - "C:\Users\Public\Profiles\third.json"
```

载入预设时，第一个有效配置会成为当前配置。速切配置绑定会切换到下一个有效条目，到达末尾后回到开头。无效条目会继续显示在状态行中，并在速切时跳过。

## 保存与恢复

- 界面中的修改会立即保存到当前JSON配置文件。
- 程序运行期间会加载有效的外部文件修改。
- 外部修改无效时，当前设置会继续生效，程序会继续尝试读取有效文件。
- 如果外部修改无效后在界面中保存，程序会尝试先创建`.bak`副本。
- 会话信息保存在`%USERPROFILE%\.zwt`，记录上次配置、预设文件、预设位置和界面语言。

如果上次配置不可用，程序会回退到预设中的第一个有效条目，再回退到工作目录中的`zwtcfg.json`。如果`zwtcfg.json`不存在，程序会自动生成默认配置。

## 在线帮助与语言

在线帮助地址：

<https://zombiesweapontool.dpdns.org>

程序首次启动时跟随系统语言，无法识别时回退英文。可在操作区切换简体中文和英文，选择会记录到会话文件。

也可以在启动时指定语言：

```powershell
ZombiesWeaponTool.exe --lang zh
ZombiesWeaponTool.exe --lang=en
$env:ZWT_LANG = "zh"
```

`zh`和`en`不区分大小写，也接受`zh-cn`、`zh_cn`和`en-us`等常见变体。

## 从源码构建

```powershell
cargo run
cargo test
cargo clippy -- -D warnings
cargo build --release
```

发布版可执行文件位于`target\release\ZombiesWeaponTool.exe`，窗口标题显示为`ZombiesWeaponTool v1.3.0`。

## 文档源码

VitePress文档源码位于`docs_dev`。在该目录执行`npm run docs:build`会把GitHub Pages输出写入根目录的`docs`。

```powershell
cd docs_dev
npm install
npm run docs:dev
npm run docs:build
```

## 合规使用

本工具会自动化键盘和鼠标输入，这类操作可能与服务器规则或服务条款冲突。使用前请确认Hypixel及你使用的其他服务器允许相关操作。因使用本工具造成的账号封禁、处罚或其他损失由使用者自行承担，作者与贡献者不承担责任。

© GongSunFangYun | <https://github.com/GongSunFangYun/ZombiesWeaponTool>
