//! 多行输入字段：把 `TextInput`（多行模式）包进「内部自绘滚动条」的容器。
//!
//! 与 JSON 页的多行输入保持一致：支持换行、内容超出时输入框内部滚动，而不是撑高整个卡片。
//! 高度交给父容器决定 —— 放在卡片里时卡片要能算出确定高度（内容区 `flex_grow`），
//! 字段自己用 `flex_grow` 吃掉标题行剩下的空间，于是输入框总是铺满卡片。
//!
//! 用法（工具页只需持有一个 `Entity<MultilineFieldView>` 即可，无需自己实现 `ScrollBarHost`）：
//!
//! ```ignore
//! let input = TextInput::new_multiline(cx, "提示", 3);
//! let field = cx.new(|cx| MultilineFieldView::new(input.clone(), cx));
//! // render 里：.child(field.clone())
//! ```

use crate::scroll_area::{scroll_area, ScrollBarHost, ScrollBarState};
use crate::text_input::TextInput;
use crate::theme::{self};
use gpui_kit::prelude::*;
use gpui_kit::{px, Context, Entity, Render, ScrollHandle, Subscription, Window};

/// 多行输入字段（一个输入框 + 一条自绘滚动条），高度由父容器分配。
pub struct MultilineFieldView {
    input: Entity<TextInput>,
    scroll: ScrollHandle,
    bar: ScrollBarState,
    /// 输入内容变化时跟随重绘（滚动条滑块高度要跟着内容量走）。
    _watch: Subscription,
}

impl MultilineFieldView {
    pub fn new(input: Entity<TextInput>, cx: &mut Context<Self>) -> Self {
        let watch = cx.observe(&input, |this, _input, cx| {
            this.bar.relayout_pending = true;
            cx.notify();
        });
        Self {
            input,
            scroll: ScrollHandle::new(),
            bar: ScrollBarState::new(),
            _watch: watch,
        }
    }
}

impl ScrollBarHost for MultilineFieldView {
    fn scroll_bar(&mut self, _index: usize) -> &mut ScrollBarState {
        &mut self.bar
    }
}

impl Render for MultilineFieldView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        self.bar.schedule_relayout(window, cx.entity_id());
        scroll_area(
            "mlf-input",
            0,
            &self.scroll,
            self.bar.dragging,
            skin,
            cx,
            self.input.clone(),
        )
        // 撑满卡片里标题行之外的空间；`min_h(0)` 压掉 flex 的默认最小高度，
        // 否则内容再高也只会把卡片顶大，不会在字段内部滚动。
        .flex_grow(1.0)
        .min_h(px(0.))
    }
}
