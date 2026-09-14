//! JSON 格式化工具页。
//!
//! 结构：多行输入框（固定高度 + 内部滚动）→ 一行转换操作 → 结果区（可滚动、可复制、可回填）。
//! 六种转换：
//! - 格式化 / 压缩：解析 JSON 后重新序列化（解析失败会在结果区给出原始错误）。
//! - 中文转Unicode / Unicode转中文：按字符做 `\uXXXX` 互转（含代理对），不解析 JSON。
//! - 添加转义 / 去除转义：JSON 字符串字面量内容的转义与还原。

use crate::scroll_area::{scroll_area, ScrollBarHost, ScrollBarState};
use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, theme, tool_header};
use gpui::prelude::*;
use gpui::{
    div, px, rgb, ClipboardItem, Context, Entity, FontWeight, Render, ScrollHandle, SharedString,
    Styled, Subscription, Window,
};

/// 输入框可见高度（px）。
const INPUT_HEIGHT: f32 = 200.;
/// 结果区可见高度（px）。
const RESULT_HEIGHT: f32 = 180.;

pub struct JsonView {
    state: Entity<AppState>,
    input: Entity<TextInput>,
    input_scroll: ScrollHandle,
    input_bar: ScrollBarState,
    result_scroll: ScrollHandle,
    result_bar: ScrollBarState,
    /// 最近一次转换的结果：`Ok` 为正常输出，`Err` 为错误提示。
    result: Option<Result<String, String>>,
    /// 输入内容变化时跟随重绘（滚动条滑块的高度要跟着内容量走）。
    _input_watch: Subscription,
}

impl JsonView {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let input = TextInput::new_multiline(cx, "粘贴或输入 JSON，支持多行", 8);
        let input_watch = cx.observe(&input, |this, _input, cx| {
            // 内容变了，滚动条的偏移上限也变了，补一帧让滑块跟上。
            this.input_bar.relayout_pending = true;
            cx.notify();
        });

        Self {
            state,
            input,
            input_scroll: ScrollHandle::new(),
            input_bar: ScrollBarState::new(),
            result_scroll: ScrollHandle::new(),
            result_bar: ScrollBarState::new(),
            result: None,
            _input_watch: input_watch,
        }
    }

    /// 执行一次转换：取输入 → 转换 → 结果放右边（输入为空则清空结果）。
    fn apply(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&str) -> Result<String, String>) {
        let text = self.input.read(cx).content.trim().to_string();
        self.result = if text.is_empty() { None } else { Some(f(&text)) };
        self.result_bar.relayout_pending = true;
        cx.notify();
    }

    /// 结果区文本 + 颜色（未操作 / 正常 / 出错三态）。
    fn result_view(&self) -> (SharedString, u32) {
        match &self.result {
            Some(Ok(text)) => (text.clone().into(), theme::TEXT_PRIMARY),
            Some(Err(err)) => (err.clone().into(), theme::DANGER),
            None => ("（还没有结果：在上面输入内容后点一个转换按钮）".into(), theme::TEXT_MUTED),
        }
    }

    fn result_text(&self) -> Option<String> {
        match &self.result {
            Some(Ok(text)) => Some(text.clone()),
            Some(Err(err)) => Some(err.clone()),
            None => None,
        }
    }

    fn ops_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .child(ghost_action(
                "格式化",
                "json-op-format",
                cx,
                |this, _ev, _window, cx| this.apply(cx, format_json),
            ))
            .child(ghost_action(
                "压缩",
                "json-op-compact",
                cx,
                |this, _ev, _window, cx| this.apply(cx, compact_json),
            ))
            .child(ghost_action(
                "中文转Unicode",
                "json-op-to-unicode",
                cx,
                |this, _ev, _window, cx| this.apply(cx, |s| Ok(to_unicode_escape(s))),
            ))
            .child(ghost_action(
                "Unicode转中文",
                "json-op-from-unicode",
                cx,
                |this, _ev, _window, cx| this.apply(cx, |s| Ok(from_unicode_escape(s))),
            ))
            .child(ghost_action(
                "添加转义",
                "json-op-escape",
                cx,
                |this, _ev, _window, cx| this.apply(cx, |s| Ok(add_escape(s))),
            ))
            .child(ghost_action(
                "去除转义",
                "json-op-unescape",
                cx,
                |this, _ev, _window, cx| this.apply(cx, |s| Ok(remove_escape(s))),
            ))
    }
}

impl ScrollBarHost for JsonView {
    fn scroll_bar(&mut self, index: usize) -> &mut ScrollBarState {
        if index == 0 {
            &mut self.input_bar
        } else {
            &mut self.result_bar
        }
    }
}

