//! 首页主组件：品牌头部 + 顶部 Tab 栏 + 下方按分类分组的工具列表。
//!
//! 工具列表区是唯一的可滚动区域（滚动条由 `scroll_area` 自绘）。

use crate::model::Category;
use crate::scroll_area::{scroll_area, ScrollBarHost, ScrollBarState};
use crate::section::CategorySection;
use crate::skin_picker::skin_picker;
use crate::state::AppState;
use crate::theme::{self, Skin};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, Context, Entity, FontWeight, Point, Render, ScrollHandle, Styled, Window,
};

/// 首页视图。
pub struct HomeView {
    state: Entity<AppState>,
    sections: Vec<Entity<CategorySection>>,
    /// 内容区滚动句柄：既驱动滚动，也供滚动条读取位置与总量。
    scroll: ScrollHandle,
    /// 滚动条状态（拖动中 / 首帧补帧）。
    bar: ScrollBarState,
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
            bar: ScrollBarState::new(),
        }
    }

    fn render_brand(&self, skin: &'static Skin, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .px(px(40.))
            .py(px(20.))
            .bg(skin.surface)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(40.))
                            .h(px(40.))
                            .rounded(px(11.))
                            .bg(skin.primary)
                            .text_color(skin.on_primary)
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
                                    .text_color(skin.text)
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::BOLD)
                                    .child("DevTools 工具箱"),
                            )
                            .child(
                                div()
                                    .text_color(skin.text_faint)
                                    .text_size(px(12.))
                                    .child("开发者常用小工具，即开即用"),
                            ),
                    ),
            )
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

    fn render_tab_bar(
        &self,
        skin: &'static Skin,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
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
            .bg(skin.surface)
            .border_b_1()
            .border_color(skin.border);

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
                .text_color(if active {
                    skin.primary
                } else {
                    skin.text_muted
                })
                .text_size(px(15.))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .cursor_pointer()
                .px(px(4.))
                .hover(move |style| style.text_color(skin.primary))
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
                            skin.primary
                        } else {
                            // 未选中项的指示条与 Tab 栏底色同色 = 不可见，
                            // 但保留占位以免选中时整行跳动。
                            skin.surface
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
}

impl ScrollBarHost for HomeView {
    fn scroll_bar(&mut self, _index: usize) -> &mut ScrollBarState {
        &mut self.bar
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        // 滚动总量要等首帧布局/prepaint 之后才知道，补一次重绘让滚动条显示出来。
        self.bar.schedule_relayout(window, cx.entity_id());

        // 品牌头部
        let brand = self.render_brand(skin, cx);
        // 顶部 Tab 栏
        let tab_bar = self.render_tab_bar(skin, cx);

        let current = self
            .state
            .read_with(cx, |s, _| s.current_category);

        // 下方内容区（由 `scroll_area` 负责滚动与自绘滚动条）
        let content = div()
            .flex()
            .flex_col()
            .gap_8()
            .p(px(40.))
            .w_full()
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
            .bg(skin.canvas)
            .child(brand)
            .child(tab_bar)
            // 内容区 + 覆盖在右侧留白上的滚动条
            .child(
                scroll_area("home-content", 0, &self.scroll, self.bar.dragging, skin, cx, content)
                    .flex_grow(1.0)
                    .min_h(px(0.)),
            )
    }
}
