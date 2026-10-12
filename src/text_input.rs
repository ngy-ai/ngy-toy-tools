//! 文本输入框组件（移植自 gpui `examples/input.rs`，并扩展多行模式）。
//!
//! 此版本的 gpui 没有内置输入框，这里复用官方示例实现的 `TextInput`
//! （实现 `EntityInputHandler` + `Focusable`，含光标、选中、剪贴板等）。
//!
//! 对外提供：
//! - `TextInput::new(cx, placeholder)`：单行输入。
//! - `TextInput::new_multiline(cx, placeholder, min_rows)`：多行输入，自动换行、
//!   高度随内容增长；把它包进固定高度的 `scroll_area` 即可获得内部滚动。
//! - 一次性 `register_keys(cx)`。

use crate::theme;
use std::ops::Range;

use gpui_kit::actions;
use gpui_kit::ClipboardItem;
use gpui_kit::{
    div, fill, point, prelude::*, px, relative, size, App, AvailableSpace,
    Bounds, Context, CursorStyle, ElementId, ElementInputHandler, Entity, EntityInputHandler,
    FocusHandle, Focusable, GlobalElementId, Hsla, InspectorElementId, KeyBinding, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point, ShapedLine,
    SharedString, Size, Style, TextAlign, TextRun, TextStyle, UTF16Selection, UnderlineStyle,
    Window, WrappedLine,
};
use unicode_segmentation::*;

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        Enter,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
    ]
);

pub struct TextInput {
    pub focus_handle: FocusHandle,
    pub content: SharedString,
    placeholder: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    /// 多行模式：允许换行、按容器宽度折行并绘制成多行。
    multiline: bool,
    /// 多行模式下的最小行数（内容不足时输入框至少这么高）。
    min_rows: usize,
    /// 单行模式下 shaping 结果（含 null、光标与选区位置）。
    last_layout: Option<ShapedLine>,
    /// 多行模式下 shaping 结果：每个硬行一个 `WrappedLine`（内部可能再折行）。
    last_lines: Vec<WrappedLine>,
    /// 多行模式下的行高，鼠标命中换算需要。
    last_line_height: Pixels,
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
    /// 只读模式：禁止编辑（拦截所有写入路径），但保留光标定位、选择与复制。
    readonly: bool,
}

impl TextInput {
    /// 单行输入框。
    pub fn new(cx: &mut App, placeholder: &str) -> Entity<Self> {
        Self::build(cx, placeholder, false, 1, false)
    }

    /// 多行输入框。`min_rows` 为内容不足时的最小行数。
    pub fn new_multiline(cx: &mut App, placeholder: &str, min_rows: usize) -> Entity<Self> {
        Self::build(cx, placeholder, true, min_rows.max(1), false)
    }

    /// 只读多行输入框（结果预览用）：允许光标定位、选择与复制，但禁止任何编辑写入。
    pub fn new_multiline_readonly(
        cx: &mut App,
        placeholder: &str,
        min_rows: usize,
    ) -> Entity<Self> {
        Self::build(cx, placeholder, true, min_rows.max(1), true)
    }

    fn build(
        cx: &mut App,
        placeholder: &str,
        multiline: bool,
        min_rows: usize,
        readonly: bool,
    ) -> Entity<Self> {
        cx.new(|cx| Self {
            focus_handle: cx.focus_handle(),
            content: "".into(),
            placeholder: placeholder.into(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            multiline,
            min_rows,
            readonly,
            last_layout: None,
            last_lines: Vec::new(),
            last_line_height: px(0.),
            last_bounds: None,
            is_selecting: false,
        })
    }

    /// 清空内容（供「清空」按钮使用）。
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.content = "".into();
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        self.last_lines.clear();
        cx.notify();
    }

