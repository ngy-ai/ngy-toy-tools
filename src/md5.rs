//! MD5 在线加密工具页。
//!
//! 输入任意文本，实时计算其 MD5 十六进制摘要；「复制」按钮写入剪贴板。

use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, theme, tool_header};
use gpui::prelude::*;
use gpui::ClipboardItem;
use gpui::{div, px, rgb, App, Context, Entity, FontWeight, Render, Window};
use md5::{Digest, Md5};

pub struct Md5View {
    state: Entity<AppState>,
    input: Entity<TextInput>,
}

impl Md5View {
    pub fn new(state: Entity<AppState>, cx: &mut App) -> Self {
        let input = TextInput::new(cx, "输入要计算 MD5 的字符串");
        Self { state, input }
    }

    fn hash(&self, cx: &App) -> String {
        let s = self.input.read(cx).content.to_string();
        let mut hasher = Md5::new();
        hasher.update(s.as_bytes());
        let result = hasher.finalize();
        format!("{:x}", result)
    }
}

impl Render for Md5View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hash = self.hash(cx);

        let header = tool_header("MD5 在线加密", self.state.clone(), cx);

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
                    .child("输入文本"),
            )
            .child(self.input.clone())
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
                            .child("MD5："),
                    )
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .text_size(px(15.))
                            .child(hash.clone()),
                    )
                    .child(ghost_action(
                        "复制",
                        "md5-copy",
                        cx,
                        move |this, _ev, _window, cx| {
                            let text = this.hash(cx);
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
