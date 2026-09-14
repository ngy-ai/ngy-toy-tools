//! JSON 格式化（美化 + 校验）工具页。

use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, theme, tool_header};
use gpui::prelude::*;
use gpui::ClipboardItem;
use gpui::{div, px, rgb, App, Context, Entity, FontWeight, Render, Window};

pub struct JsonView {
    state: Entity<AppState>,
    input: Entity<TextInput>,
}

impl JsonView {
    pub fn new(state: Entity<AppState>, cx: &mut App) -> Self {
        let input = TextInput::new(cx, "粘贴 JSON，如 {\"a\":1,\"b\":[2,3]}");
        Self { state, input }
    }

    fn formatted(&self, cx: &App) -> Option<String> {
        let s = self.input.read(cx).content.trim();
        if s.is_empty() {
            return None;
        }
        match serde_json::from_str::<serde_json::Value>(s) {
            Ok(v) => Some(serde_json::to_string_pretty(&v).unwrap_or_else(|_| s.to_string())),
            Err(e) => Some(format!("（JSON 解析错误：{}）", e)),
        }
    }
}

impl Render for JsonView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let formatted = self.formatted(cx);
        let header = tool_header("JSON 格式化", self.state.clone(), cx);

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
                    .child("输入 JSON"),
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
                            .child("结果："),
                    )
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .text_size(px(14.))
                            .child(formatted.clone().unwrap_or_else(|| "（请输入 JSON）".into())),
                    )
                    .child(ghost_action(
                        "复制",
                        "json-copy",
                        cx,
                        move |this, _ev, _window, cx| {
                            if let Some(text) = this.formatted(cx) {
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
                    .child(block),
            )
    }
}
