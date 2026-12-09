# Manifest 追加片段

本文列出小组件、提醒闹钟、SAF 回调需要的 manifest 条目。请把下面的片段合并进 `app/src/main/AndroidManifest.xml`，条目位置写在每个片段前面。

## 权限

以下三个权限已经在 manifest 里，确认保留即可：

```xml
<uses-permission android:name="android.permission.POST_NOTIFICATIONS" />
<uses-permission android:name="android.permission.SCHEDULE_EXACT_ALARM" />
<uses-permission android:name="android.permission.RECEIVE_BOOT_COMPLETED" />
```

`POST_NOTIFICATIONS` 用于提醒通知，没有授权时只跳过通知，不崩溃。`SCHEDULE_EXACT_ALARM` 用于午夜跨日刷新和提醒闹钟，没授权时退化为 `setAndAllowWhileIdle`。`RECEIVE_BOOT_COMPLETED` 用于开机后恢复闹钟。

## 三个小组件 provider

放在 `<application>` 内、`<activity>` 之后。`android:exported="false"`：桌面通过系统发给 provider 的显式广播触发它，`AppWidgetManager` 读取 meta-data，不需要对外导出；受保护的系统广播仍可送达未导出的 receiver。

```xml
<receiver
    android:name=".widget.MonthWidget"
    android:exported="false"
    android:label="@string/widget_month_label">
    <intent-filter>
        <action android:name="android.appwidget.action.APPWIDGET_UPDATE" />
        <action android:name="android.intent.action.DATE_CHANGED" />
        <action android:name="android.intent.action.TIME_SET" />
        <action android:name="android.intent.action.TIMEZONE_CHANGED" />
        <action android:name="android.intent.action.BOOT_COMPLETED" />
        <action android:name="android.intent.action.LOCALE_CHANGED" />
        <action android:name="android.intent.action.MY_PACKAGE_REPLACED" />
    </intent-filter>
    <meta-data
        android:name="android.appwidget.provider"
        android:resource="@xml/widget_month_info" />
</receiver>

<receiver
    android:name=".widget.TodayWidget"
    android:exported="false"
    android:label="@string/widget_today_label">
    <intent-filter>
        <action android:name="android.appwidget.action.APPWIDGET_UPDATE" />
        <action android:name="android.intent.action.DATE_CHANGED" />
        <action android:name="android.intent.action.TIME_SET" />
        <action android:name="android.intent.action.TIMEZONE_CHANGED" />
        <action android:name="android.intent.action.BOOT_COMPLETED" />
        <action android:name="android.intent.action.LOCALE_CHANGED" />
        <action android:name="android.intent.action.MY_PACKAGE_REPLACED" />
    </intent-filter>
    <meta-data
        android:name="android.appwidget.provider"
        android:resource="@xml/widget_today_info" />
</receiver>

<receiver
    android:name=".widget.MiniWidget"
    android:exported="false"
    android:label="@string/widget_mini_label">
    <intent-filter>
        <action android:name="android.appwidget.action.APPWIDGET_UPDATE" />
        <action android:name="android.intent.action.DATE_CHANGED" />
        <action android:name="android.intent.action.TIME_SET" />
        <action android:name="android.intent.action.TIMEZONE_CHANGED" />
        <action android:name="android.intent.action.BOOT_COMPLETED" />
        <action android:name="android.intent.action.LOCALE_CHANGED" />
        <action android:name="android.intent.action.MY_PACKAGE_REPLACED" />
    </intent-filter>
    <meta-data
        android:name="android.appwidget.provider"
        android:resource="@xml/widget_mini_info" />
</receiver>
```

`android.intent.action.TIME_SET` 就是 `Intent.ACTION_TIME_CHANGED`，系统改时间时发送。

## 午夜跨日闹钟

`exported="false"`：只有本 App 用显式 `PendingIntent` 发这个广播，不需要对外暴露。

```xml
<receiver
    android:name=".widget.WidgetTickReceiver"
    android:exported="false" />
```

## 提醒闹钟

`exported="false"`：`AlarmManager` 用本 App 创建的显式 `PendingIntent` 投递，动作是自定义 action。

```xml
<receiver
    android:name=".notify.ReminderReceiver"
    android:exported="false" />
```

## 开机与时钟变化恢复

`exported="true"`：下面每个 action 都是受保护的系统广播，只有系统能发送，导出不会带来外部注入风险。只含受保护广播的 receiver 用 `true` 是平台惯例。

```xml
<receiver
    android:name=".notify.BootReceiver"
    android:exported="true">
    <intent-filter>
        <action android:name="android.intent.action.BOOT_COMPLETED" />
        <action android:name="android.intent.action.MY_PACKAGE_REPLACED" />
        <action android:name="android.intent.action.TIME_SET" />
        <action android:name="android.intent.action.TIMEZONE_CHANGED" />
        <action android:name="android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED" />
    </intent-filter>
</receiver>
```

最后一个 action 是 API 31 起的精确闹钟授权变化广播，低于 31 的系统不会发送。

## Activity 不用改

`MainActivity` 继承 `com.macaron.calendar.NativeHostActivity` 即可，manifest 里现有的 `android.app.lib_name`、`configChanges`、`launchMode="singleTask"`、LAUNCHER intent-filter 都保留。

`NativeHostActivity` 是 `android.app.NativeActivity` 的子类，负责三件事：把 application context 交给 `PlatformBridge`、记录当前 Activity 以便 SAF 选择器带回结果、把 SAF 结果写成文件并回调 Rust。

## 相关资源文件

合并后这些文件必须存在，已就绪：

- `res/xml/widget_month_info.xml`、`widget_today_info.xml`、`widget_mini_info.xml`
- `res/layout/widget_month.xml`、`widget_today.xml`、`widget_today_large.xml`、`widget_mini.xml`
- `res/drawable/widget_*.xml`、`res/drawable/ic_notification.xml`
- `res/values/strings.xml` 里的 6 条 `widget_*` 字符串
