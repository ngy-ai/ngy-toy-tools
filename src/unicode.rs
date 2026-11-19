//! Unicode 转换工具页。
//!
//! 布局与「JSON 格式化」一致：左栏「原始文本」（可编辑多行）｜右栏「结果」（只读多行输入框），
//! 下方一排操作，只保留「中文转Unicode / Unicode转中文」两个按钮。

use crate::json::{from_unicode_escape, json_highlight, to_unicode_escape};
use crate::scroll_area::{scroll_area, ScrollBarHost, ScrollBarState};
use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, tool_header};
use crate::theme::{self, Skin};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, ClipboardItem, Context, Div, Entity, FontWeight, Render, ScrollHandle,
    Subscription, Window,
};

pub struct UnicodeView {
    state: Entity<AppState>,
    input: Entity<TextInput>,
    input_scroll: ScrollHandle,
    input_bar: ScrollBarState,
    result: Entity<TextInput>,
    result_scroll: ScrollHandle,
    result_bar: ScrollBarState,
    /// 输入内容变化时跟随重绘（滚动条滑块高度要跟着内容量走）。
    _input_watch: Subscription,
}

impl UnicodeView {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let input = TextInput::new_multiline(cx, "粘贴或输入文本，支持多行", 8);
        // 与 JSON 工具共用高亮器：`\uXXXX` 里的数字会着色，视觉与现有效果一致。
        input.update(cx, |input, cx| input.set_highlighter(json_highlight, cx));
        let result = TextInput::new_multiline_readonly(cx, "结果将显示在这里（只读）", 1);
        result.update(cx, |result, cx| result.set_highlighter(json_highlight, cx));
        let input_watch = cx.observe(&input, |this, _input, cx| {
            this.input_bar.relayout_pending = true;
            this.result_bar.relayout_pending = true;
            cx.notify();
        });

        Self {
            state,
            input,
            input_scroll: ScrollHandle::new(),
            input_bar: ScrollBarState::new(),
            result,
            result_scroll: ScrollHandle::new(),
            result_bar: ScrollBarState::new(),
            _input_watch: input_watch,
        }
    }

    /// 执行一次转换：取输入 → 转换 → 结果写进右侧只读框（输入为空则清空结果）。
    fn apply(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&str) -> String) {
        let text = self.input.read(cx).content.trim().to_string();
        if text.is_empty() {
            self.result.update(cx, |r, cx| r.clear(cx));
        } else {
            let out = f(&text);
            self.result.update(cx, |r, cx| r.set_content(out, cx));
        }
        self.result_bar.relayout_pending = true;
        cx.notify();
    }

    fn result_text(&self, cx: &App) -> String {
        self.result.read(cx).content.to_string()
    }

    fn ops_row(&self, skin: &'static Skin, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .child(ghost_action(
                "中文转Unicode",
                "unicode-op-to",
                skin, cx,
                |this, _ev, _window, cx| this.apply(cx, to_unicode_escape),
            ))
            .child(ghost_action(
                "Unicode转中文",
                "unicode-op-from",
                skin, cx,
                |this, _ev, _window, cx| this.apply(cx, from_unicode_escape),
            ))
    }
}

impl ScrollBarHost for UnicodeView {
    fn scroll_bar(&mut self, index: usize) -> &mut ScrollBarState {
        if index == 0 {
            &mut self.input_bar
        } else {
            &mut self.result_bar
        }
    }
}

impl Render for UnicodeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        self.input_bar.schedule_relayout(window, cx.entity_id());
        self.result_bar.schedule_relayout(window, cx.entity_id());

        let header = tool_header("Unicode 转换", skin, self.state.clone(), cx);

        // ---- 左栏：原始输入 ----
        let left_card = div()
            .flex()
            .flex_col()
            .gap_3()
            .flex_1()
            .bg(skin.surface)
            .border_1()
            .border_color(skin.border)
            .rounded(px(12.))
            .shadow(skin.shade())
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_color(skin.text)
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("原始文本（支持多行）"),
                    )
                    .child(ghost_action(
                        "清空",
                        "unicode-clear",
                        skin, cx,
                        |this, _ev, _window, cx| {
                            this.input.update(cx, |input, cx| input.clear(cx));
                            this.result.update(cx, |r, cx| r.clear(cx));
                            cx.notify();
                        },
                    )),
            )
            .child(
                scroll_area(
                    "unicode-input",
                    0,
                    &self.input_scroll,
                    self.input_bar.dragging,
                    skin,
                    cx,
                    self.input.clone(),
                )
                .flex_grow(1.0)
                .min_h(px(0.)),
            );

        // ---- 右栏：结果（只读） ----
        let status_label: Option<Div> = if self.result.read(cx).content.is_empty() {
            None
        } else {
            Some(
                div()
                    .text_color(skin.text_muted)
                    .text_size(px(12.))
                    .child("正常"),
            )
        };
        let right_card = div()
            .flex()
            .flex_col()
            .gap_3()
            .flex_1()
            .bg(skin.surface)
            .border_1()
            .border_color(skin.border)
            .rounded(px(12.))
            .shadow(skin.shade())
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_color(skin.text)
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("结果（只读）"),
                            )
                            .child(status_label.unwrap_or_else(|| div())),
                    )
                    .child(ghost_action(
                        "复制",
                        "unicode-copy",
                        skin, cx,
                        |this, _ev, _window, cx| {
                            let text = this.result_text(cx);
                            if !text.is_empty() {
                                cx.write_to_clipboard(ClipboardItem::new_string(text));
                            }
                        },
                    )),
            )
            .child(
                scroll_area(
                    "unicode-result",
                    1,
                    &self.result_scroll,
                    self.result_bar.dragging,
                    skin,
                    cx,
                    self.result.clone(),
                )
                .flex_grow(1.0)
                .min_h(px(0.)),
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
                    .gap_4()
                    .p(px(32.))
                    .w_full()
                    .flex_grow(1.)
                    .min_h(px(0.))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_4()
                            .items_stretch()
                            .w_full()
                            .flex_grow(1.)
                            .min_h(px(0.))
                            .child(left_card)
                            .child(right_card),
                    )
                    .child(self.ops_row(skin, cx)),
            )
    }
}
