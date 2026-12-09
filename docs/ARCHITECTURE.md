# 软糖日历 2.0 — 架构与契约

本文是重建工程的契约文档。**2.0 的界面与业务逻辑全部在 Rust**，Kotlin 只保留
Android 强制要求 JVM 类的部分。

## 1. 目标

保留 v1.1.0 的马卡龙视觉语言（奶油底 + 粉色 + 薄荷绿，圆角卡片），重建
`com.macaron.calendar`，修复五件事：

| # | 问题 | 2.0 的做法 |
|---|------|-------------|
| 1 | 没有黄历 | Rust 内核算农历/节气/干支与宜忌、值神、建除、冲煞、纳音、彭祖百忌、胎神、星宿；详情页展示 |
| 2 | 无法设置重复提醒 | `RepeatRule` + Rust 展开算法；编辑器支持每天/每周/每月/每年/农历每年 + 间隔 + 结束条件；提醒可一次预排多个未来时刻 |
| 3 | 小组件日期不自动更新 | 三个 provider 处理 7 种系统广播 + 午夜精确闹钟兜底 + App 前台兜底刷新 |
| 4 | 无法导入节假日 | SAF 选文件 → Kotlin 落盘 → Rust 容错解析 JSON/TXT，覆盖内置数据，可恢复 |
| 5 | 想要 2×2 小组件 | `MiniWidget` 2×2 迷你月历；背景不透明度 100/80/60/40/0，只淡背景不淡文字 |

## 2. 技术组成

```
┌──────────────────────────── Android APK ────────────────────────────┐
│ Rust (librtapp.so) —— 全部界面与业务逻辑                              │
│   eframe 0.38 / egui 0.38：月历、详情、编辑器、设置、日程              │
│   rtcore（同进程 crate）：公农历、节气、干支、黄历、重复规则            │
│   serde_json 落盘：filesDir/state/*.json                             │
│                         ▲ JNI（少量平台调用）                         │
│ Kotlin —— 仅 Android 强制 JVM 类的部分                                │
│   3 × AppWidgetProvider + RemoteViews（桌面组件）                     │
│   AlarmManager / Notification / BootReceiver                          │
│   SAF 回调（NativeHostActivity.onActivityResult）                     │
└──────────────────────────────────────────────────────────────────────┘
```

- **为什么小组件必须是 Kotlin**：Android 桌面组件只能由 `AppWidgetProvider` +
  `RemoteViews` 提供；通知、精确闹钟、SAF 同理。这是平台限制，不是实现选择。
- **为什么用 NativeActivity**：Rust 需要直接持有窗口与输入；`MainActivity` 继承
  `NativeHostActivity`（`android.app.NativeActivity` 子类），同时获得 SAF 回调能力。
- **跨语言状态**：Rust 写 `state/{settings,events,calendar,occurrences}.json`，
  Kotlin 小组件只读文件 → 小组件不需要 JNI、不需要常驻进程。

## 3. 目录

```
app/                          Android 模块
  src/main/AndroidManifest.xml  Activity(NativeActivity) + 3 widget provider + 3 receiver
  src/main/java/com/macaron/calendar/
    MainActivity.kt            class MainActivity : NativeHostActivity()
    NativeHostActivity.kt      onCreate 注入 Context、SAF 回调、返回键、通知渠道
    NativeBack.kt              JNI：返回键交给 Rust 的导航栈
    NativeFilePick.kt          JNI：文件选择完成通知
    PlatformBridge.kt          JNI 平台能力门面（通知/闹钟/设置页/选文件/刷新小组件）
    notify/                    ReminderPlanner、ReminderNotifier、两个 Receiver
    widget/                    WidgetState(读 JSON)、WidgetRender、3 个 Provider、刷新闹钟
  src/main/res/layout|xml|drawable  RemoteViews 布局与小组件元数据
  src/main/jniLibs/arm64-v8a/librtapp.so   （构建产物，不入库）
core/                         Rust 领域内核 crate（rtcore）
  src/api.rs                  对外结构体 + day_info / month_days / expand / lunar_to_solar
  src/lunar.rs solar.rs       儒略日、公农历、24 节气、干支
  src/almanac.rs              黄历（建除、值神、冲煞、纳音、彭祖、胎神、星宿）
  src/repeat.rs               重复规则展开
  src/jni_api.rs              （兼容保留）JNI JSON 入口
  tests/                      对照测试（日历向量、重复向量、JSON 契约）
rtapp/                        Rust 界面 crate（rtapp → librtapp.so）
  src/app.rs                  状态、持久化、导航、eframe::App（logic + ui）
  src/civil.rs                公历日期运算
  src/data.rs                 事件/设置/节假日模型 + JSON 存取
  src/importer.rs             节假日文件容错解析
  src/platform.rs             JNI 桥 + 状态栏 inset
  src/theme.rs                调色板、字体、卡片/胶囊/开关
  src/ui/{calendar,day,editor,settings,agenda}.rs
  assets/NotoSansSC-{Regular,Bold}.otf  （OFL；egui 不合成粗体，粗体必须是独立字体文件）
data/holidays.json            内置节假日（2020–2027，含官方通知链接）
data/source/                  生成数据用的 ICS 原始文件
docs/                         架构、平台桥、manifest 片段、研究资料
scripts/build-rust.ps1        Rust → jniLibs（NDK clang 链接器）
scripts/build_holidays.py     ICS → data/holidays.json
```

