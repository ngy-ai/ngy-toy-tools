//! 首页主组件：品牌头部 + 顶部 Tab 栏 + 下方按分类分组的工具列表。

use crate::model::Category;
use crate::section::CategorySection;
use crate::state::AppState;
use crate::tool_card::theme;
use gpui::prelude::*;
use gpui::{div, px, rgb, App, Context, Entity, FontWeight, Render, Window};

/// 首页视图。
pub struct HomeView {
    state: Entity<AppState>,
    sections: Vec<Entity<CategorySection>>,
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

        Self { state, sections }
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

        // 顶部仅展示当前已启用且非 "Other" 的分类。
        // "其它工具" 在下方列表区作为独立的分类块呈现。
        let tabs: &[(&str, Category)] = &[("全部", Category::All), ("开发工具", Category::DevTools)];

        for (label, cat) in tabs {
            let active = current == *cat;
            let label = label.to_string();
            let cat = *cat;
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
                .on_click(cx.listener(move |_, _ev, _window, cx| {
                    state.update(cx, |s, _| s.select(cat));
                    cx.notify();
                }));

            bar = bar.child(tab);
        }

        bar
    }
}

impl Render for HomeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 品牌头部
        let brand = self.render_brand();
        // 顶部 Tab 栏
        let tab_bar = self.render_tab_bar(cx);

        // 下方内容区
        let current = self
            .state
            .read_with(cx, |s, _| s.current_category);

        let content = div()
            .flex()
            .flex_col()
            .gap_8()
            .p(px(40.))
            .w_full()
            .children(
                self.sections
                    .iter()
                    .filter(|s| current == Category::All || s.read(cx).category() == current)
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
            .child(content)
    }
}
