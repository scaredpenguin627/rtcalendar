# 软糖日历 · Macaron Calendar 2.0

一个离线、无广告、无网络权限的中文日历 App：农历、24 节气、**黄历宜忌**、
**重复日程提醒**、可换透明度的**桌面小组件**。

> 2.0 用 **Rust + egui** 重写了整个界面与领域逻辑（不再是 Compose），
> Kotlin 只保留 Android 平台强制要求 JVM 类的那一小层：桌面小组件、通知/闹钟接收器、
> 系统文件选择器回调。

## 2.0 修复与新增

| # | 旧版问题 | 2.0 |
|---|----------|-----|
| 1 | 没有黄历 | 新增黄历详情页：宜/忌、值神（黄道黑道）、建除十二神、冲煞、纳音、二十八宿、胎神、彭祖百忌、吉神宜趋/凶煞宜忌 |
| 2 | 无法设置重复提醒 | 支持不重复 / 每天 / 每周（多选星期）/ 每月 / 每年 / **农历每年**，带间隔、结束条件（永不 / 到某日 / 共 N 次），到点通知并可一次预排多个未来提醒 |
| 3 | 小组件日期不自动更新 | 两个小组件响应日期/时间/时区/开机/语言变化，并用「下一个零点 + 3 秒」精确闹钟兜底，跨日必定重绘 |
| 4 | 无法从外部导入节假日 | 设置页可选文件导入 JSON / TXT（容错：BOM、CRLF、注释、多种日期写法），导入后覆盖内置，可一键恢复 |
| 5 | 想要 2×2 小组件 | 月历组件最小可缩到 2×2（一项选择、两种排版，不再单独占入口）；4×2「今天」显示大号日期 + 本周；背景不透明度 100/80/60/40/0 五档，**只透明背景、文字保持清晰** |

## 视觉改版

2.0 首发时界面比 v1.1.0 灰暗：全应用没有粗体（egui 的 `RichText::strong()` 只换颜色、
不改字重），调色板被压成粉 + 米色两级文本，层级和对齐也偏松。已按 v1.1.0 的设计参数重做：

- **真粗体**：新增 `NotoSansSC-Bold.otf`（OFL），注册为独立字体族，标题、日期数字、
  选中项全部用真粗体。
- **调色板**：背景 `#FFF9F5`、主文本 `#201D24`、次文本 `#5B5059`（原 3.8:1 → 7.35:1），
  补回薰衣草、蓝、蜜桃、柠黄四组马卡龙色，深色背景改为 `#17151A`。
- **月历**：日期数字严格居中（原先整体左移 5px），今日为实心粉块 + 白字，
  非本月格子也显示农历/节日（调暗），休/班徽标移到右上角。
- **卡片与导航**：卡片加 1px 描边和柔和阴影，底栏加图标与顶边线，"今天"改为按钮样式。
- 小组件（Kotlin/RemoteViews）的配色常量同步到同一套调色板。

## 技术架构

```
┌──────────────────────── Android APK ────────────────────────┐
│  Rust (librtapp.so)  — 界面 + 全部业务逻辑                    │
│    eframe/egui 0.38：月历、详情、编辑器、设置、日程            │
│    rtcore：农历/节气/干支、黄历、重复规则展开                 │
│    状态落盘到 filesDir/state/*.json                          │
│              ▲ JNI（少量平台调用）                            │
│  Kotlin — 只做 Android 强制要求 JVM 类的部分                  │
│    三个 AppWidgetProvider + RemoteViews                      │
│    AlarmManager / Notification / BootReceiver                │
│    SAF 文件选择回调                                          │
└──────────────────────────────────────────────────────────────┘
```

- 为什么小组件留在 Kotlin：Android 的桌面组件只能由 `AppWidgetProvider` +
  `RemoteViews` 提供，纯 Rust UI 框架无法注册桌面组件。通知、精确闹钟、SAF 同理。
- 为什么用 `NativeActivity`：Rust 需要直接持有窗口/输入；`MainActivity` 继承
  `android.app.NativeActivity` 的子类，兼顾 SAF 回调。
- 共享状态：Rust 写 `filesDir/state/{settings,events,calendar,occurrences}.json`，
  Kotlin 小组件只读这些文件，因此小组件不需要 JNI，也不需要常驻进程。

## 2.2 更新（真机反馈第二轮）

- 点按日期改为**底部抽屉**（对齐 1.x）：大号日期、还有 N 天、当天安排、宜忌摘要、完整黄历入口；
  删除改为顶栏「删除」+ Material 风格确认框。
- 四类颜色区分：**周末粉红**、**节气青绿**、**中国节日朱红**、**外国节日蓝**（应用与小组件一致）。
- 相邻月份数字缩小变淡、不再显示农历行，一眼区分本月。
- 月历支持**左右滑动翻月**。
- 重复规则里的「农历每年」更名为**「农历生日」**，并显示「下次 M/D」。
- 节假日自动更新改为可选频率：关闭 / 每月 / 每 3 月 / 每半年 / 每年；去掉「2020–2027 · 288 天」这类统计。
- 从文件导入恢复**格式说明 + 示例**（JSON 或每行「日期 名称 休/班」）。
- 小组件：4×4 自动隐藏空行、4×2 改为「大号日期 + 本周条」，2×2 不再单独出现（4×4 可缩到 2×2）。

