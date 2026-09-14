//! 首页主组件：品牌头部 + 顶部 Tab 栏 + 下方按分类分组的工具列表。
//!
//! 工具列表区是唯一的可滚动区域：内容超出时纵向滚动，右侧有一条自绘滚动条
//! （本版本 GPUI 不会为 `Overflow::Scroll` 容器自动绘制滚动条）。

use crate::model::Category;
use crate::section::CategorySection;
use crate::state::AppState;
use crate::tool_card::theme;
use gpui::prelude::*;
use gpui::{
    div, px, rgb, App, Context, Entity, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Render, ScrollHandle, Styled, Window,
};

/// 右侧滚动条的几何参数（px）。
const BAR_PAD: f32 = 6.; // 轨道上下留白
const BAR_WIDTH: f32 = 10.; // 轨道宽度（即可点击区域宽度）
const BAR_RIGHT: f32 = 6.; // 轨道距内容区右边缘
const BAR_MIN_THUMB: f32 = 32.; // 滑块最小高度

/// 首页视图。
pub struct HomeView {
    state: Entity<AppState>,
    sections: Vec<Entity<CategorySection>>,
    /// 内容区滚动句柄：既驱动滚动，也供滚动条读取位置与总量。
    scroll: ScrollHandle,
    /// 是否正在拖动滑块。
    dragging: bool,
    /// 按下时鼠标相对滑块顶部的偏移，拖动过程中保持不变，避免滑块跳位。
    grab_offset: f32,
    /// 首帧读不到 `max_offset`（要等布局/prepaint 完成），补一次重绘让滚动条出现。
    needs_scrollbar_relayout: bool,
}

impl HomeView {
    pub fn new(state: Entity<AppState>, cx: &mut App) -> Self {
        let sections: Vec<Entity<CategorySection>> = Category::ENABLED
            .iter()
            .map(|cat| {
                let cat = *cat;
                let state = state.clone();
                cx.new(move |cx| CategorySection::new(cat, state, cx))
            })
            .collect();

        Self {
            state,
            sections,
            scroll: ScrollHandle::new(),
            dragging: false,
            grab_offset: 0.,
            needs_scrollbar_relayout: true,
        }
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

    /// 按滚动条上的鼠标 y 定位内容。
    fn scroll_to_bar_y(&self, mouse_y: f32) {
        let offset = Self::offset_for_bar_y(&self.scroll, mouse_y, self.grab_offset);
        self.scroll.set_offset(Point::new(px(0.), offset));
    }

    fn render_brand(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .px(px(40.))
            .py(px(20.))
            .bg(rgb(theme::BG_CARD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(40.))
                    .h(px(40.))
                    .rounded(px(11.))
                    .bg(rgb(theme::ACCENT))
                    .text_color(rgb(0xFFFFFF))
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .child("⚡"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .child("DevTools 工具箱"),
                    )
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .text_size(px(12.))
                            .child("开发者常用小工具，即开即用"),
                    ),
            )
    }

    fn render_tab_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self
            .state
            .read_with(cx, |s, _| s.current_category);

        let mut bar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_6()
            .px(px(40.))
            .py(px(14.))
            .bg(rgb(theme::BG_CARD))
            .border_b_1()
            .border_color(rgb(theme::BORDER));

        // 顶部 Tab 栏：固定「全部」+ 动态遍历已启用分类（排除 All）。
        let mut tabs: Vec<(&str, Category)> = vec![("全部", Category::All)];
        for &cat in Category::ENABLED {
            if cat != Category::All {
                tabs.push((cat.label(), cat));
            }
        }

        for (label, cat) in tabs {
            let active = current == cat;
            let label = label.to_string();
            let state = self.state.clone();

            let tab = div()
                .relative()
                .text_color(rgb(if active {
                    theme::ACCENT
                } else {
                    theme::TAB_INACTIVE
                }))
                .text_size(px(15.))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .cursor_pointer()
                .px(px(4.))
                .hover(|style| style.text_color(rgb(theme::ACCENT)))
                .child(label.clone())
                .child(
                    div()
                        .absolute()
                        .bottom(px(-14.))
                        .left(px(0.))
                        .w_full()
                        .h(px(2.))
                        .rounded(px(2.))
                        .bg(if active {
                            rgb(theme::ACCENT)
                        } else {
                            rgb(0xFFFFFF)
                        }),
                )
                .id(label)
                .on_click(cx.listener(move |this, _ev, _window, cx| {
                    // 切换分类后回到列表顶部，避免停留在上一个分类的滚动位置。
                    this.scroll.set_offset(Point::new(px(0.), px(0.)));
                    state.update(cx, |s, _| s.select(cat));
                    cx.notify();
                }));

            bar = bar.child(tab);
        }

