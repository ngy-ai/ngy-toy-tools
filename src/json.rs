//! JSON 格式化工具页。
//!
//! 布局：左栏「原始 JSON」（可编辑多行）｜右栏「结果」（只读多行输入框），
//! 下方一排转换操作。六种转换：
//! - 格式化 / 压缩：解析 JSON 后重新序列化（解析失败会在结果区给出原始错误）。
//! - 中文转Unicode / Unicode转中文：按字符做 `\uXXXX` 互转（含代理对），不解析 JSON。
//! - 添加转义 / 去除转义：JSON 字符串字面量内容的转义与还原。

use crate::scroll_area::{scroll_area, ScrollBarHost, ScrollBarState};
use crate::state::AppState;
use crate::text_input::TextInput;
use crate::tool_card::{ghost_action, tool_header};
use crate::theme::{self, Skin};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, ClipboardItem, Context, Div, Entity, FontWeight, Hsla, Render, ScrollHandle,
    Subscription, Window,
};
use std::ops::Range;

pub struct JsonView {
    state: Entity<AppState>,
    input: Entity<TextInput>,
    input_scroll: ScrollHandle,
    input_bar: ScrollBarState,
    result: Entity<TextInput>,
    result_scroll: ScrollHandle,
    result_bar: ScrollBarState,
    /// 当前结果是否为错误（用于状态标签）。
    error: Option<String>,
    /// 输入内容变化时跟随重绘（滚动条滑块高度要跟着内容量走）。
    _input_watch: Subscription,
}

impl JsonView {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let input = TextInput::new_multiline(cx, "粘贴或输入 JSON，支持多行", 8);
        // 输入与结果都上 JSON 高亮：结果区里的错误信息是纯文本，扫不到 token 就不着色。
        input.update(cx, |input, cx| input.set_highlighter(json_highlight, cx));
        let result = TextInput::new_multiline_readonly(cx, "结果将显示在这里（只读）", 1);
        result.update(cx, |result, cx| result.set_highlighter(json_highlight, cx));
        let input_watch = cx.observe(&input, |this, _input, cx| {
            // 内容变了，滚动条的偏移上限也变了，补一帧让滑块跟上。
            this.input_bar.relayout_pending = true;
            this.result_bar.relayout_pending = true;
            cx.notify();
        });

        Self {
            state,
            input,
            input_scroll: ScrollHandle::new(),
            input_bar: ScrollBarState::new(),
            result,
            result_scroll: ScrollHandle::new(),
            result_bar: ScrollBarState::new(),
            error: None,
            _input_watch: input_watch,
        }
    }

    /// 执行一次转换：取输入 → 转换 → 结果写进右侧只读框（输入为空则清空结果）。
    fn apply(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&str) -> Result<String, String>) {
        let text = self.input.read(cx).content.trim().to_string();
        if text.is_empty() {
            self.result.update(cx, |r, cx| r.clear(cx));
            self.error = None;
        } else {
            match f(&text) {
                Ok(out) => {
                    self.result.update(cx, |r, cx| r.set_content(out, cx));
                    self.error = None;
                }
                Err(e) => {
                    self.result.update(cx, |r, cx| r.set_content(e.clone(), cx));
                    self.error = Some(e);
                }
            }
        }
        self.result_bar.relayout_pending = true;
        cx.notify();
    }

    fn result_text(&self, cx: &App) -> String {
        self.result.read(cx).content.to_string()
    }

    fn ops_row(&self, skin: &'static Skin, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .child(ghost_action(
                "格式化",
                "json-op-format",
                skin, cx,
                |this, _ev, _window, cx| this.apply(cx, format_json),
            ))
            .child(ghost_action(
                "压缩",
                "json-op-compact",
                skin, cx,
                |this, _ev, _window, cx| this.apply(cx, compact_json),
            ))
            .child(ghost_action(
                "中文转Unicode",
                "json-op-to-unicode",
                skin, cx,
                |this, _ev, _window, cx| this.apply(cx, |s| Ok(to_unicode_escape(s))),
            ))
            .child(ghost_action(
                "Unicode转中文",
                "json-op-from-unicode",
                skin, cx,
                |this, _ev, _window, cx| this.apply(cx, |s| Ok(from_unicode_escape(s))),
            ))
            .child(ghost_action(
                "添加转义",
                "json-op-escape",
                skin, cx,
                |this, _ev, _window, cx| this.apply(cx, |s| Ok(add_escape(s))),
            ))
            .child(ghost_action(
                "去除转义",
                "json-op-unescape",
                skin, cx,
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
        let skin = theme::skin(cx);
        self.input_bar.schedule_relayout(window, cx.entity_id());
        self.result_bar.schedule_relayout(window, cx.entity_id());

        let header = tool_header("JSON 格式化", skin, self.state.clone(), cx);

        // ---- 左栏：原始输入 ----
        let left_card = div()
            .flex()
            .flex_col()
            .gap_3()
            .flex_1()
            .bg(skin.surface)
            .border_1()
            .border_color(skin.border)
            .rounded(px(12.))
            .shadow(skin.shade())
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_color(skin.text)
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("原始 JSON（支持多行）"),
                    )
                    .child(ghost_action(
                        "清空",
                        "json-clear",
                        skin, cx,
                        |this, _ev, _window, cx| {
                            this.input.update(cx, |input, cx| input.clear(cx));
                            this.result.update(cx, |r, cx| r.clear(cx));
                            this.error = None;
                            cx.notify();
                        },
                    )),
            )
            .child(
                scroll_area(
                    "json-input",
                    0,
                    &self.input_scroll,
                    self.input_bar.dragging,
                    skin,
                    cx,
                    self.input.clone(),
                )
                .flex_grow(1.0)
                .min_h(px(0.)),
            );

        // ---- 右栏：结果（只读） ----
        let status_label: Option<Div> = match &self.error {
            Some(_) => Some(
                div()
                    .text_color(skin.danger)
                    .text_size(px(12.))
                    .child("解析失败"),
            ),
            None if !self.result.read(cx).content.is_empty() => Some(
                div()
                    .text_color(skin.text_muted)
                    .text_size(px(12.))
                    .child("正常"),
            ),
            None => None,
        };
        let right_card = div()
            .flex()
            .flex_col()
            .gap_3()
            .flex_1()
            .bg(skin.surface)
            .border_1()
            .border_color(skin.border)
            .rounded(px(12.))
            .shadow(skin.shade())
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_color(skin.text)
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("结果（只读）"),
                            )
                            .child(status_label.unwrap_or_else(|| div())),
                    )
                    .child(ghost_action(
                        "复制",
                        "json-copy",
                        skin, cx,
                        |this, _ev, _window, cx| {
                            let text = this.result_text(cx);
                            if !text.is_empty() {
                                cx.write_to_clipboard(ClipboardItem::new_string(text));
                            }
                        },
                    )),
            )
            .child(
                scroll_area(
                    "json-result",
                    1,
                    &self.result_scroll,
                    self.result_bar.dragging,
                    skin,
                    cx,
                    self.result.clone(),
                )
                .flex_grow(1.0)
                .min_h(px(0.)),
            );

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(skin.canvas)
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p(px(32.))
                    .w_full()
                    // 内容区吃掉顶栏之外的全部高度，卡片行再往下传给两张卡片，
                    // 卡片里的多行输入框才能一路撑到底（而不是固定高度留一片空白）。
                    .flex_grow(1.)
                    .min_h(px(0.))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_4()
                            .items_stretch()
                            .w_full()
                            .flex_grow(1.)
                            .min_h(px(0.))
                            .child(left_card)
                            .child(right_card),
                    )
                    .child(self.ops_row(skin, cx)),
            )
    }
}