## 界面

| 月历 | 黄历详情 |
|---|---|
| ![月历](docs/screenshots/calendar.jpg) | ![黄历](docs/screenshots/almanac.jpg) |

| 日程编辑（重复规则） | 设置 |
|---|---|
| ![编辑](docs/screenshots/editor-repeat.jpg) | ![设置](docs/screenshots/settings.jpg) |

| 点按日期（底部抽屉） | 删除确认 |
|---|---|
| ![日期抽屉](docs/screenshots/day-sheet.jpg) | ![删除确认](docs/screenshots/delete-confirm.jpg) |

| 小组件（4×2 今天 + 本周，4×4 月历） |
|---|
| ![小组件](docs/screenshots/widgets.jpg) |

## 验证状态

在 Pixel 10a（Android 17 / SDK 37）上实测通过：

| 项 | 证据 |
|---|---|
| 农历/节气/干支 | 2026-12-09 = 冬月初一、12-07 大雪、12-22 冬至（北京时间）、休班标（1/1–1/3 休） |
| 黄历字段 | 值与 8 个独立万年历来源一致：农历、干支、值神（玄武）、建除（执日）、冲煞（冲猪辛亥煞东）、纳音（沙中土）、彭祖、胎神 |
| 黄历宜忌 | 与主流站点**不同**（本应用为建除+值神流派），已在「已知限制」注明 |
| 重复提醒 | 写入带重复规则的事件 → `expand` 展开 → 闹钟按**本地时间**触发 → 通知 `android.title=测试提醒` |
| 小组件渲染 | 今日 4×2（大号日期 + 本周条）、月历 4×4（自动隐藏空行）均正常；今日高亮、农历、节气、休班、日程点均正确 |
| 小组件透明度 | 100/40/0 三档实测，只淡背景文字保持不透明 |
| 小组件跨日 | `dumpsys alarm` 可见 `MIDNIGHT_TICK` 排到次日 00:00:03，另有 7 种系统广播兜底 |
| 节假日导入 | SAF 选 `holidays-test.txt` → 状态文件写入 3 条 → 设置页显示「已导入 · 共 3 天」→ 可恢复内置 |
| 返回键 | 详情/编辑页返回上一级，日历根才退出（Rust 导航栈 + JNI） |
| 视觉改版 | 浅色与深色下逐页截图核对：月历、黄历详情、日程、设置、编辑（重复规则）；粗体、今日高亮、非本月农历、底栏图标均正常 |

尚未实机验证：跨零点后的自动重绘（只验证了闹钟与广播已注册）、2028 年以后节假日（未内置）、
改版后的小组件配色（设备上未放置小组件实例，只做了资源与常量同步）。

## 构建

前置：

- JDK 17+（开发用 JDK 27）
- Android SDK：platform `android-37.2`、build-tools `37.0.0`、NDK `29.0.14206865`
- Rust `1.100.1`（无 MSVC Build Tools 时用 GNU 宿主工具链）
- Gradle 9.9.3

```powershell
# 1) Rust → app/src/main/jniLibs/arm64-v8a/librtapp.so
pwsh -File scripts\build-rust.ps1 -Crate rtapp -Profile release

# 2) APK
gradle :app:assembleDebug     # applicationId 带 .dev 后缀
gradle :app:assembleRelease   # 需要 keystore.properties

# 3) 安装
adb install -r app\build\outputs\apk\debug\app-debug.apk
```

Rust 单元测试（领域内核）：

```powershell
$env:PATH = "C:\msys64\ucrt64\bin;" + $env:PATH
cargo +1.100.1-x86_64-pc-windows-gnu test --manifest-path core\Cargo.toml
```

节假日数据再生成（从已下载的 ICS）：

```powershell
python scripts\build_holidays.py
```

## 数据来源

- **农历/节气/干支**：寿星天文历体系算法，离线计算，覆盖 1900–2100；节气按**北京时间**。
  2026 年冬至 = 2026-12-22（04:50，北京时间），不是 12-21。
- **法定节假日**：国务院办公厅历年通知（2020–2027，共 8 份官方通知链接记录在
  `data/holidays.json` 的 `officialNotices` 字段），经 [YangH9/ChinaCalendar](https://github.com/YangH9/ChinaCalendar)
  的 ICS 汇总后重新解析生成（MIT）。2028 年及以后未内置，可通过「从文件导入」补充。
- **黄历宜忌**：采用「建除十二神 + 黄道黑道值神」流派的自有规则（见
  `core/src/almanac.rs`）。**注意**：宜忌各家流派不同，本应用结果与部分万年历网站可能不一致；
  农历、干支、值神、建除、冲煞、纳音、彭祖百忌、胎神等字段与主流万年历一致。

## 权限

- `POST_NOTIFICATIONS`：日程提醒
- `SCHEDULE_EXACT_ALARM`：准点提醒、小组件午夜刷新
- `RECEIVE_BOOT_COMPLETED`：开机恢复闹钟与小组件

**没有 INTERNET 权限**——应用完全离线。

## 已知限制

- 黄历宜忌为单流派实现，与部分网站存在差异（见上）。
- 仅打包 `arm64-v8a`。
- 农历每年重复在「该农历月无三十」时取当月最后一天。

## 许可

MIT，见 [LICENSE](LICENSE)。