    /// 覆盖内容（供「结果回填输入」这类操作用）。
    pub fn set_content(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self.selection_reversed = false;
        self.marked_range = None;
        cx.notify();
    }

    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), cx);
        } else {
            self.move_to(self.selected_range.start, cx)
        }
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.cursor_offset()), cx);
        } else {
            self.move_to(self.selected_range.end, cx)
        }
    }

    fn up(&mut self, _: &Up, _: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(-1, cx)
    }

    fn down(&mut self, _: &Down, _: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(1, cx)
    }

    /// 多行模式下上下移动光标：保持视觉列不变，跳到相邻硬行（同一硬行内的折行不细分）。
    fn move_vertical(&mut self, delta: isize, cx: &mut Context<Self>) {
        if !self.multiline || self.last_lines.is_empty() {
            return;
        }
        let line_height = self.last_line_height;
        let cursor = self.cursor_offset();
        let mut start = 0usize;
        let mut target: Option<usize> = None;

        for (i, line) in self.last_lines.iter().enumerate() {
            let end = start + line.len();
            let is_last = i + 1 == self.last_lines.len();
            if cursor <= end || is_last {
                let local = cursor.saturating_sub(start).min(line.len());
                if let Some(pos) = line.position_for_index(local, line_height) {
                    let dst = i as isize + delta;
                    if dst >= 0 && (dst as usize) < self.last_lines.len() {
                        let dst = dst as usize;
                        let dst_start: usize =
                            self.last_lines[..dst].iter().map(|l| l.len() + 1).sum();
                        let dst_ix = self.last_lines[dst]
                            .index_for_position(point(pos.x, px(0.)), line_height)
                            .unwrap_or_else(|ix| ix);
                        target = Some(dst_start + dst_ix);
                    }
                }
                break;
            }
            start = end + 1;
        }

        if let Some(offset) = target {
            self.move_to(offset.min(self.content.len()), cx);
        }
    }

    fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
        self.select_to(self.content.len(), cx)
    }

    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        // 多行：行首（而不是整个文本开头）。
        let offset = if self.multiline {
            self.content[..self.cursor_offset()]
                .rfind('\n')
                .map(|i| i + 1)
                .unwrap_or(0)
        } else {
            0
        };
        self.move_to(offset, cx);
    }

    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        let offset = if self.multiline {
            self.content[cursor..]
                .find('\n')
                .map(|i| cursor + i)
                .unwrap_or(self.content.len())
        } else {
            self.content.len()
        };
        self.move_to(offset, cx);
    }

    fn enter(&mut self, _: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.replace_text_in_range(None, "\n", window, cx);
        }
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let prev = self.previous_boundary(self.cursor_offset());
            if self.cursor_offset() == prev {
                window.play_system_bell();
                return;
            }
            self.select_to(prev, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            if self.cursor_offset() == next {
                window.play_system_bell();
                return;
            }
            self.select_to(next, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_selecting = true;

        if event.modifiers.shift {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        } else {
            self.move_to(self.index_for_mouse_position(event.position), cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = if self.multiline {
                // 多行：统一成 `\n`，保留换行。
                text.replace("\r\n", "\n").replace('\r', "\n")
            } else {
                // 单行：换行折叠成空格（输入框只有一行）。
                text.replace('\n', " ").replace('\r', " ")
            };
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }

        let Some(bounds) = self.last_bounds.as_ref() else {
            return 0;
        };

        if self.multiline {
            // 逐行（含折行）比对 y，落在哪一行就在哪一行里按 x 取索引。
            let line_height = self.last_line_height;
            if line_height <= px(0.) {
                return self.content.len();
            }
            let local_y = position.y - bounds.top();
            if local_y < px(0.) {
                return 0;
            }
            let mut y = px(0.);
            let mut start = 0usize;
            for line in &self.last_lines {
                let height = line.size(line_height).height;
                if local_y >= y && local_y < y + height {
                    let local = point(position.x - bounds.left(), local_y - y);
                    return (start + line.index_for_position(local, line_height).unwrap_or_else(|ix| ix))
                        .min(self.content.len());
                }
                y += height;
                start += line.len() + 1; // 跳过该行的 `\n`
            }
            return self.content.len();
        }

        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        match self.last_layout.as_ref() {
            Some(line) => line.closest_index_for_x(position.x - bounds.left()),
            None => 0,
        }
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;

        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }

        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;

        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }

        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.readonly {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.marked_range.take();
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.readonly {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        self.selected_range = new_selected_range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .map(|new_range| new_range.start + range.start..new_range.end + range.end)
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());

        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let last_layout = self.last_layout.as_ref()?;
        let range = self.range_from_utf16(&range_utf16);
        Some(Bounds::from_corners(
            point(
                bounds.left() + last_layout.x_for_index(range.start),
                bounds.top(),
            ),
            point(
                bounds.left() + last_layout.x_for_index(range.end),
                bounds.bottom(),
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: gpui_kit::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line_point = self.last_bounds?.localize(&point)?;
        let last_layout = self.last_layout.as_ref()?;

        assert_eq!(last_layout.text, self.content);
        let utf8_index = last_layout.index_for_x(point.x - line_point.x)?;
        Some(self.offset_to_utf16(utf8_index))
    }
}

/// 按文本内容与标记区间构造 shaping 用的 run（标记区间加下划线）。
fn build_runs(
    display_text: &SharedString,
    style: &TextStyle,
    text_color: Hsla,
    marked_range: Option<&Range<usize>>,
) -> Vec<TextRun> {
    let run = TextRun {
        len: display_text.len(),
        font: style.font(),
        color: text_color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    if let Some(marked_range) = marked_range {
        vec![
            TextRun {
                len: marked_range.start,
                ..run.clone()
            },
            TextRun {
                len: marked_range.end - marked_range.start,
                underline: Some(UnderlineStyle {
                    color: Some(run.color),
                    thickness: px(1.0),
                    wavy: false,
                }),
                ..run.clone()
            },
            TextRun {
                len: display_text.len() - marked_range.end,
                ..run
            },
        ]
        .into_iter()
        .filter(|run| run.len > 0)
        .collect()
    } else {
        vec![run]
    }
}

/// 取光标所在的 (行内 x, 行内 y)；多行折行时 y 用于区分折行。
fn position_in_lines(
    lines: &[WrappedLine],
    offset: usize,
    line_height: Pixels,
) -> Option<Point<Pixels>> {
    let mut start = 0usize;
    for line in lines {
        let end = start + line.len();
        if offset <= end {
            let local = offset.saturating_sub(start).min(line.len());
            if let Some(pos) = line.position_for_index(local, line_height) {
                return Some(point(pos.x, pos.y));
            }
            return None;
        }
        start = end + 1;
    }
    None
}

/// 多行选区的矩形块（按视觉行拆开，折行也能正确覆盖）。
fn selection_rects(
    lines: &[WrappedLine],
    range: &Range<usize>,
    line_height: Pixels,
    bounds: &Bounds<Pixels>,
) -> Vec<Bounds<Pixels>> {
    let mut rects = Vec::new();
    let mut line_start = 0usize;

    for line in lines {
        let line_end = line_start + line.len();
        // 选区与本行的交集（选区跨行时，行尾的 `\n` 归上一行，所以用 `<=`）。
        let sel_start = range.start.clamp(line_start, line_end);
        let sel_end = range.end.clamp(line_start, line_end);
        // 本行被选中的尾部长度：`range.end > line_end` 表示选区越过本行末尾。
        let crosses_end = range.end > line_end && range.start <= line_end;
        let touched = crosses_end || sel_end > sel_start;

        if touched {
            let from = line.position_for_index(sel_start - line_start, line_height);
            let to = line.position_for_index(sel_end - line_start, line_height);
            if let (Some(from), Some(to)) = (from, to) {
                let width = line.width();
                let from_row = (f32::from(from.y) / f32::from(line_height)).round() as usize;
                let to_row = (f32::from(to.y) / f32::from(line_height)).round() as usize;
                for row in from_row..=to_row {
                    let x0 = if row == from_row { from.x } else { px(0.) };
                    let x1 = if row == to_row {
                        if crosses_end { width } else { to.x }
                    } else {
                        width
                    };
                    if x1 > x0 {
                        rects.push(Bounds::new(
                            point(
                                bounds.left() + x0,
                                bounds.top() + line_height * row as f32,
                            ),
                            size(x1 - x0, line_height),
                        ));
                    }
                }
            }
        }

        line_start = line_end + 1;
    }

    rects
}

struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    /// 单行模式的 shaping 结果。
    line: Option<ShapedLine>,
    /// 多行模式的 shaping 结果（每个硬行一个，内含折行信息）。
    lines: Vec<WrappedLine>,
    line_height: Pixels,
    cursor: Option<PaintQuad>,
    selection: Vec<PaintQuad>,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let skin = theme::skin(cx);
        let mut style = Style::default();
        style.size.width = relative(1.).into();

        let multiline = self.input.read(cx).multiline;
        if multiline {
            // 多行：高度由内容决定（按可用宽度折行后逐行累加），最小不低于 `min_rows` 行。
            // 注意样式必须在闭包外取好：measure 回调执行时文本样式栈已经不在了。
            let text_style = window.text_style().clone();
            let font_size = text_style.font_size.to_pixels(window.rem_size());
            let line_height = window.pixel_snap(
                text_style
                    .line_height
                    .to_pixels(font_size.into(), window.rem_size()),
            );
            let (display_text, text_color, marked_range, min_rows) = {
                let input = self.input.read(cx);
                if input.content.is_empty() {
                    (
                        input.placeholder.clone(),
                        // 占位符不能写死半透明黑：深色皮肤下要换成半透明白。
                        skin.text_placeholder,
                        None,
                        input.min_rows,
                    )
                } else {
                    (
                        input.content.clone(),
                        text_style.color,
                        input.marked_range.clone(),
                        input.min_rows,
                    )
                }
            };
            let runs = build_runs(&display_text, &text_style, text_color, marked_range.as_ref());
            let min_height = line_height * min_rows as f32;

            let layout_id = window.request_measured_layout(style, move |known, available, window, _| {
                let wrap_width = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                });
                let width = wrap_width.unwrap_or(px(0.));
                let height = match window.text_system().shape_text(
                    display_text.clone(),
                    font_size,
                    &runs,
                    wrap_width,
                    None,
                ) {
                    Ok(lines) => lines
                        .iter()
                        .fold(px(0.), |acc, line| acc + line.size(line_height).height),
                    Err(_) => line_height,
                };
                Size {
                    width,
                    height: height.max(min_height),
                }
            });
            return (layout_id, ());
        }

        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let skin = theme::skin(cx);
        let style = window.text_style().clone();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.pixel_snap(
            style
                .line_height
                .to_pixels(font_size.into(), window.rem_size()),
        );

        let (content, placeholder, selected_range, cursor, marked_range, multiline) = {
            let input = self.input.read(cx);
            (
                input.content.clone(),
                input.placeholder.clone(),
                input.selected_range.clone(),
                input.cursor_offset(),
                input.marked_range.clone(),
                input.multiline,
            )
        };

        let (display_text, text_color) = if content.is_empty() {
            (placeholder, skin.text_placeholder)
        } else {
            (content.clone(), style.color)
        };
        let runs = build_runs(&display_text, &style, text_color, marked_range.as_ref());

        if multiline {
            let lines: Vec<WrappedLine> = window
                .text_system()
                .shape_text(
                    display_text,
                    font_size,
                    &runs,
                    Some(bounds.size.width),
                    None,
                )
                .map(|lines| lines.into_iter().collect())
                .unwrap_or_default();

            let mut selection = Vec::new();
            if !selected_range.is_empty() {
                for rect in selection_rects(&lines, &selected_range, line_height, &bounds) {
                    selection.push(fill(rect, skin.selection));
                }
            }
            let cursor_quad = if selected_range.is_empty() {
                position_in_lines(&lines, cursor, line_height).map(|pos| {
                    fill(
                        Bounds::new(
                            point(bounds.left() + pos.x, bounds.top() + pos.y),
                            size(px(2.), line_height),
                        ),
                        skin.caret,
                    )
                })
            } else {
                None
            };

            return PrepaintState {
                line: None,
                lines,
                line_height,
                cursor: cursor_quad,
                selection,
            };
        }

        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        let cursor_pos = line.x_for_index(cursor);
        let (selection, cursor_quad) = if selected_range.is_empty() {
            (
                Vec::new(),
                Some(fill(
                    Bounds::new(
                        point(bounds.left() + cursor_pos, bounds.top()),
                        size(px(2.), bounds.bottom() - bounds.top()),
                    ),
                    skin.caret,
                )),
            )
        } else {
            (
                vec![fill(
                    Bounds::from_corners(
                        point(
                            bounds.left() + line.x_for_index(selected_range.start),
                            bounds.top(),
                        ),
                        point(
                            bounds.left() + line.x_for_index(selected_range.end),
                            bounds.bottom(),
                        ),
                    ),
                    skin.selection,
                )],
                None,
            )
        };

        PrepaintState {
            line: Some(line),
            lines: Vec::new(),
            line_height,
            cursor: cursor_quad,
            selection,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );

        for quad in prepaint.selection.drain(..) {
            window.paint_quad(quad)
        }

        if let Some(line) = prepaint.line.take() {
            line.paint(
                bounds.origin,
                window.line_height(),
                gpui_kit::TextAlign::Left,
                None,
                window,
                cx,
            )
            .unwrap();

            self.input.update(cx, |input, _cx| {
                input.last_layout = Some(line);
                input.last_bounds = Some(bounds);
            });
        } else {
            // 多行：逐硬行绘制，行内折行由 `WrappedLine::paint` 处理。
            let line_height = prepaint.line_height;
            let mut origin_y = bounds.top();
            for line in &prepaint.lines {
                let _ = line.paint(
                    point(bounds.left(), origin_y),
                    line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                origin_y += line.size(line_height).height;
            }

            // 保存 shaping 结果，供鼠标命中测试换算索引（下一帧绘制前一直有效）。
            let lines = std::mem::take(&mut prepaint.lines);
            self.input.update(cx, |input, _cx| {
                input.last_lines = lines;
                input.last_line_height = line_height;
                input.last_bounds = Some(bounds);
            });
        }

        if focus_handle.is_focused(window) {
            if let Some(cursor) = prepaint.cursor.take() {
                window.paint_quad(cursor);
            }
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        let multiline = self.multiline;
        let readonly = self.readonly;
        let mut el = div()
            .flex()
            .key_context("TextInput")
            .track_focus(&self.focus_handle(cx))
            .cursor(if readonly {
                CursorStyle::Arrow
            } else {
                CursorStyle::IBeam
            })
            // 正文色要显式给：输入内容的 shaping 用的是窗口文本样式（从祖先继承），
            // 不设的话深色皮肤下会拿到默认的近黑色，在暗底上看不见。
            .text_color(skin.text)
            .bg(if readonly {
                skin.input_readonly
            } else {
                skin.input
            })
            .border_1()
            .border_color(skin.input_border)
            .rounded(px(10.))
            .px(px(14.))
            .py(px(9.))
            .line_height(px(if multiline { 22. } else { 30. }))
            .text_size(px(if multiline { 14. } else { 18. }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::copy));

        if !readonly {
            el = el
                .on_action(cx.listener(Self::backspace))
                .on_action(cx.listener(Self::delete))
                .on_action(cx.listener(Self::left))
                .on_action(cx.listener(Self::right))
                .on_action(cx.listener(Self::up))
                .on_action(cx.listener(Self::down))
                .on_action(cx.listener(Self::select_left))
                .on_action(cx.listener(Self::select_right))
                .on_action(cx.listener(Self::home))
                .on_action(cx.listener(Self::end))
                .on_action(cx.listener(Self::enter))
                .on_action(cx.listener(Self::show_character_palette))
                .on_action(cx.listener(Self::paste))
                .on_action(cx.listener(Self::cut))
                .hover(move |s| s.border_color(skin.primary));
        }

        el.child(TextElement { input: cx.entity() })
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

/// 全局注册输入框所需快捷键（退格、方向、全选、复制/粘贴/剪切等）。
///
/// 只需在应用启动时调用一次。
pub fn register_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, None),
        KeyBinding::new("delete", Delete, None),
        KeyBinding::new("left", Left, None),
        KeyBinding::new("right", Right, None),
        KeyBinding::new("up", Up, None),
        KeyBinding::new("down", Down, None),
        KeyBinding::new("shift-left", SelectLeft, None),
        KeyBinding::new("shift-right", SelectRight, None),
        // `secondary` 在 macOS 上是 ⌘、在 Windows/Linux 上是 Ctrl，
        // 不能写死 `cmd-`（那是 Win 键，Windows 上按 Ctrl+C 匹配不到）。
        KeyBinding::new("secondary-a", SelectAll, None),
        KeyBinding::new("secondary-v", Paste, None),
        KeyBinding::new("secondary-c", Copy, None),
        KeyBinding::new("secondary-x", Cut, None),
        KeyBinding::new("home", Home, None),
        KeyBinding::new("end", End, None),
        KeyBinding::new("enter", Enter, None),
        KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, None),
    ]);
}
