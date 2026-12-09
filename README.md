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
| 3 | 小组件日期不自动更新 | 三个小组件响应日期/时间/时区/开机/语言变化，并用「下一个零点 + 3 秒」精确闹钟兜底，跨日必定重绘 |
| 4 | 无法从外部导入节假日 | 设置页可选文件导入 JSON / TXT（容错：BOM、CRLF、注释、多种日期写法），导入后覆盖内置，可一键恢复 |
| 5 | 想要 2×2 小组件 | 新增 2×2 迷你月历（4×4 月历、4×2 今日并存），字体/间距专门调优；背景不透明度 100/80/60/40/0 五档，**只透明背景、文字保持清晰** |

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
