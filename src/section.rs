//! 工具分类块：在首页"工具列表"区按分类垂直堆叠。
//!
//! 每个分类块 = 分类标题 + 工具卡片网格。

use crate::model::{Category, TOOLS};
use crate::state::AppState;
use crate::tool_card::ToolCard;
use crate::theme::{self};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, App, Context, Entity, FontWeight, Render, Window};

/// 单个分类块：标题 + 工具网格。
pub struct CategorySection {
    category: Category,
    tools: Vec<Entity<ToolCard>>,
}

impl CategorySection {
    pub fn new(category: Category, state: Entity<AppState>, cx: &mut App) -> Self {
        let tools: Vec<Entity<ToolCard>> = TOOLS
            .iter()
            .filter(|t| t.category == category)
            .map(|t| {
                let card = ToolCard::new(t.clone(), state.clone());
                cx.new(|_| card)
            })
            .collect();

        Self { category, tools }
    }

    /// 返回该分类块对应的分类（供首页 Tab 过滤使用）。
    pub fn category(&self) -> Category {
        self.category
    }

    /// 该分类下是否没有工具（首页据此跳过空分类块）。
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }
}

impl Render for CategorySection {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        let mut block = div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full();

        // 分类标题（带靛蓝竖条）
        block = block.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .w(px(4.))
                        .h(px(18.))
                        .rounded(px(2.))
                        .bg(skin.primary),
                )
                .child(
                    div()
                        .text_color(skin.text)
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .child(self.category.section_title().to_string()),
                ),
        );

        // 工具卡片网格
        let cards_row = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap_6()
            .w_full()
            .children(self.tools.iter().cloned());

        block.child(cards_row)
    }
}
