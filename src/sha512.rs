//! SHA512 哈希工具页。
//!
//! 布局：左栏「输入文本」（可编辑多行）｜右栏「SHA512 结果」（只读多行输入框），
//! 输入实时计算；下边一排操作按钮。

use crate::multiline_field::MultilineFieldView;
use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, tool_header};
use crate::theme::{self, Skin};
use gpui_kit::prelude::*;
use gpui_kit::ClipboardItem;
use gpui_kit::{div, px, App, Context, Entity, FontWeight, Render, Subscription, Window};
use sha2::{Digest, Sha512};

pub struct Sha512View {
    state: Entity<AppState>,
    input: Entity<TextInput>,
    input_field: Entity<MultilineFieldView>,
    result: Entity<TextInput>,
    result_field: Entity<MultilineFieldView>,
    _watch: Subscription,
}

impl Sha512View {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let input = TextInput::new_multiline(cx, "输入要计算 SHA512 的字符串", 3);
        let input_field = cx.new(|cx| MultilineFieldView::new(input.clone(), cx));
        let result = TextInput::new_multiline_readonly(cx, "结果将显示在这里（只读）", 1);
        let result_field = cx.new(|cx| MultilineFieldView::new(result.clone(), cx));
        let _watch = cx.observe(&input, |this, _input, cx| {
            let s = this.input.read(cx).content.to_string();
            if s.is_empty() {
                this.result.update(cx, |r, cx| r.clear(cx));
            } else {
                let out = this.hash(cx);
                this.result.update(cx, |r, cx| r.set_content(out, cx));
            }
        });
        Self {
            state,
            input,
            input_field,
            result,
            result_field,
            _watch,
        }
    }

    fn hash(&self, cx: &App) -> String {
        let s = self.input.read(cx).content.to_string();
        let mut hasher = Sha512::new();
        hasher.update(s.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    fn result_text(&self, cx: &App) -> String {
        self.result.read(cx).content.to_string()
    }

    fn actions_row(&self, skin: &'static Skin, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .child(ghost_action(
                "复制结果",
                "sha512-copy-result",
                skin, cx,
                |this, _ev, _window, cx| {
                    let text = this.result_text(cx);
                    if !text.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    }
                },
            ))
            .child(ghost_action(
                "清空输入",
                "sha512-clear",
                skin, cx,
                |this, _ev, _window, cx| {
                    this.input.update(cx, |i, cx| i.clear(cx));
                    this.result.update(cx, |r, cx| r.clear(cx));
                    cx.notify();
                },
            ))
    }
}

impl Render for Sha512View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        let header = tool_header("SHA512 哈希", skin, self.state.clone(), cx);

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
                    .text_color(skin.text)
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("输入文本"),
            )
            .child(self.input_field.clone());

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
                    .text_color(skin.text)
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("SHA512 结果（只读）"),
            )
            .child(self.result_field.clone());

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
                    .child(self.actions_row(skin, cx)),
            )
    }
}
