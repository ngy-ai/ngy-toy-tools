//! 时间戳转换工具页。
//!
//! 两个方向：
//! - 时间戳 → 日期（支持「秒 / 毫秒」单位切换，本地时区显示）
//! - 日期 → 时间戳（按 `YYYY-MM-DD HH:MM:SS` 解析）
//!
//! 输入内容随 `TextInput` 变化实时重算结果；「复制」按钮把结果写入剪贴板。

use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, tool_header};
use crate::theme::{self};
use chrono::{Local, NaiveDateTime, TimeZone, Utc};
use gpui_kit::prelude::*;
use gpui_kit::ClipboardItem;
use gpui_kit::{div, px, App, Context, Entity, FontWeight, Render, Window};

/// 时间戳（整数）→ 本地日期时间字符串。
fn ts_to_date(value: i64, unit_ms: bool) -> Option<String> {
    let (secs, nanos) = if unit_ms {
        (value / 1000, (value % 1000).abs() * 1_000_000)
    } else {
        (value, 0)
    };
    let dt = Utc.timestamp_opt(secs, nanos as u32).single()?;
    let local = dt.with_timezone(&Local);
    Some(local.format("%Y-%m-%d %H:%M:%S").to_string())
}

/// 日期字符串 → Unix 时间戳（秒）。
fn date_to_ts(s: &str) -> Option<i64> {
    let ndt = NaiveDateTime::parse_from_str(s.trim(), "%Y-%m-%d %H:%M:%S").ok()?;
    Some(Utc.from_utc_datetime(&ndt).timestamp())
}

pub struct TimestampView {
    state: Entity<AppState>,
    ts_input: Entity<TextInput>,
    date_input: Entity<TextInput>,
    unit_ms: bool,
}

impl TimestampView {
    pub fn new(state: Entity<AppState>, cx: &mut App) -> Self {
        let ts_input = TextInput::new(cx, "输入时间戳，如 1700000000");
        let date_input = TextInput::new(cx, "输入日期，如 2023-11-15 00:00:00");
        Self {
            state,
            ts_input,
            date_input,
            unit_ms: true,
        }
    }

    fn ts_result(&self, cx: &App) -> Option<String> {
        let s = self.ts_input.read(cx).content.trim().to_string();
        let value: i64 = s.parse().ok()?;
        ts_to_date(value, self.unit_ms)
    }

    fn date_result(&self, cx: &App) -> Option<String> {
        let s = self.date_input.read(cx).content.trim().to_string();
        date_to_ts(&s).map(|v| v.to_string())
    }
}

impl Render for TimestampView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        let ts_result = self.ts_result(cx);
        let date_result = self.date_result(cx);

        // 顶部：返回 + 标题
        let header = tool_header("时间戳转换", skin, self.state.clone(), cx);

        // 单位切换按钮
        let unit_sec = div()
            .id("unit-sec")
            .cursor_pointer()
            .px(px(12.))
            .py(px(4.))
            .rounded(px(6.))
            .text_size(px(13.))
            .text_color(if !self.unit_ms {
                skin.primary
            } else {
                skin.text_muted
            })
            .bg(if !self.unit_ms {
                skin.primary_soft
            } else {
                skin.surface
            })
            .border_1()
            .border_color(if !self.unit_ms {
                skin.primary
            } else {
                skin.border
            })
            .on_click(cx.listener(|this, _ev, _window, cx| {
                this.unit_ms = false;
                cx.notify();
            }))
            .child("秒");
        let unit_ms_btn = div()
            .id("unit-ms")
            .cursor_pointer()
            .px(px(12.))
            .py(px(4.))
            .rounded(px(6.))
            .text_size(px(13.))
            .text_color(if self.unit_ms {
                skin.primary
            } else {
                skin.text_muted
            })
            .bg(if self.unit_ms {
                skin.primary_soft
            } else {
                skin.surface
            })
            .border_1()
            .border_color(if self.unit_ms {
                skin.primary
            } else {
                skin.border
            })
            .on_click(cx.listener(|this, _ev, _window, cx| {
                this.unit_ms = true;
                cx.notify();
            }))
            .child("毫秒");

        // 区块 1：时间戳 → 日期
        let block1 = div()
            .flex()
            .flex_col()
            .gap_2()
            .bg(skin.surface)
            .border_1()
            .border_color(skin.border)
            .rounded(px(12.))
            .shadow(skin.shade())
            .p(px(24.))
            .w_full()
            .child(
                div()
                    .text_color(skin.text)
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("时间戳 → 日期"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .text_color(skin.text_muted)
                    .text_size(px(13.))
                    .child(div().child("单位："))
                    .child(unit_sec)
                    .child(unit_ms_btn),
            )
            .child(self.ts_input.clone())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_color(skin.text_muted)
                            .text_size(px(13.))
                            .child("结果："),
                    )
                    .child(
                        div()
                            .text_color(skin.text)
                            .text_size(px(15.))
                            .child(ts_result.clone().unwrap_or_else(|| "（请输入有效时间戳）".into())),
                    )
                    .child(ghost_action(
                        "复制",
                        "ts-copy",
                        skin, cx,
                        move |this, _ev, _window, cx| {
                            if let Some(text) = this.ts_result(cx) {
                                cx.write_to_clipboard(ClipboardItem::new_string(text));
                            }
                        },
                    )),
            );

        // 区块 2：日期 → 时间戳
        let block2 = div()
            .flex()
            .flex_col()
            .gap_2()
            .bg(skin.surface)
            .border_1()
            .border_color(skin.border)
            .rounded(px(12.))
            .shadow(skin.shade())
            .p(px(24.))
            .w_full()
            .child(
                div()
                    .text_color(skin.text)
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("日期 → 时间戳"),
            )
            .child(self.date_input.clone())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_color(skin.text_muted)
                            .text_size(px(13.))
                            .child("结果（秒）："),
                    )
                    .child(
                        div()
                            .text_color(skin.text)
                            .text_size(px(15.))
                            .child(
                                date_result
                                    .clone()
                                    .unwrap_or_else(|| "（格式：YYYY-MM-DD HH:MM:SS）".into()),
                            ),
                    )
                    .child(ghost_action(
                        "复制",
                        "date-copy",
                        skin, cx,
                        move |this, _ev, _window, cx| {
                            if let Some(text) = this.date_result(cx) {
                                cx.write_to_clipboard(ClipboardItem::new_string(text));
                            }
                        },
                    )),
            );

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(skin.canvas)
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .items_start()
                    .p(px(32.))
                    .w_full()
                    .child(block1)
                    .child(block2),
            )
    }
}
