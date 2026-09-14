//! Base64 编解码工具页。
//!
//! 两个方向：原始文本 → Base64（encode）；Base64 串 → 原始文本（decode）。

use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, theme, tool_header};
use gpui::prelude::*;
use gpui::ClipboardItem;
use gpui::{div, px, rgb, App, Context, Entity, FontWeight, Render, Window};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;

pub struct Base64View {
    state: Entity<AppState>,
    encode_input: Entity<TextInput>,
    decode_input: Entity<TextInput>,
}

impl Base64View {
    pub fn new(state: Entity<AppState>, cx: &mut App) -> Self {
        let encode_input = TextInput::new(cx, "输入要编码的文本");
        let decode_input = TextInput::new(cx, "输入 Base64 字符串");
        Self {
            state,
            encode_input,
            decode_input,
        }
    }

    fn encoded(&self, cx: &App) -> Option<String> {
        let bytes = self.encode_input.read(cx).content.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        Some(STANDARD.encode(bytes))
    }

    fn decoded(&self, cx: &App) -> Option<String> {
        let s = self.decode_input.read(cx).content.trim();
        if s.is_empty() {
            return None;
        }
        match STANDARD.decode(s) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(t) => Some(t),
                Err(_) => Some("（解码成功，但结果不是合法 UTF-8 文本）".to_string()),
            },
            Err(_) => Some("（解码失败：非法的 Base64 串）".to_string()),
        }
    }
}

impl Render for Base64View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let encoded = self.encoded(cx);
        let decoded = self.decoded(cx);
        let header = tool_header("Base64 编解码", self.state.clone(), cx);

        let encode_block = div()
            .flex()
            .flex_col()
            .gap_2()
            .bg(rgb(theme::BG_CARD))
            .border_1()
            .border_color(rgb(theme::BORDER))
            .rounded(px(12.))
            .shadow(theme::shade())
            .p(px(24.))
            .w(px(720.))
            .child(
                div()
                    .text_color(rgb(theme::TEXT_PRIMARY))
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("文本 → Base64"),
            )
            .child(self.encode_input.clone())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_SECONDARY))
                            .text_size(px(13.))
                            .child("结果："),
                    )
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .text_size(px(15.))
                            .child(encoded.clone().unwrap_or_else(|| "（请输入文本）".into())),
                    )
                    .child(ghost_action(
                        "复制",
                        "b64-encode-copy",
                        cx,
                        move |this, _ev, _window, cx| {
                            if let Some(text) = this.encoded(cx) {
                                cx.write_to_clipboard(ClipboardItem::new_string(text));
                            }
                        },
                    )),
            );

        let decode_block = div()
            .flex()
            .flex_col()
            .gap_2()
            .bg(rgb(theme::BG_CARD))
            .border_1()
            .border_color(rgb(theme::BORDER))
            .rounded(px(12.))
            .shadow(theme::shade())
            .p(px(24.))
            .w(px(720.))
            .child(
                div()
                    .text_color(rgb(theme::TEXT_PRIMARY))
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Base64 → 文本"),
            )
            .child(self.decode_input.clone())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_SECONDARY))
                            .text_size(px(13.))
                            .child("结果："),
                    )
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .text_size(px(15.))
                            .child(decoded.clone().unwrap_or_else(|| "（请输入 Base64）".into())),
                    )
                    .child(ghost_action(
                        "复制",
                        "b64-decode-copy",
                        cx,
                        move |this, _ev, _window, cx| {
                            if let Some(text) = this.decoded(cx) {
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
            .bg(rgb(theme::BG_PAGE))
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .items_start()
                    .p(px(32.))
                    .w_full()
                    .child(encode_block)
                    .child(decode_block),
            )
    }
}