## 4. 状态文件（Rust 写，Kotlin 读）

`filesDir/state/`

| 文件 | 内容 |
|---|---|
| `settings.json` | `{weekStartMonday, showLunar, showHoliday, showDots, widgetStyle, widgetAlpha, themeMode}` |
| `events.json` | 事件数组，字段 camelCase（`startEpochDay/allDay/startMinute/reminderMinutes/repeat{...}`） |
| `calendar.json` | `{months:[{year,month,days:[{day,epochDay,weekday,lunarDayName,lunarMonthName,solarTerm,festivals,holiday:{name,off}}]}]}`，覆盖当前月 ±2 |
| `occurrences.json` | `{days:{"20796":2}}`，覆盖当前月 ±2 |
| `import-picked.txt/.name` | Kotlin 写入的待导入文件（Rust 消费后删除） |

## 5. Rust 领域 API（`rtcore::api`）

```rust
pub fn day_info(year: i32, month: u32, day: u32) -> DayInfo;
pub fn month_days(year: i32, month: u32) -> Vec<MonthDay>;
pub fn expand(spec: &RepeatSpec, from_epoch_day: i64, limit: usize) -> Vec<i64>;
pub fn lunar_to_solar(lunar_year: i32, lunar_month: u32, lunar_day: u32, leap: bool) -> Option<i64>;
```

`DayInfo`：`ok/epoch_day/date/weekday/lunar{...}/ganzhi{...}/solar_term/festivals[]/almanac{}`。
`RepeatSpec`：`type/interval/startEpochDay/count/untilEpochDay/weekdays/lunarMonth/lunarDay/leap`。
语义：`expand` 返回 ≥ `from_epoch_day` 的升序 epoch day，最多 `limit` 个；`MONTHLY` 遇
31 日而该月不足取月末；`LUNAR_YEARLY` 按农历月日每年重放、无三十取月末；`count`/`until`
最多一个生效；非法输入不 panic。

## 6. 小组件

| Provider | 尺寸 | 内容 |
|---|---|---|
| `MonthWidget` | 4×4（可拉伸） | 月份标题 + 翻月 + 星期栏 + 6×7 日期 + 农历/节气/休班/日程点 |
| `TodayWidget` | 4×2 | 大号日期 + 星期 + 农历/节日 + 今日日程数 |
| `MiniWidget` | 2×2 | 迷你月历（标题 + 星期缩写 + 6×7 网格） |

刷新：7 种系统广播 + 每个零点后 3 秒的精确闹钟（无权限退化为非精确）+ App 前台刷新。
透明度：背景单独一个 View，`setFloat("setAlpha", alpha/100)`，文字不透明。

## 7. 构建

```powershell
pwsh -File scripts\build-rust.ps1 -Crate rtapp -Profile release
gradle :app:assembleDebug            # 或 assembleRelease（需 keystore.properties）
adb install -r app\build\outputs\apk\debug\app-debug.apk
```

Rust 测试：

```powershell
$env:PATH = "C:\msys64\ucrt64\bin;" + $env:PATH
cargo +1.100.1-x86_64-pc-windows-gnu test --manifest-path core\Cargo.toml
```

本机没有 Android 测试框架依赖，验证以「真机操作 + 截图 + logcat」为准。
