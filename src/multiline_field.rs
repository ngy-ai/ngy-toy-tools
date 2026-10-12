//! 多行输入字段：把 `TextInput`（多行模式）包进固定高度、内部自绘滚动条的容器。
//!
//! 与 JSON 页的多行输入保持一致：支持换行、内容超出时输入框内部滚动，而不是撑高整个卡片。
//! 用法（工具页只需持有一个 `Entity<MultilineFieldView>` 即可，无需自己实现 `ScrollBarHost`）：
//!
//! ```ignore
//! let input = TextInput::new_multiline(cx, "提示", 3);
//! let field = cx.new(|cx| MultilineFieldView::new(input.clone(), 140., cx));
//! // render 里：.child(field.clone())
//! ```

use crate::scroll_area::{scroll_area, ScrollBarHost, ScrollBarState};
use crate::text_input::TextInput;
use crate::theme::{self};
use gpui_kit::prelude::*;
use gpui_kit::{px, Context, Entity, Render, ScrollHandle, Subscription, Window};

/// 固定的多行输入字段（一个输入框 + 一条自绘滚动条 + 固定高度容器）。
pub struct MultilineFieldView {
    input: Entity<TextInput>,
    scroll: ScrollHandle,
    bar: ScrollBarState,
    /// 容器可见高度（px）。
    height: f32,
    /// 输入内容变化时跟随重绘（滚动条滑块高度要跟着内容量走）。
    _watch: Subscription,
}

impl MultilineFieldView {
    pub fn new(input: Entity<TextInput>, height: f32, cx: &mut Context<Self>) -> Self {
        let watch = cx.observe(&input, |this, _input, cx| {
            this.bar.relayout_pending = true;
            cx.notify();
        });
        Self {
            input,
            scroll: ScrollHandle::new(),
            bar: ScrollBarState::new(),
            height,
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
        .h(px(self.height))
    }
}
