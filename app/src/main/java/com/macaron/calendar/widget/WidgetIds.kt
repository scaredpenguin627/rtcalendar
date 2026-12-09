package com.macaron.calendar.widget

import com.macaron.calendar.R

/**
 * Fixed cell ids of the RemoteViews grids. Generated together with
 * `res/layout/widget_month.xml` and `res/layout/widget_mini.xml`; the 42
 * entries are filled from [MonthWidget] / [MiniWidget] with plain loops so a
 * month that needs six weeks always has a cell to print into.
 */
internal object WidgetIds {

    /** Date number per grid cell, row-major, 6 rows x 7 columns. */
    val monthDate = intArrayOf(R.id.cell_00, R.id.cell_01, R.id.cell_02, R.id.cell_03, R.id.cell_04, R.id.cell_05, R.id.cell_06, R.id.cell_07, R.id.cell_08, R.id.cell_09, R.id.cell_10, R.id.cell_11, R.id.cell_12, R.id.cell_13, R.id.cell_14, R.id.cell_15, R.id.cell_16, R.id.cell_17, R.id.cell_18, R.id.cell_19, R.id.cell_20, R.id.cell_21, R.id.cell_22, R.id.cell_23, R.id.cell_24, R.id.cell_25, R.id.cell_26, R.id.cell_27, R.id.cell_28, R.id.cell_29, R.id.cell_30, R.id.cell_31, R.id.cell_32, R.id.cell_33, R.id.cell_34, R.id.cell_35, R.id.cell_36, R.id.cell_37, R.id.cell_38, R.id.cell_39, R.id.cell_40, R.id.cell_41)

    val monthCellBg = intArrayOf(R.id.cellbg_00, R.id.cellbg_01, R.id.cellbg_02, R.id.cellbg_03, R.id.cellbg_04, R.id.cellbg_05, R.id.cellbg_06, R.id.cellbg_07, R.id.cellbg_08, R.id.cellbg_09, R.id.cellbg_10, R.id.cellbg_11, R.id.cellbg_12, R.id.cellbg_13, R.id.cellbg_14, R.id.cellbg_15, R.id.cellbg_16, R.id.cellbg_17, R.id.cellbg_18, R.id.cellbg_19, R.id.cellbg_20, R.id.cellbg_21, R.id.cellbg_22, R.id.cellbg_23, R.id.cellbg_24, R.id.cellbg_25, R.id.cellbg_26, R.id.cellbg_27, R.id.cellbg_28, R.id.cellbg_29, R.id.cellbg_30, R.id.cellbg_31, R.id.cellbg_32, R.id.cellbg_33, R.id.cellbg_34, R.id.cellbg_35, R.id.cellbg_36, R.id.cellbg_37, R.id.cellbg_38, R.id.cellbg_39, R.id.cellbg_40, R.id.cellbg_41)

    val monthLunar = intArrayOf(R.id.lunar_00, R.id.lunar_01, R.id.lunar_02, R.id.lunar_03, R.id.lunar_04, R.id.lunar_05, R.id.lunar_06, R.id.lunar_07, R.id.lunar_08, R.id.lunar_09, R.id.lunar_10, R.id.lunar_11, R.id.lunar_12, R.id.lunar_13, R.id.lunar_14, R.id.lunar_15, R.id.lunar_16, R.id.lunar_17, R.id.lunar_18, R.id.lunar_19, R.id.lunar_20, R.id.lunar_21, R.id.lunar_22, R.id.lunar_23, R.id.lunar_24, R.id.lunar_25, R.id.lunar_26, R.id.lunar_27, R.id.lunar_28, R.id.lunar_29, R.id.lunar_30, R.id.lunar_31, R.id.lunar_32, R.id.lunar_33, R.id.lunar_34, R.id.lunar_35, R.id.lunar_36, R.id.lunar_37, R.id.lunar_38, R.id.lunar_39, R.id.lunar_40, R.id.lunar_41)

