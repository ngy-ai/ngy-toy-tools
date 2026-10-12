//! 单个工具卡片 + 通用顶栏 / 按钮组件。
//!
//! 卡片结构（自上而下）：
//!   ┌────────────────────────────────────┐
//!   │  🕒 (图标)                ☆        │  ← 彩色图标块（左）/ 收藏（右）
//!   │                                    │
//!   │  时间戳转换                         │  ← 工具名称（半粗）
//!   │  Unix 时间戳与日期互转              │  ← 描述（灰）
//!   │  ──────────────────────────────    │
//!   │  👍 推荐                  使用 →   │  ← 底部操作区
//!   └────────────────────────────────────┘
//!
//! 点击卡片进入对应工具页（由 `state.open_tool` 驱动全局路由切换）。
//!
//! 本模块所有颜色都取自 [`Skin`]（两套皮肤 = 两列颜色）：这里只写 `skin.xxx`，
//! 不写任何 `if 深色`。需要的皮肤实例由调用方在自己的 `render` 里 `theme::skin(cx)` 取好传进来。

use crate::model::Tool;
use crate::skin_picker::skin_picker;
use crate::state::AppState;
use crate::theme::{self, Skin};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, rgb, Context, Entity, FontWeight, Render, Window};

/// 工具页通用顶栏：返回按钮 + 标题 + 皮肤切换。
pub fn tool_header<V>(
    title: &str,
    skin: &'static Skin,
    state: Entity<AppState>,
    cx: &mut Context<V>,
) -> impl IntoElement
where
    V: Render,
{
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_3()
        .px(px(40.))
        .h(px(64.))
        .bg(skin.surface)
        .border_b_1()
        .border_color(skin.border)
        .shadow(skin.shade())
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .id("tool-back")
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px(px(12.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .text_color(skin.text_muted)
                        .text_size(px(14.))
                        .hover(move |s| s.bg(skin.canvas))
                        .child("←")
                        .child("返回")
                        .on_click(cx.listener(move |_this, _ev, _window, cx| {
                            state.update(cx, |s, cx| {
                                s.back_home();
                                cx.notify();
                            });
                        })),
                )
                .child(
                    div()
                        .text_color(skin.text)
                        .text_size(px(18.))
                        .font_weight(FontWeight::BOLD)
                        .child(title.to_string()),
                ),
        )
        // 工具页里也能直接换皮肤，不必退回首页。
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_end()
                .flex_grow(1.)
                .child(skin_picker(skin, cx)),
        )
}

/// 次级操作按钮（浅色填充：用于「复制」「重新生成」等）。
pub fn ghost_action<V>(
    label: &str,
    id: &str,
    skin: &'static Skin,
    cx: &mut Context<V>,
    handler: impl Fn(&mut V, &gpui_kit::ClickEvent, &mut Window, &mut Context<V>) + 'static,
) -> impl IntoElement
where
    V: Render,
{
    div()
        .id(id.to_string())
        .cursor_pointer()
        .px(px(14.))
        .py(px(7.))
        .rounded(px(8.))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(skin.primary_soft)
        .text_color(skin.primary)
        .hover(move |s| s.bg(skin.primary).text_color(skin.on_primary))
        .child(label.to_string())
        .on_click(cx.listener(handler))
}

/// 主操作按钮（实心填充）。
pub fn solid_action<V>(
    label: &str,
    id: &str,
    skin: &'static Skin,
    cx: &mut Context<V>,
    handler: impl Fn(&mut V, &gpui_kit::ClickEvent, &mut Window, &mut Context<V>) + 'static,
) -> impl IntoElement
where
    V: Render,
{
    div()
        .id(id.to_string())
        .cursor_pointer()
        .px(px(16.))
        .py(px(8.))
        .rounded(px(8.))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(skin.primary)
        .text_color(skin.on_primary)
        .hover(move |s| s.bg(skin.primary_hover))
        .child(label.to_string())
        .on_click(cx.listener(handler))
}

pub struct ToolCard {
    tool: Tool,
    state: Entity<AppState>,
}

impl ToolCard {
    pub fn new(tool: Tool, state: Entity<AppState>) -> Self {
        Self { tool, state }
    }
}

impl Render for ToolCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        let t = &self.tool;
        let tool_id = t.id;

        let card = div()
            .flex()
            .flex_col()
            .bg(skin.surface)
            .border_1()
            .border_color(skin.border)
            .rounded(px(14.))
            .p(px(20.))
            .gap(px(14.))
            .w(px(248.))
            // 高度交给内容决定：写死 168 会把底部操作区顶到卡片外（实际内容更高）。
            .min_h(px(176.))
            .shadow(skin.shade())
            .cursor_pointer()
            .hover(move |s| {
                s.shadow(skin.shade_hover())
                    .border_color(skin.primary)
            })
            .id(format!("card-{}", tool_id))
            .on_click(cx.listener(move |this, _ev, _window, cx| {
                let id = tool_id;
                this.state.update(cx, |s, cx| {
                    s.open_tool(id);
                    cx.notify();
                });
            }));

        // 顶部行：彩色图标块 + 收藏星
        let top = div()
            .flex()
            .flex_row()
            .justify_between()
            .items_center()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(44.))
                    .h(px(44.))
                    .rounded(px(12.))
                    // 工具品牌色是数据（`model::TOOLS` 里的 `color`），不随皮肤换；
                    // 只把不透明度交给皮肤：深色底上要更实一点才看得见。
                    .bg(rgb(t.color).opacity(skin.tint_alpha))
                    .text_size(px(22.))
                    .child(t.icon.to_string()),
            )
            .child(
                div()
                    .text_color(skin.text_faint)
                    .text_size(px(16.))
                    .child("☆"),
            );

        // 中间标题 + 描述
        let body = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_color(skin.text)
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t.name.to_string()),
            )
            .child(
                div()
                    .text_color(skin.text_muted)
                    .text_size(px(12.5))
                    .child(t.description.to_string()),
            );

        // 底部分割线 + 操作区（`mt_auto` 让它贴在卡片底部）
        let footer = div()
            .flex()
            .flex_row()
            .justify_between()
            .items_center()
            .mt_auto()
            .pt(px(8.))
            .border_t_1()
            .border_color(skin.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_color(skin.text_faint)
                    .text_size(px(11.5))
                    .child(if t.recommended { "👍 推荐" } else { "" }),
            )
            .child(solid_action(
                "使用 →",
                "card-use",
                skin,
                cx,
                move |this, _ev, _window, cx| {
                    let id = tool_id;
                    this.state.update(cx, |s, cx| {
                        s.open_tool(id);
                        cx.notify();
                    });
                },
            ));

        card.child(top).child(body).child(footer)
    }
}
