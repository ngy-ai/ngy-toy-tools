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

use crate::model::Tool;
use crate::state::AppState;
use gpui::prelude::*;
use gpui::{div, px, rgb, white, BoxShadow, hsla, Context, Entity, FontWeight, Render, Window};

/// 主题色常量（GPUI 的 `rgb` 接收 0xRRGGBB 形式的 u32）。
pub mod theme {
    use super::*;

    pub const BG_PAGE: u32 = 0xF4F6FB; // 页面底色（淡冷灰）
    pub const BG_CARD: u32 = 0xFFFFFF;
    pub const BORDER: u32 = 0xE6E9F0;
    pub const TEXT_PRIMARY: u32 = 0x1F2430; // 标题
    pub const TEXT_SECONDARY: u32 = 0x6B7280; // 描述 / 计数
    pub const TEXT_MUTED: u32 = 0x9AA3B2;
    pub const DANGER: u32 = 0xDC2626; // 错误提示（红）
    pub const ACCENT: u32 = 0x4F46E5; // 主色（靛蓝）
    pub const ACCENT_HOVER: u32 = 0x4338CA;
    pub const ACCENT_SOFT: u32 = 0xEEF2FF;
    pub const TAB_INACTIVE: u32 = 0x6B7280;
    pub const SCROLLBAR_TRACK: u32 = 0xE9ECF4; // 滚动条轨道
    pub const SCROLLBAR_THUMB: u32 = 0xC3CAD8; // 滚动条滑块
    pub const SCROLLBAR_THUMB_ACTIVE: u32 = 0x9AA3B2; // 悬停 / 拖动中的滑块

    /// 卡片静态阴影。
    pub fn shade() -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(1.), hsla(0., 0., 0., 0.06))
                .blur_radius(px(3.))
                .spread_radius(px(0.)),
        ]
    }

    /// 悬停时更明显、更柔和的浮起阴影。
    pub fn shade_hover() -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(8.), hsla(0.62, 0.45, 0.45, 0.16))
                .blur_radius(px(20.))
                .spread_radius(px(0.)),
        ]
    }
}

/// 工具页通用顶栏：返回按钮 + 标题。供各工具页复用。
pub fn tool_header<V>(
    title: &str,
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
        .bg(rgb(theme::BG_CARD))
        .border_b_1()
        .border_color(rgb(theme::BORDER))
        .shadow(theme::shade())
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
                .text_color(rgb(theme::TEXT_SECONDARY))
                .text_size(px(14.))
                .hover(|s| s.bg(rgb(theme::BG_PAGE)))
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
                .text_color(rgb(theme::TEXT_PRIMARY))
                .text_size(px(18.))
                .font_weight(FontWeight::BOLD)
                .child(title.to_string()),
        )
}

/// 次级操作按钮（浅色填充：用于「复制」「重新生成」等）。
pub fn ghost_action<V>(
    label: &str,
    id: &str,
    cx: &mut Context<V>,
    handler: impl Fn(&mut V, &gpui::ClickEvent, &mut Window, &mut Context<V>) + 'static,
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
        .bg(rgb(theme::ACCENT_SOFT))
        .text_color(rgb(theme::ACCENT))
        .hover(|s| s.bg(rgb(theme::ACCENT)).text_color(white()))
        .child(label.to_string())
        .on_click(cx.listener(handler))
}

/// 主操作按钮（实心填充）。
pub fn solid_action<V>(
    label: &str,
    id: &str,
    cx: &mut Context<V>,
    handler: impl Fn(&mut V, &gpui::ClickEvent, &mut Window, &mut Context<V>) + 'static,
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
        .bg(rgb(theme::ACCENT))
        .text_color(white())
        .hover(|s| s.bg(rgb(theme::ACCENT_HOVER)))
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
        let t = &self.tool;
        let tool_id = t.id;

        let card = div()
            .flex()
            .flex_col()
            .bg(rgb(theme::BG_CARD))
            .border_1()
            .border_color(rgb(theme::BORDER))
            .rounded(px(14.))
            .p(px(20.))
            .gap(px(14.))
            .w(px(248.))
            // 高度交给内容决定：写死 168 会把底部操作区顶到卡片外（实际内容更高）。
            .min_h(px(176.))
            .shadow(theme::shade())
            .cursor_pointer()
            .hover(|s| s.shadow(theme::shade_hover()).border_color(rgb(theme::ACCENT)))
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
                    .bg(rgb(t.color).opacity(0.12))
                    .text_size(px(22.))
                    .child(t.icon.to_string()),
            )
            .child(
                div()
                    .text_color(rgb(theme::TEXT_MUTED))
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
                    .text_color(rgb(theme::TEXT_PRIMARY))
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t.name.to_string()),
            )
            .child(
                div()
                    .text_color(rgb(theme::TEXT_SECONDARY))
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
            .border_color(rgb(theme::BORDER))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .text_size(px(11.5))
                    .child(if t.recommended { "👍 推荐" } else { "" }),
            )
            .child(solid_action(
                "使用 →",
                "card-use",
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
