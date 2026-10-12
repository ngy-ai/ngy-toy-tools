//! 可滚动区域 + 自绘滚动条。
//!
//! 本版本 GPUI 不会为 `Overflow::Scroll` 容器自动绘制滚动条（原生滚动条控件在
//! 未引入的 `gpui_component` crate 里），因此这里用 `ScrollHandle` 的几何信息自绘一条：
//! 点击轨道跳转、按住滑块拖动。
//!
//! 用法（使用方视图需实现 [`ScrollBarHost`]，以便滚动条就地读写自己的拖动状态）：
//!
//! ```ignore
//! // 1) 视图里放一个 ScrollBarState 字段，构造时 ScrollBarState::new()
//! // 2) render 里先补帧：self.bar.schedule_relayout(window, cx.entity_id());
//! // 3) 用 scroll_area(...) 包住滚动内容，并自行决定容器高度
//! .child(scroll_area("json-input", 0, &self.scroll, self.bar.dragging, skin, cx, content).h(px(220.)))
//! ```
//!
//! 注意：滚动条是**内联渲染**的（不是独立子视图），因为滚轮滚动时 GPUI 只会
//! `notify` 当前视图，独立子视图不会重绘，滑块就会停在原地不动。

use crate::theme::Skin;
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, Context, Div, EntityId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Render, ScrollHandle, SharedString, Stateful, Styled, Window,
};

/// 右侧滚动条的几何参数（px）。
const BAR_PAD: f32 = 6.; // 轨道上下留白
const BAR_WIDTH: f32 = 10.; // 轨道宽度（即可点击区域宽度）
const BAR_RIGHT: f32 = 6.; // 轨道距内容区右边缘
const BAR_MIN_THUMB: f32 = 32.; // 滑块最小高度

/// 一条自绘滚动条的状态，由使用它的视图持有。
pub struct ScrollBarState {
    pub dragging: bool,
    /// 按下时鼠标相对滑块顶部的偏移，拖动过程中保持不变，避免滑块跳位。
    pub grab_offset: f32,
    /// 首帧读不到 `max_offset`（要等本轮布局/prepaint 完成），以及内容高度变化后，
    /// 都需要补一次重绘，滚动条才会跟着更新。
    pub relayout_pending: bool,
}

impl ScrollBarState {
    pub fn new() -> Self {
        Self {
            dragging: false,
            grab_offset: 0.,
            relayout_pending: true,
        }
    }

    /// 需要时补一次重绘（幂等：一次补帧只会补一帧）。
    ///
    /// 在视图的 `render` 里调用；`view` 传 `cx.entity_id()`。
    pub fn schedule_relayout(&mut self, window: &mut Window, view: EntityId) {
        if self.relayout_pending {
            self.relayout_pending = false;
            window.on_next_frame(move |_, cx| cx.notify(view));
        }
    }
}

impl Default for ScrollBarState {
    fn default() -> Self {
        Self::new()
    }
}

/// 视图需提供按序号索引的滚动条状态（一个视图可能有多条滚动条）。
pub trait ScrollBarHost: Render {
    fn scroll_bar(&mut self, index: usize) -> &mut ScrollBarState;
}

/// 滑块几何：(轨道可用高度, 滑块高度, 滑块顶部偏移)。
/// 内容没有溢出时返回 `None`（此时不需要滚动条）。
fn thumb_metrics(scroll: &ScrollHandle) -> Option<(f32, f32, f32)> {
    let viewport_h = f32::from(scroll.bounds().size.height);
    let max_y = f32::from(scroll.max_offset().y);
    if viewport_h <= 0. || max_y <= 0. {
        return None;
    }

    let usable = (viewport_h - BAR_PAD * 2.).max(1.);
    let ratio = viewport_h / (viewport_h + max_y);
    let thumb_h = (usable * ratio).clamp(BAR_MIN_THUMB.min(usable), usable);
    let travel = usable - thumb_h;
    let progress = (-f32::from(scroll.offset().y) / max_y).clamp(0., 1.);
    Some((usable, thumb_h, progress * travel))
}

/// 把滚动条上的鼠标 y（窗口坐标）换算成内容区滚动偏移。
fn offset_for_bar_y(scroll: &ScrollHandle, mouse_y: f32, grab_offset: f32) -> Pixels {
    let viewport = scroll.bounds();
    let viewport_h = f32::from(viewport.size.height);
    let max_y = f32::from(scroll.max_offset().y);
    if viewport_h <= 0. || max_y <= 0. {
        return px(0.);
    }

    let usable = (viewport_h - BAR_PAD * 2.).max(1.);
    let ratio = viewport_h / (viewport_h + max_y);
    let thumb_h = (usable * ratio).clamp(BAR_MIN_THUMB.min(usable), usable);
    let travel = (usable - thumb_h).max(1.);

    let rel = f32::from(viewport.top()) + BAR_PAD + grab_offset;
    let progress = ((mouse_y - rel) / travel).clamp(0., 1.);
    px(-progress * max_y)
}

