//! UUID 生成工具页（UUID v4）。

use crate::state::AppState;
use crate::tool_card::{ghost_action, theme, tool_header};
use gpui::prelude::*;
use gpui::ClipboardItem;
use gpui::{div, px, rgb, App, Context, Entity, FontWeight, Render, Window};
use uuid::Uuid;

pub struct UuidView {
    state: Entity<AppState>,
    value: String,
}

impl UuidView {
    pub fn new(state: Entity<AppState>, _cx: &mut App) -> Self {
        Self {
            state,
            value: Uuid::new_v4().to_string(),
        }
    }

    fn regenerate(&mut self) {
        self.value = Uuid::new_v4().to_string();
    }
}

impl Render for UuidView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = tool_header("UUID 生成", self.state.clone(), cx);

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
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .text_size(px(13.))
                    .child("当前 UUID v4："),
            )
            .child(
                div()
                    .text_color(rgb(theme::ACCENT))
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .child(self.value.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(ghost_action(
                        "重新生成",
                        "uuid-regen",
                        cx,
                        |this, _ev, _window, cx| {
                            this.regenerate();
                            cx.notify();
                        },
                    ))
                    .child(ghost_action(
                        "复制",
                        "uuid-copy",
                        cx,
                        move |this, _ev, _window, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(this.value.clone()));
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
