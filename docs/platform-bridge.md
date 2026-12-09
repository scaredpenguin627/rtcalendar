# 平台桥接与状态文件

Rust 负责界面和日历计算，Android 侧只保留平台能力：桌面小组件、闹钟、通知、文件选择器。本文是两边的接口说明。

## PlatformBridge 的 JNI 方法

类名 `com.macaron.calendar.PlatformBridge`，全部是静态方法，Rust 用 `FindClass` 加 `GetStaticMethodID` 调用。签名逐字如下。

| 方法 | JVM 签名 | 行为 |
|---|---|---|
| `install(Context)` | `(Landroid/content/Context;)V` | 由 `MainActivity.onCreate` 调用，只保存 applicationContext |
| `filesDir()` | `()Ljava/lang/String;` | 返回 `filesDir` 绝对路径 |
| `refreshWidgets()` | `()V` | 给三个 provider 各发一次 `ACTION_APPWIDGET_UPDATE` |
| `toast(String)` | `(Ljava/lang/String;)V` | 主线程弹短 Toast |
| `scheduleReminder(J,J,String,String)` | `(JJLjava/lang/String;Ljava/lang/String;)Z` | 排一个绝对时间闹钟，时间已过或写盘失败返回 false |
| `notifyNow(J,String,String)` | `(JLjava/lang/String;Ljava/lang/String;)V` | 立刻发通知，没授权就跳过 |
| `cancelAllReminders()` | `()V` | 取消全部提醒闹钟并清空注册表 |
| `notificationsEnabled()` | `()Z` | 用户是否允许通知 |
| `exactAlarmAllowed()` | `()Z` | 是否能排精确闹钟 |
| `openNotificationSettings()` | `()V` | 跳到本 App 通知设置 |
| `openExactAlarmSettings()` | `()V` | 跳到精确闹钟授权页 |
| `requestFilePicker(String,int)` | `(Ljava/lang/String;I)Z` | 打开 SAF 文件选择器 |

辅助方法，供 Kotlin 内部使用，Rust 可以不调用：`attachActivity(Activity)`、`detachActivity(Activity)`、`handleActivityResult(int,int,Intent)`。

### 提醒调度规则

Kotlin 不做重复规则展开。`scheduleReminder` 收到的是已经算好的触发时刻，单位是 epoch 毫秒。

一个闹钟的身份是 `(eventId, triggerAtMillis)`。同一事件的不同触发时刻各占一个闹钟，互不覆盖。因此 Rust 应当一次排好未来若干次，建议至少排最近 3 次；否则 App 没被打开的期间，重复提醒只会响第一次。

闹钟注册表写在 `filesDir/state/alarms.json`，开机、App 更新、改时间或改时区后由 `BootReceiver` 直接恢复，Rust 不在进程里也能恢复。已经过去的时间点恢复时丢弃。

没有 `POST_NOTIFICATIONS` 时 `notifyNow` 和闹钟到点都静默跳过。没有 `SCHEDULE_EXACT_ALARM` 时改用 `setAndAllowWhileIdle`，时间可能有几分钟偏差。

## 状态文件

Rust 写 `filesDir/state/` 下的四个文件。小组件每渲染一次就读一次，文件都很小。

### settings.json

```json
{
  "weekStartMonday": true,
  "showLunar": true,
  "showHoliday": true,
  "showDots": true,
  "widgetStyle": "MACARON",
  "widgetAlpha": 100,
  "themeMode": "SYSTEM"
}
```

`widgetStyle` 取值 `MACARON` 或 `LARGE`。`LARGE` 没有卡片底，日期字号更大。`widgetAlpha` 取值 100、80、60、40、0，只作用于背景卡片，文字始终不透明。缺字段时用默认值，`themeMode` 小组件不读。

### events.json

```json
[
  {
    "id": 1,
    "title": "周会",
    "note": "",
    "startEpochDay": 20785,
    "allDay": false,
    "startMinute": 540,
    "reminderMinutes": 15,
    "repeat": {
      "type": "WEEKLY",
      "interval": 1,
      "untilEpochDay": null,
      "count": null,
      "weekdays": [1, 3],
      "lunarMonth": null,
      "lunarDay": null,
      "leap": false
    },
    "createdAt": 1765000000
  }
]
```

小组件只在 `occurrences.json` 缺失时用它兜底，此时只能看到不重复的事件。`reminder`、`repeat` 字段小组件不参与判断，只判断 `repeat.type` 是否等于 `NONE`。

### calendar.json

```json
{
  "months": [
    {
      "year": 2026,
      "month": 12,
      "days": [
        {
          "day": 1,
          "epochDay": 20777,
          "weekday": 2,
          "lunarDayName": "廿三",
          "lunarMonthName": "十月",
          "solarTerm": null,
          "festivals": ["元旦"],
          "holiday": { "name": "元旦", "off": true }
        }
      ]
    }
  ]
}
```

`months` 覆盖当前月前后各 2 个月，最多 5 条。`holiday` 可以为 `null`。`weekday` 是 1 到 7，1 是周一。

`epochDay` 是权威键：小组件判断“今天”和查日程圆点都用它，不自己从年月日推算。`weekday` 用来决定这一格落在第几列。翻到没覆盖的月份时，只显示公历日期，农历行留空。

### occurrences.json

```json
{ "days": { "20777": 2, "20778": 1 } }
```

键是 `epochDay`，值是当天日程实例数，覆盖当前月前后各 2 个月。值大于 0 画日程圆点，今日组件用今天的值显示“今天 2 个日程”。

## 小组件自己写的文件

Kotlin 只写这三个，不会碰上面四个文件。

| 文件 | 内容 |
|---|---|
| `state/widget.json` | `{"monthOffset":3}`，4×4 月历的翻月偏移，范围 -120 到 120 |
| `state/alarms.json` | 闹钟注册表，见上文 |
| `state/import-picked.txt` 和 `state/import-picked.name` | SAF 选中的文件内容与文件名 |

## SAF 导入流程

1. Rust 调 `requestFilePicker("application/json", 1001)`。
2. 用户选完文件，`NativeHostActivity.onActivityResult` 把结果交给 `PlatformBridge.handleActivityResult`。
3. Kotlin 把文件内容复制到 `state/import-picked.txt`，文件名写入 `state/import-picked.name`。
4. Kotlin 调用 JNI `Java_com_macaron_calendar_NativeFilePick_onPicked(IZLjava/lang/String;)V`，参数是 requestCode、是否成功、文件名。
5. Rust 读 `state/import-picked.txt` 解析并导入。

第 4 步只是通知一声。Rust 没实现这个符号时调用会被吞掉，不影响第 3 步的文件。

## 小组件刷新时机

Rust 在这些时刻写文件并调用 `refreshWidgets()`：

- App 启动
- 增删改日程之后
- 导入或恢复节假日之后
- 改设置（样式、透明度、主题）之后
- 回到前台

切月和选日不需要刷新小组件。此外 Kotlin 维护一个“下一个本地零点加 3 秒”的闹钟，到点刷新全部小组件并重排下一天，跨日不依赖 Rust 进程存活。

三个 provider 自己也会处理 `DATE_CHANGED`、`TIME_SET`、`TIMEZONE_CHANGED`、`BOOT_COMPLETED`、`LOCALE_CHANGED`、`MY_PACKAGE_REPLACED`，收到就重绘自己。