/// 可滚动内容区 + 覆盖在右侧的自绘滚动条。
///
/// `id` 同时用作滚动容器的元素 id（必须唯一）；`index` 是该滚动条在视图里的序号；
/// `skin` 由调用方在自己的 `render` 里取好传进来（滚动条颜色也随皮肤）。
/// 返回的 `Div` 已经带 `relative`，高度/伸缩请由调用方设置（`h(px(...))` 或 `flex_grow(1.)`）。
pub fn scroll_area<V, E>(
    id: &str,
    index: usize,
    scroll: &ScrollHandle,
    dragging: bool,
    skin: &'static Skin,
    cx: &mut Context<V>,
    content: E,
) -> Div
where
    V: ScrollBarHost,
    E: IntoElement,
{
    let metrics = thumb_metrics(scroll);

    // ---- 轨道 + 滑块（绝对定位覆盖在内容区右侧）----
    let drag_scroll = scroll.clone();
    let move_scroll = scroll.clone();

    let mut track: Stateful<Div> = div()
        .absolute()
        .top(px(BAR_PAD))
        .bottom(px(BAR_PAD))
        .right(px(BAR_RIGHT))
        .w(px(BAR_WIDTH))
        .rounded(px(BAR_WIDTH / 2.))
        .id(SharedString::from(format!("{}-scrollbar", id)))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                let Some((_, thumb_h, thumb_top)) = thumb_metrics(&drag_scroll) else {
                    return;
                };
                let rel = f32::from(ev.position.y)
                    - f32::from(drag_scroll.bounds().top())
                    - BAR_PAD;
                // 抓在滑块上就保持抓取点，点在轨道空白处则让滑块中心对齐鼠标。
                let grab_offset = if rel >= thumb_top && rel <= thumb_top + thumb_h {
                    rel - thumb_top
                } else {
                    thumb_h / 2.
                };

                let y = offset_for_bar_y(&drag_scroll, f32::from(ev.position.y), grab_offset);
                let bar = this.scroll_bar(index);
                bar.grab_offset = grab_offset;
                bar.dragging = true;
                drag_scroll.set_offset(Point::new(px(0.), y));
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _window, cx| {
            let bar = this.scroll_bar(index);
            if !bar.dragging {
                return;
            }
            let y = offset_for_bar_y(&move_scroll, f32::from(ev.position.y), bar.grab_offset);
            move_scroll.set_offset(Point::new(px(0.), y));
            cx.notify();
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |this, _ev: &MouseUpEvent, _window, _cx| {
                this.scroll_bar(index).dragging = false;
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(move |this, _ev: &MouseUpEvent, _window, _cx| {
                this.scroll_bar(index).dragging = false;
            }),
        );

    // 内容未溢出：不画轨道与滑块（但要保留 on_mouse_up 等监听，拖动状态不能卡住）。
    if let Some((_, thumb_h, thumb_top)) = metrics {
        let thumb_bg = if dragging {
            skin.scrollbar_thumb_active
        } else {
            skin.scrollbar_thumb
        };
        track = track.bg(skin.scrollbar_track).child(
            div()
                .absolute()
                .top(px(thumb_top))
                .left(px(0.))
                .w_full()
                .h(px(thumb_h))
                .rounded(px(BAR_WIDTH / 2.))
                .bg(thumb_bg)
                .hover(move |s| s.bg(skin.scrollbar_thumb_active)),
        );
    }

    // ---- 滚动容器 ----
    // `overflow_y_scroll` / `track_scroll` 定义在 `StatefulInteractiveElement` 上，
    // 必须先 `.id()` 把 `Div` 升格为 `Stateful<Div>`。
    let scroller = div()
        .id(SharedString::from(id.to_string()))
        // 滚动容器自身要是 flex 容器，里面的内容才能用 `flex_grow` 铺满可视高度；
        // 默认的块布局下子元素不是 flex 项，`flex_grow` 会被静默忽略。
        .flex()
        .flex_col()
        .flex_grow(1.0)
        // flex 项默认 min-height:auto，会被内容撑高而不产生内部滚动，压到 0 才有效。
        .min_h(px(0.))
        .overflow_y_scroll()
        .track_scroll(scroll)
        .child(content);

    div()
        .relative()
        .flex()
        .flex_col()
        .w_full()
        .child(scroller)
        .child(track)
}
