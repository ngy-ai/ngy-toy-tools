//! UUID 生成工具页（UUID v4）。

use crate::state::AppState;
use crate::tool_card::{ghost_action, tool_header};
use crate::theme::{self};
use gpui_kit::prelude::*;
use gpui_kit::ClipboardItem;
use gpui_kit::{div, px, App, Context, Entity, FontWeight, Render, Window};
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
        let skin = theme::skin(cx);
        let header = tool_header("UUID 生成", skin, self.state.clone(), cx);

        let block = div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(skin.surface)
            .border_1()
            .border_color(skin.border)
            .rounded(px(12.))
            .shadow(skin.shade())
            .p(px(24.))
            .w_full()
            .child(
                div()
                    .text_color(skin.text_muted)
                    .text_size(px(13.))
                    .child("当前 UUID v4："),
            )
            .child(
                div()
                    .text_color(skin.primary)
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
                        skin, cx,
                        |this, _ev, _window, cx| {
                            this.regenerate();
                            cx.notify();
                        },
                    ))
                    .child(ghost_action(
                        "复制",
                        "uuid-copy",
                        skin, cx,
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
                    .child(block),
            )
    }
}
