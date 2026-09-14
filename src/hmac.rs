//! HMAC-SHA256 工具页。
//!
//! 输入密钥与消息，计算 HMAC-SHA256 十六进制摘要；「复制」写入剪贴板。

use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, theme, tool_header};
use gpui::prelude::*;
use gpui::ClipboardItem;
use gpui::{div, px, rgb, App, Context, Entity, FontWeight, Render, Window};
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub struct HmacView {
    state: Entity<AppState>,
    key: Entity<TextInput>,
    message: Entity<TextInput>,
}

impl HmacView {
    pub fn new(state: Entity<AppState>, cx: &mut App) -> Self {
        let key = TextInput::new(cx, "密钥（任意字符串）");
        let message = TextInput::new(cx, "待签名的消息");
        Self { state, key, message }
    }

    fn mac(&self, cx: &App) -> String {
        let k = self.key.read(cx).content.to_string();
        let m = self.message.read(cx).content.to_string();
        match HmacSha256::new_from_slice(k.as_bytes()) {
            Ok(mut mac) => {
                mac.update(m.as_bytes());
                let result = mac.finalize().into_bytes();
                hex::encode(&result[..])
            }
            Err(_) => "（密钥无效）".to_string(),
        }
    }
}

impl Render for HmacView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mac = self.mac(cx);
        let header = tool_header("HMAC-SHA256", self.state.clone(), cx);

        let block = div()
            .flex()
            .flex_col()
            .gap_3()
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
                    .child("密钥"),
            )
            .child(self.key.clone())
            .child(
                div()
                    .text_color(rgb(theme::TEXT_PRIMARY))
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("消息"),
            )
            .child(self.message.clone())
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
                            .child("HMAC："),
                    )
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .text_size(px(15.))
                            .child(mac.clone()),
                    )
                    .child(ghost_action(
                        "复制",
                        "hmac-copy",
                        cx,
                        move |this, _ev, _window, cx| {
                            let text = this.mac(cx);
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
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
                    .child(block),
            )
    }
}
