p = 'README.md'
s = open(p, encoding='utf-8').read()

# --- screenshots table: replace old widget rows with the two-widget reality ---
import re
start = s.find('| 小组件（今日 4×2 + 迷你 2×2） |')
if start == -1:
    start = s.find('| 小组件')
end = s.find('## 验证状态', start)
block = '''| 点按日期（底部抽屉） | 删除确认 |
|---|---|
| ![日期抽屉](docs/screenshots/day-sheet.jpg) | ![删除确认](docs/screenshots/delete-confirm.jpg) |

| 小组件（4×2 今天 + 本周，4×4 月历） |
|---|
| ![小组件](docs/screenshots/widgets.jpg) |

'''
s = s[:start] + block + s[end:]

# --- feature text ---
s = s.replace('''- **日程编辑**：标题、全天/时间、提醒（准时/提前 5 分–1 天）、重复规则
  （每天、每周选周几、每月、每年、农历每年，可设间隔与结束条件）、备注。''',
'''- **日程编辑**：标题、全天/时间、提醒（准时/提前 5 分–1 天）、重复规则
  （每天、每周选周几、每月、每年、**农历生日**：每年农历同月同日，可设间隔与结束条件）、备注；
  编辑页顶栏「删除」弹 Material 风格确认框。''')

s = s.replace('''- **月历**：周一起始可切换；农历日、节气、节日、休/班角标、日程圆点；
  今日实心高亮，选中日期描边。''',
'''- **月历**：左右滑动翻月；周一起始可切换；农历日、节气、节日、休/班角标、日程圆点；
  今日实心高亮，选中日期描边。相邻月份数字缩小变淡。
- **点按日期**：底部抽屉（大号日期、还有 N 天、当天安排、宜忌摘要、完整黄历入口、添加日程）。
- **配色区分**：周末粉红、节气青绿、中国节日朱红、外国节日蓝。''')

s = s.replace('''- **桌面小组件**：4×4 月历、4×2 今日、2×2 迷你，均跟随应用主题与透明度。''',
'''- **桌面小组件**：4×4 月历（可缩到 2×2，自动切换紧凑排版）、4×2 今天（大号日期 + 本周）。
  均跟随应用主题与背景不透明度，跨零点自动重绘。''')

s = s.replace('''  应用启动时若数据超过 30 天会自动从该源拉取一次（`HolidayUpdater`，仅 `cal_holiday.ics`），''',
'''  自动更新频率可在设置里选「关闭 / 每月 / 每 3 月 / 每半年 / 每年」，到点后启动应用时由
  `HolidayUpdater` 拉取一次（仅 `cal_holiday.ics`），''')
open(p, 'w', encoding='utf-8').write(s)
print('README updated')