    val monthBadge = intArrayOf(R.id.badge_00, R.id.badge_01, R.id.badge_02, R.id.badge_03, R.id.badge_04, R.id.badge_05, R.id.badge_06, R.id.badge_07, R.id.badge_08, R.id.badge_09, R.id.badge_10, R.id.badge_11, R.id.badge_12, R.id.badge_13, R.id.badge_14, R.id.badge_15, R.id.badge_16, R.id.badge_17, R.id.badge_18, R.id.badge_19, R.id.badge_20, R.id.badge_21, R.id.badge_22, R.id.badge_23, R.id.badge_24, R.id.badge_25, R.id.badge_26, R.id.badge_27, R.id.badge_28, R.id.badge_29, R.id.badge_30, R.id.badge_31, R.id.badge_32, R.id.badge_33, R.id.badge_34, R.id.badge_35, R.id.badge_36, R.id.badge_37, R.id.badge_38, R.id.badge_39, R.id.badge_40, R.id.badge_41)

    val monthDot = intArrayOf(R.id.dot_00, R.id.dot_01, R.id.dot_02, R.id.dot_03, R.id.dot_04, R.id.dot_05, R.id.dot_06, R.id.dot_07, R.id.dot_08, R.id.dot_09, R.id.dot_10, R.id.dot_11, R.id.dot_12, R.id.dot_13, R.id.dot_14, R.id.dot_15, R.id.dot_16, R.id.dot_17, R.id.dot_18, R.id.dot_19, R.id.dot_20, R.id.dot_21, R.id.dot_22, R.id.dot_23, R.id.dot_24, R.id.dot_25, R.id.dot_26, R.id.dot_27, R.id.dot_28, R.id.dot_29, R.id.dot_30, R.id.dot_31, R.id.dot_32, R.id.dot_33, R.id.dot_34, R.id.dot_35, R.id.dot_36, R.id.dot_37, R.id.dot_38, R.id.dot_39, R.id.dot_40, R.id.dot_41)

    val monthWeekday = intArrayOf(R.id.weekday_0, R.id.weekday_1, R.id.weekday_2, R.id.weekday_3, R.id.weekday_4, R.id.weekday_5, R.id.weekday_6)

    /** Week row containers, so a five-week month can hide its empty sixth row. */
    val monthRows = intArrayOf(
        R.id.week_row_0, R.id.week_row_1, R.id.week_row_2,
        R.id.week_row_3, R.id.week_row_4, R.id.week_row_5,
    )


    /** Seven day numbers of the current week in the 4x2 today widget. */
    val todayWeek = intArrayOf(
        R.id.today_wd_0, R.id.today_wd_1, R.id.today_wd_2, R.id.today_wd_3,
        R.id.today_wd_4, R.id.today_wd_5, R.id.today_wd_6,
    )

    /** Week containers of the compact grid, same trick as [monthRows]. */
    val miniRows = intArrayOf(
        R.id.mini_row_0, R.id.mini_row_1, R.id.mini_row_2,
        R.id.mini_row_3, R.id.mini_row_4, R.id.mini_row_5,
    )

    val miniDate = intArrayOf(R.id.mini_cell_00, R.id.mini_cell_01, R.id.mini_cell_02, R.id.mini_cell_03, R.id.mini_cell_04, R.id.mini_cell_05, R.id.mini_cell_06, R.id.mini_cell_07, R.id.mini_cell_08, R.id.mini_cell_09, R.id.mini_cell_10, R.id.mini_cell_11, R.id.mini_cell_12, R.id.mini_cell_13, R.id.mini_cell_14, R.id.mini_cell_15, R.id.mini_cell_16, R.id.mini_cell_17, R.id.mini_cell_18, R.id.mini_cell_19, R.id.mini_cell_20, R.id.mini_cell_21, R.id.mini_cell_22, R.id.mini_cell_23, R.id.mini_cell_24, R.id.mini_cell_25, R.id.mini_cell_26, R.id.mini_cell_27, R.id.mini_cell_28, R.id.mini_cell_29, R.id.mini_cell_30, R.id.mini_cell_31, R.id.mini_cell_32, R.id.mini_cell_33, R.id.mini_cell_34, R.id.mini_cell_35, R.id.mini_cell_36, R.id.mini_cell_37, R.id.mini_cell_38, R.id.mini_cell_39, R.id.mini_cell_40, R.id.mini_cell_41)

    val miniWeekday = intArrayOf(R.id.mini_wd_0, R.id.mini_wd_1, R.id.mini_wd_2, R.id.mini_wd_3, R.id.mini_wd_4, R.id.mini_wd_5, R.id.mini_wd_6)
}