impl Render for JsonView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.input_bar.schedule_relayout(window, cx.entity_id());
        self.result_bar.schedule_relayout(window, cx.entity_id());

        let header = tool_header("JSON 格式化", self.state.clone(), cx);
        let (result_text, result_color) = self.result_view();

        // ---- 输入卡片 ----
        let input_card = div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(rgb(theme::BG_CARD))
            .border_1()
            .border_color(rgb(theme::BORDER))
            .rounded(px(12.))
            .shadow(theme::shade())
            .p(px(24.))
            .w(px(720.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("输入 JSON（支持多行）"),
                    )
                    .child(ghost_action(
                        "清空",
                        "json-clear",
                        cx,
                        |this, _ev, _window, cx| {
                            this.input.update(cx, |input, cx| input.clear(cx));
                            this.result = None;
                            cx.notify();
                        },
                    )),
            )
            // 多行输入：固定高度 + 内部滚动（滚动条由 scroll_area 自绘）。
            .child(
                scroll_area(
                    "json-input",
                    0,
                    &self.input_scroll,
                    self.input_bar.dragging,
                    cx,
                    self.input.clone(),
                )
                .h(px(INPUT_HEIGHT)),
            )
            .child(self.ops_row(cx));

        // ---- 结果卡片 ----
        let result_body = div()
            .flex()
            .flex_col()
            .w_full()
            .bg(rgb(theme::BG_PAGE))
            .border_1()
            .border_color(rgb(theme::BORDER))
            .rounded(px(10.))
            .p(px(14.))
            .text_size(px(13.))
            .line_height(px(20.))
            .text_color(rgb(result_color))
            .child(result_text);

        let result_card = div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(rgb(theme::BG_CARD))
            .border_1()
            .border_color(rgb(theme::BORDER))
            .rounded(px(12.))
            .shadow(theme::shade())
            .p(px(24.))
            .w(px(720.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("结果"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            // 把结果回填到输入框，方便接着做下一步转换。
                            .child(ghost_action(
                                "↑ 用作输入",
                                "json-result-to-input",
                                cx,
                                |this, _ev, _window, cx| {
                                    if let Some(text) = this.result_text() {
                                        this.input.update(cx, |input, cx| input.set_content(text, cx));
                                    }
                                },
                            ))
                            .child(ghost_action(
                                "复制",
                                "json-copy",
                                cx,
                                |this, _ev, _window, cx| {
                                    if let Some(text) = this.result_text() {
                                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                                    }
                                },
                            )),
                    ),
            )
            .child(
                scroll_area(
                    "json-result",
                    1,
                    &self.result_scroll,
                    self.result_bar.dragging,
                    cx,
                    result_body,
                )
                .h(px(RESULT_HEIGHT)),
            );

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(rgb(theme::BG_PAGE))
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .items_start()
                    .p(px(32.))
                    .w_full()
                    .child(input_card)
                    .child(result_card),
            )
    }
}

// ===================== 转换实现（纯函数，便于单测） =====================

/// 解析 JSON 并美化（2 空格缩进）；解析失败返回原始错误信息。
fn format_json(input: &str) -> Result<String, String> {
    let value: serde_json::Value =
        serde_json::from_str(input).map_err(|err| format!("JSON 解析错误：{}", err))?;
    serde_json::to_string_pretty(&value).map_err(|err| format!("序列化失败：{}", err))
}

/// 解析 JSON 并压成一行。
fn compact_json(input: &str) -> Result<String, String> {
    let value: serde_json::Value =
        serde_json::from_str(input).map_err(|err| format!("JSON 解析错误：{}", err))?;
    serde_json::to_string(&value).map_err(|err| format!("序列化失败：{}", err))
}

/// 把非 ASCII 字符转成 `\uXXXX`（BMP 外的字符会拆成代理对），ASCII 原样保留。
fn to_unicode_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch.is_ascii() {
            out.push(ch);
            continue;
        }
        let mut buf = [0u16; 2];
        for unit in ch.encode_utf16(&mut buf) {
            out.push_str(&format!("\\u{:04X}", unit));
        }
    }
    out
}