        bar
    }

    /// 右侧自绘滚动条：滑块位置跟随内容偏移；点击轨道跳转，按住可拖动。
    fn render_scrollbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = Self::thumb_metrics(&self.scroll);

        let mut track = div()
            .absolute()
            .top(px(BAR_PAD))
            .bottom(px(BAR_PAD))
            .right(px(BAR_RIGHT))
            .w(px(BAR_WIDTH))
            .rounded(px(BAR_WIDTH / 2.))
            .id("home-scrollbar")
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _window, cx| {
                    let Some((_, thumb_h, thumb_top)) = Self::thumb_metrics(&this.scroll) else {
                        return;
                    };
                    let rel = f32::from(ev.position.y)
                        - f32::from(this.scroll.bounds().top())
                        - BAR_PAD;
                    // 抓在滑块上就保持抓取点，点在轨道空白处则让滑块中心对齐鼠标。
                    this.grab_offset = if rel >= thumb_top && rel <= thumb_top + thumb_h {
                        rel - thumb_top
                    } else {
                        thumb_h / 2.
                    };
                    this.dragging = true;
                    this.scroll_to_bar_y(f32::from(ev.position.y));
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _window, cx| {
                if !this.dragging {
                    return;
                }
                this.scroll_to_bar_y(f32::from(ev.position.y));
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _window, _cx| {
                    this.dragging = false;
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _window, _cx| {
                    this.dragging = false;
                }),
            );

        let Some((_, thumb_h, thumb_top)) = metrics else {
            // 内容未溢出：不显示轨道与滑块。
            return track;
        };

        let thumb_bg = if self.dragging {
            theme::SCROLLBAR_THUMB_ACTIVE
        } else {
            theme::SCROLLBAR_THUMB
        };

        track = track.bg(rgb(theme::SCROLLBAR_TRACK)).child(
            div()
                .absolute()
                .top(px(thumb_top))
                .left(px(0.))
                .w_full()
                .h(px(thumb_h))
                .rounded(px(BAR_WIDTH / 2.))
                .bg(rgb(thumb_bg))
                .hover(|s| s.bg(rgb(theme::SCROLLBAR_THUMB_ACTIVE))),
        );

        track
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 滚动总量要等首帧布局/prepaint 之后才知道，补一次重绘让滚动条显示出来。
        if self.needs_scrollbar_relayout {
            self.needs_scrollbar_relayout = false;
            let this = cx.entity_id();
            window.on_next_frame(move |_, cx| cx.notify(this));
        }

        // 品牌头部
        let brand = self.render_brand();
        // 顶部 Tab 栏
        let tab_bar = self.render_tab_bar(cx);
        // 右侧滚动条
        let scrollbar = self.render_scrollbar(cx);

        let current = self
            .state
            .read_with(cx, |s, _| s.current_category);

        // 下方内容区（可滚动，填满剩余空间）
        let content = div()
            .flex()
            .flex_col()
            .gap_8()
            .p(px(40.))
            .w_full()
            .flex_grow(1.0)
            // flex 项默认 min-height:auto，会被内容撑高，从而撑破父容器、自己内部不再溢出。
            // 压到 0 才能被限制在剩余高度内，进而真正产生内部滚动。
            .min_h(px(0.))
            // `overflow_y_scroll` / `track_scroll` 定义在 `StatefulInteractiveElement` 上，
            // 必须先 `.id()`；直接改 style 字段则只会设置样式、不会登记滚动状态。
            .id("home-content")
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(
                self.sections
                    .iter()
                    .filter(|s| {
                        let section = s.read(cx);
                        // 空分类（没有工具的）不渲染，避免只剩一个空标题。
                        !section.is_empty()
                            && (current == Category::All || section.category() == current)
                    })
                    .cloned(),
            );

        // 页面整体
        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(rgb(theme::BG_PAGE))
            .child(brand)
            .child(tab_bar)
            // 内容区 + 覆盖在右侧留白上的滚动条
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .w_full()
                    .flex_grow(1.0)
                    .min_h(px(0.))
                    .child(content)
                    .child(scrollbar),
            )
    }
}
