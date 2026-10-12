//! HMAC-SHA256 工具页。
//!
//! 布局：左栏「密钥 + 消息」（可编辑多行）｜右栏「HMAC 结果」（只读多行输入框），
//! 输入实时计算；下边一排操作按钮。

use crate::multiline_field::MultilineFieldView;
use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, tool_header};
use crate::theme::{self, Skin};
use gpui_kit::prelude::*;
use gpui_kit::ClipboardItem;
use gpui_kit::{div, px, App, Context, Entity, FontWeight, Render, Subscription, Window};
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub struct HmacView {
    state: Entity<AppState>,
    key: Entity<TextInput>,
    key_field: Entity<MultilineFieldView>,
    message: Entity<TextInput>,
    msg_field: Entity<MultilineFieldView>,
    result: Entity<TextInput>,
    result_field: Entity<MultilineFieldView>,
    _key_watch: Subscription,
    _msg_watch: Subscription,
}

impl HmacView {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let key = TextInput::new_multiline(cx, "密钥（任意字符串）", 3);
        let key_field = cx.new(|cx| MultilineFieldView::new(key.clone(), cx));
        let message = TextInput::new_multiline(cx, "待签名的消息", 3);
        let msg_field = cx.new(|cx| MultilineFieldView::new(message.clone(), cx));
        let result = TextInput::new_multiline_readonly(cx, "结果将显示在这里（只读）", 1);
        let result_field = cx.new(|cx| MultilineFieldView::new(result.clone(), cx));
        let _key_watch = cx.observe(&key, |this, _input, cx| this.recompute(cx));
        let _msg_watch = cx.observe(&message, |this, _input, cx| this.recompute(cx));
        Self {
            state,
            key,
            key_field,
            message,
            msg_field,
            result,
            result_field,
            _key_watch,
            _msg_watch,
        }
    }

    /// 根据当前密钥 + 消息重新计算 HMAC，写入右侧只读框。
    fn recompute(&mut self, cx: &mut Context<Self>) {
        let k = self.key.read(cx).content.to_string();
        let m = self.message.read(cx).content.to_string();
        let out = match HmacSha256::new_from_slice(k.as_bytes()) {
            Ok(mut mac) => {
                mac.update(m.as_bytes());
                hex::encode(&mac.finalize().into_bytes()[..])
            }
            Err(_) => "（密钥无效）".to_string(),
        };
        self.result.update(cx, |r, cx| r.set_content(out, cx));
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
                "hmac-copy-result",
                skin, cx,
                |this, _ev, _window, cx| {
                    let text = this.result_text(cx);
                    if !text.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    }
                },
            ))
            .child(ghost_action(
                "清空",
                "hmac-clear",
                skin, cx,
                |this, _ev, _window, cx| {
                    this.key.update(cx, |k, cx| k.clear(cx));
                    this.message.update(cx, |m, cx| m.clear(cx));
                    this.result.update(cx, |r, cx| r.clear(cx));
                    cx.notify();
                },
            ))
    }
}

impl Render for HmacView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        let header = tool_header("HMAC-SHA256", skin, self.state.clone(), cx);

        // 左栏：密钥 + 消息（可编辑）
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
                    .child("密钥"),
            )
            .child(self.key_field.clone())
            .child(
                div()
                    .text_color(skin.text)
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("消息"),
            )
            .child(self.msg_field.clone());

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
                    .child("HMAC 结果（只读）"),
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