/// 把 `\uXXXX`（含 `\uD83D\uDE00` 这类代理对）还原成字符，其余原样保留。
fn from_unicode_escape(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < chars.len() {
        if let Some((ch, consumed)) = parse_u_escape(&chars, i) {
            out.push(ch);
            i += consumed;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// 添加转义：转成 JSON 字符串字面量的内容（不含首尾引号），
/// 即 `"` → `\"`、`\` → `\\`、换行 → `\n` 等。中文保持原样。
fn add_escape(input: &str) -> String {
    let quoted = serde_json::to_string(input).unwrap_or_default();
    // 去掉 serde_json 加上的首尾引号（都是 ASCII，按字节切安全）。
    if quoted.len() >= 2 {
        quoted[1..quoted.len() - 1].to_string()
    } else {
        quoted
    }
}

/// 去除转义：还原 `\"` `\\` `\n` `\r` `\t` `\b` `\f` `\/` 与 `\uXXXX`，其余原样保留。
fn remove_escape(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '\\' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        match chars.get(i + 1) {
            Some('n') => {
                out.push('\n');
                i += 2;
            }
            Some('r') => {
                out.push('\r');
                i += 2;
            }
            Some('t') => {
                out.push('\t');
                i += 2;
            }
            Some('b') => {
                out.push('\u{0008}');
                i += 2;
            }
            Some('f') => {
                out.push('\u{000C}');
                i += 2;
            }
            Some('"') => {
                out.push('"');
                i += 2;
            }
            Some('\'') => {
                out.push('\'');
                i += 2;
            }
            Some('/') => {
                out.push('/');
                i += 2;
            }
            Some('\\') => {
                out.push('\\');
                i += 2;
            }
            Some('u') | Some('U') => match parse_u_escape(&chars, i) {
                Some((ch, consumed)) => {
                    out.push(ch);
                    i += consumed;
                }
                None => {
                    out.push('\\');
                    i += 1;
                }
            },
            // 未知转义/末尾孤立反斜杠：原样保留。
            _ => {
                out.push('\\');
                i += 1;
            }
        }
    }
    out
}

/// 解析 `\uXXXX`（或成对的代理对），`i` 指向 `\`。
/// 返回 (字符, 消耗的 char 数)，不是合法转义则返回 `None`。
fn parse_u_escape(chars: &[char], i: usize) -> Option<(char, usize)> {
    if chars.get(i) != Some(&'\\') {
        return None;
    }
    if !matches!(chars.get(i + 1), Some('u') | Some('U')) {
        return None;
    }
    let hi = hex4(chars, i + 2)?;

    // 高位代理 + 低位代理 → 合成一个字符。
    if (0xD800..=0xDBFF).contains(&hi)
        && chars.get(i + 6) == Some(&'\\')
        && matches!(chars.get(i + 7), Some('u') | Some('U'))
    {
        if let Some(lo) = hex4(chars, i + 8) {
            if (0xDC00..=0xDFFF).contains(&lo) {
                let code = 0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00);
                if let Some(ch) = char::from_u32(code) {
                    return Some((ch, 12));
                }
            }
        }
    }

    char::from_u32(hi).map(|ch| (ch, 6))
}

/// 解析 4 位十六进制。
fn hex4(chars: &[char], start: usize) -> Option<u32> {
    if start + 4 > chars.len() {
        return None;
    }
    let mut value = 0u32;
    for k in 0..4 {
        value = value * 16 + chars[start + k].to_digit(16)?;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_and_compact() {
        assert_eq!(format_json("{\"a\":1}").unwrap(), "{\n  \"a\": 1\n}");
        assert_eq!(compact_json("{\n  \"a\": 1\n}").unwrap(), "{\"a\":1}");
        assert!(format_json("{oops}").is_err());
        assert!(compact_json("\"未闭合").is_err());
    }

    #[test]
    fn unicode_escape_keeps_ascii() {
        assert_eq!(to_unicode_escape("a中b"), "a\\u4E2Db");
        assert_eq!(to_unicode_escape("{\"名字\":\"小马\"}"), "{\"\\u540D\\u5B57\":\"\\u5C0F\\u9A6C\"}");
    }

    #[test]
    fn unicode_escape_roundtrip() {
        for s in ["中文", "{\"k\":\"值 value\"}", "emoji 😀 与 𠮷"] {
            assert_eq!(from_unicode_escape(&to_unicode_escape(s)), s);
        }
    }

    #[test]
    fn from_unicode_escape_handles_surrogate_pair() {
        // BMP 外字符（😀 U+1F600）在 UTF-16 里是两个 code unit。
        assert_eq!(from_unicode_escape("\\uD83D\\uDE00"), "😀");
        assert_eq!(from_unicode_escape("\\u4E2D"), "中");
        // 小写十六进制与非法转义原样保留。
        assert_eq!(from_unicode_escape("\\u4e2d"), "中");
        assert_eq!(from_unicode_escape("\\uZZZZ"), "\\uZZZZ");
    }

    #[test]
    fn escape_roundtrip() {
        let raw = "a\"b\\c\nd\te";
        let escaped = add_escape(raw);
        assert_eq!(escaped, "a\\\"b\\\\c\\nd\\te");
        assert_eq!(remove_escape(&escaped), raw);
        // `\/` 是合法 JSON 转义但 serde 不会产出，去除时也要能还原。
        assert_eq!(remove_escape("a\\/b"), "a/b");
    }
}
