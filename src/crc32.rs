//! CRC32 校验工具页。
//!
//! 输入文本，计算其 CRC32 校验值（十进制与十六进制）；「复制」写入剪贴板。

use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, theme, tool_header};
use gpui::prelude::*;
use gpui::ClipboardItem;
use gpui::{div, px, rgb, App, Context, Entity, FontWeight, Render, Window};
use crc32fast::Hasher;

pub struct Crc32View {
    state: Entity<AppState>,
    input: Entity<TextInput>,
}

impl Crc32View {
    pub fn new(state: Entity<AppState>, cx: &mut App) -> Self {
        let input = TextInput::new(cx, "输入要计算 CRC32 的文本");
        Self { state, input }
    }

    fn crc(&self, cx: &App) -> u32 {
        let s = self.input.read(cx).content.to_string();
        let mut hasher = Hasher::new();
        hasher.update(s.as_bytes());
        hasher.finalize()
    }
}

impl Render for Crc32View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let crc = self.crc(cx);
        let header = tool_header("CRC32 校验", self.state.clone(), cx);
        let hex = format!("0x{:08X}", crc);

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
                            .child("CRC32："),
                    )
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .text_size(px(15.))
                            .child(format!("{}  {}", crc, hex)),
                    )
                    .child(ghost_action(
                        "复制",
                        "crc32-copy",
                        cx,
                        move |this, _ev, _window, cx| {
                            let text = format!("{}", this.crc(cx));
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