// ===================== JSON 语法高亮 =====================

/// JSON 语法高亮：扫一遍内容，给出「哪些字节区间该用什么颜色」。
///
/// 只做词法近似（不建语法树），所以残缺/非法 JSON 也能正常上色 —— 编辑器里最该有的
/// 行为就是边打边着色，不该因为少一个括号整篇掉色。颜色全部来自皮肤，实现里不写死色值。
pub(crate) fn json_highlight(src: &str, skin: &Skin) -> Vec<(Range<usize>, Hsla)> {
    // 每帧全量跑一次，成本与长度线性相关；超大文本直接放弃上色，保住打字流畅。
    const MAX_HIGHLIGHT_BYTES: usize = 200_000;
    if src.len() > MAX_HIGHLIGHT_BYTES {
        return Vec::new();
    }

    let bytes = src.as_bytes();
    let mut spans: Vec<(Range<usize>, Hsla)> = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                // 字符串：吃到配对的 `"` 为止，`\"` 不算结束。
                let start = i;
                i += 1;
                while i < bytes.len() {
                    match bytes[i] {
                        b'\\' => i += 2,
                        b'"' => {
                            i += 1;
                            break;
                        }
                        _ => i += 1,
                    }
                }
                let end = i.min(bytes.len());

                // 跳过空白后跟冒号的字符串是键名，其余当字符串值。
                let mut look = end;
                while look < bytes.len() && bytes[look].is_ascii_whitespace() {
                    look += 1;
                }
                let color = if bytes.get(look) == Some(&b':') {
                    skin.syntax_key
                } else {
                    skin.syntax_string
                };
                spans.push((start..end, color));
                i = end;
            }
            b'0'..=b'9' | b'-' | b'+' => {
                let start = i;
                i += 1;
                while i < bytes.len()
                    && matches!(bytes[i], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
                {
                    i += 1;
                }
                spans.push((start..i, skin.syntax_number));
            }
            b't' | b'f' | b'n' => {
                let rest = &src[i..];
                match ["true", "false", "null"]
                    .into_iter()
                    .find(|kw| rest.starts_with(kw))
                {
                    Some(kw) => {
                        spans.push((i..i + kw.len(), skin.syntax_literal));
                        i += kw.len();
                    }
                    None => i += 1,
                }
            }
            b'{' | b'}' | b'[' | b']' | b',' | b':' => {
                spans.push((i..i + 1, skin.syntax_punct));
                i += 1;
            }
            _ => i += 1,
        }
    }

    spans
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
pub(crate) fn to_unicode_escape(input: &str) -> String {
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
pub(crate) fn from_unicode_escape(input: &str) -> String {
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

    #[test]
    fn highlight_classifies_json_tokens() {
        let skin = &crate::theme::LIGHT;
        let src = r#"{"a": 1, "b": "x", "c": true}"#;
        let spans = json_highlight(src, skin);
        let color_of = |needle: &str| {
            let at = src.find(needle).expect("needle 一定在源串里");
            spans
                .iter()
                .find(|(range, _)| range.start <= at && at < range.end)
                .map(|(_, color)| *color)
        };

        assert_eq!(color_of("\"a\""), Some(skin.syntax_key));
        assert_eq!(color_of("1"), Some(skin.syntax_number));
        assert_eq!(color_of("\"x\""), Some(skin.syntax_string));
        assert_eq!(color_of("true"), Some(skin.syntax_literal));
        assert_eq!(color_of("{"), Some(skin.syntax_punct));
    }
}
