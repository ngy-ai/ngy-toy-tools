//! 皮肤切换控件：「跟随系统 / 深色 / 浅色」三段式。
//!
//! 三项互斥且覆盖全部 [`Preference`]（见 `theme::tests::exactly_one_option_is_selected_*`），
//! 选中项用主色实心填充 —— 比菜单里的 `●` 标记更省一层缩进对齐的麻烦。

use crate::theme::{self, Preference, Skin};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, Context, FontWeight, Render};

/// 皮肤切换控件。
///
/// `skin` 声明成 `&'static Skin`：皮肤实例是 `LazyLock` 静态量，
/// 传给 `hover` 这类 `'static` 闭包时不会因为借用寿命被拒。
pub fn skin_picker<V: Render>(skin: &'static Skin, cx: &mut Context<V>) -> impl IntoElement {
    let current = theme::preference(cx);

    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .rounded(px(9.))
        .bg(skin.canvas)
        .border_1()
        .border_color(skin.border);

    for option in Preference::OPTIONS {
        let selected = option.is_selected(current);

        row = row.child(
            div()
                .id(format!("skin-option-{}", option.key()))
                .cursor_pointer()
                .px(px(10.))
                .py(px(4.))
                .rounded(px(7.))
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if selected {
                    skin.on_primary
                } else {
                    skin.text_muted
                })
                .bg(if selected { skin.primary } else { skin.canvas })
                .hover(move |style| {
                    if selected {
                        style.bg(skin.primary_hover)
                    } else {
                        style.text_color(skin.primary)
                    }
                })
                .child(option.label())
                .on_click(cx.listener(move |_this, _ev, window, cx| {
                    // 内部已做去重（相同偏好直接返回），这里不用再判一次。
                    theme::set_preference(option, window, cx);
                })),
        );
    }

    row
}
