//! 皮肤：dark / light 两套色板 + 用户偏好。
//!
//! # 两条设计约束（别绕开）
//!
//! 1. **两套皮肤 = 两列颜色，不是两套代码。** UI 代码里只允许出现 `skin.xxx`，
//!    不允许出现 `if 深色 { ... } else { ... }`。这是 `Skin` 这个结构存在的全部意义；
//!    一旦某处开始按皮肤分支，后面每加一处配色都要改两遍。
//! 2. **皮肤每帧现算，不自持「当前是不是深色」的布尔。** `window.appearance()` /
//!    `cx.window_appearance()` 反映的是平台值：Windows 侧 `gpui_windows` 响应
//!    `ImmersiveColorSet` 时会触发 `appearance_changed` 让窗口重绘，系统一改主题，
//!    下一帧读到的就是新值，订阅是多余的；自己缓存一份状态反而会和平台值异步打架
//!    （表现是界面「先变再弹回去」）。
//!
//! 「固定深色/浅色」在 Windows 上必须由本模块兜底：`App::set_window_appearance`
//! 的 Windows 实现是空实现，只有 macOS 会真的切原生窗口外观。所以 `preference`
//! 参与 `resolve()`，`set_window_appearance` 只是顺带调一下（macOS 需要）。

use gpui_kit::{px, rgb, BoxShadow, Global, Hsla, Window, WindowAppearance};
use std::sync::LazyLock;

/// 一套皮肤的全部颜色。
///
/// **故意不给 `Default`**：新增颜色字段时编译器会强制两套色板都填，
/// 比运行时「浅色下某个颜色还是深色值」的隐性 bug 便宜得多。
///
/// 尺寸 / 时长 / 圆角这类不随皮肤变的东西**不放这里**，避免让人误以为
/// 可以按皮肤给不同尺寸（那会破坏布局一致性）。
pub struct Skin {
    /// 页面底色。
    pub canvas: Hsla,
    /// 卡片 / 顶栏表面色（浅色下比 canvas 亮，深色下也比 canvas 亮）。
    pub surface: Hsla,
    /// 边框 / 分割线。
    pub border: Hsla,
    /// 正文与标题。
    pub text: Hsla,
    /// 描述、计数、次要信息。
    pub text_muted: Hsla,
    /// 更淡的辅助文字（★ 收藏、底部提示）。
    pub text_faint: Hsla,
    /// 输入框占位符（带透明度，压在输入框底色上）。
    pub text_placeholder: Hsla,
    /// 选中文本的高亮底色（带透明度，压在文本下面）。
    pub selection: Hsla,
    /// 文本光标。
    pub caret: Hsla,
    /// 主色（按钮、选中态、强调竖条）。
    pub primary: Hsla,
    /// 主色悬停。
    pub primary_hover: Hsla,
    /// 主色的浅填充（次级按钮底色）。
    pub primary_soft: Hsla,
    /// 压在主色上的文字色。
    pub on_primary: Hsla,
    /// 错误提示。
    pub danger: Hsla,
    /// 滚动条轨道。
    pub scrollbar_track: Hsla,
    /// 滚动条滑块。
    pub scrollbar_thumb: Hsla,
    /// 悬停 / 拖动中的滑块。
    pub scrollbar_thumb_active: Hsla,
    /// 输入框底色。
    pub input: Hsla,
    /// 只读输入框底色（比普通输入框更退后一层）。
    pub input_readonly: Hsla,
    /// 输入框边框。
    pub input_border: Hsla,
    /// 语法高亮：键名（JSON 里引号后跟冒号的那种字符串）。
    pub syntax_key: Hsla,
    /// 语法高亮：字符串值。
    pub syntax_string: Hsla,
    /// 语法高亮：数字。
    pub syntax_number: Hsla,
    /// 语法高亮：字面量（`true` / `false` / `null`）。
    pub syntax_literal: Hsla,
    /// 语法高亮：标点（括号、逗号、冒号）。
    pub syntax_punct: Hsla,
    /// 多行编辑器的行号文字。
    pub gutter_text: Hsla,
    /// 行号栏底色（比输入框底色退后一层，读作「非编辑区」）。
    pub gutter_bg: Hsla,
    /// 行号栏与正文之间的分隔线。
    pub gutter_border: Hsla,
    /// 卡片静态阴影色（含 alpha）。
    pub shadow: Hsla,
    /// 悬停浮起阴影色（含 alpha，浅色下带主色调）。
    pub shadow_hover: Hsla,
    /// 工具卡片图标底色的不透明度：深色下要更实一点才看得见。
    pub tint_alpha: f32,
}

impl Skin {
    /// 卡片静态阴影。几何固定，颜色随皮肤。
    pub fn shade(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(1.), self.shadow)
                .blur_radius(px(3.))
                .spread_radius(px(0.)),
        ]
    }

    /// 悬停时更明显、更柔和的浮起阴影。
    pub fn shade_hover(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(8.), self.shadow_hover)
                .blur_radius(px(20.))
                .spread_radius(px(0.)),
        ]
    }
}

/// `0xRRGGBB` → `Hsla`。
///
/// 不能写成 `const`：`rgb()` 和 `Rgba → Hsla` 都不是 const fn。
fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// 带透明度的 `0xRRGGBB` → `Hsla`（占位符、阴影、选中高亮这类薄涂色）。
fn ca(hex: u32, alpha: f32) -> Hsla {
    rgb(hex).opacity(alpha).into()
}

/// 深色皮肤。
///
/// 底色不用纯黑：Windows 深色任务栏约 `#1F1F1F`，纯黑会和它糊在一起、窗口边界消失。
/// 层级关系与浅色一致 —— surface 比 canvas **亮**，白卡片换成「亮面板浮在暗底上」。
pub static DARK: LazyLock<Skin> = LazyLock::new(|| Skin {
    canvas: c(0x0F1115),
    surface: c(0x191D24),
    border: c(0x2A303B),
    text: c(0xE7EAF0),
    text_muted: c(0x9BA3B4),
    text_faint: c(0x6B7382),
    text_placeholder: ca(0xFFFFFF, 0.30),
    selection: ca(0x818CF8, 0.35),
    // 深色底上光标用主色：纯蓝在暗底上偏闷，和选中高亮也不搭。
    caret: c(0x9BB0FF),
    primary: c(0x818CF8),
    primary_hover: c(0xA5B4FC),
    primary_soft: c(0x232A45),
    on_primary: c(0x11141C),
    danger: c(0xF87171),
    scrollbar_track: c(0x1C2028),
    scrollbar_thumb: c(0x39404E),
    scrollbar_thumb_active: c(0x55617A),
    input: c(0x12151B),
    input_readonly: c(0x0F1115),
    input_border: c(0x333A47),
    // 深色下高亮要提亮、降饱和，否则在小字号正文里发荧光。
    syntax_key: c(0x9BB0FF),
    syntax_string: c(0x7FD88F),
    syntax_number: c(0xF0A868),
    syntax_literal: c(0xC4A6F7),
    syntax_punct: c(0x8A93A6),
    gutter_text: c(0x6B7382),
    // 行号栏比 input 略亮一档，边界靠分隔线而不是明暗差来交代。
    gutter_bg: c(0x171B22),
    gutter_border: c(0x2A303B),
    shadow: ca(0x000000, 0.45),
    shadow_hover: gpui_kit::hsla(0.62, 0.6, 0.5, 0.30),
    tint_alpha: 0.20,
});

/// 浅色皮肤。
///
/// 主色在浅底上压暗一档（`#4F46E5`），否则对比度不足、按钮发飘；
/// 深色下主色反而要提亮（`#818CF8`），两套是各自校过的，别互相抄。
pub static LIGHT: LazyLock<Skin> = LazyLock::new(|| Skin {
    canvas: c(0xF4F6FB),
    surface: c(0xFFFFFF),
    border: c(0xE6E9F0),
    text: c(0x1F2430),
    text_muted: c(0x6B7280),
    text_faint: c(0x9AA3B2),
    text_placeholder: ca(0x000000, 0.2),
    selection: ca(0x3311FF, 0.19),
    // 浅色下沿用原先的纯蓝光标，保持既有观感。
    caret: gpui_kit::blue(),
    primary: c(0x4F46E5),
    primary_hover: c(0x4338CA),
    primary_soft: c(0xEEF2FF),
    on_primary: c(0xFFFFFF),
    danger: c(0xDC2626),
    scrollbar_track: c(0xE9ECF4),
    scrollbar_thumb: c(0xC3CAD8),
    scrollbar_thumb_active: c(0x9AA3B2),
    input: c(0xFFFFFF),
    input_readonly: c(0xF4F6FB),
    input_border: c(0xD7DCE5),
    // 浅底上高亮要压暗、保饱和，否则白底上看不清。
    syntax_key: c(0x4F46E5),
    syntax_string: c(0x0F8A4D),
    syntax_number: c(0xB45309),
    syntax_literal: c(0x7C3AED),
    syntax_punct: c(0x8A93A6),
    gutter_text: c(0x9AA3B2),
    gutter_bg: c(0xF7F9FC),
    gutter_border: c(0xE6E9F0),
    shadow: ca(0x000000, 0.06),
    shadow_hover: gpui_kit::hsla(0.62, 0.45, 0.45, 0.16),
    tint_alpha: 0.12,
});

/// 皮肤明暗极性。
///
/// 默认值取深色：平台读不到外观时（`WindowAppearance::default()` 反而是 `Light`）
/// 按深色兜底，避免「读不到就闪白」。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Polarity {
    #[default]
    Dark,
    Light,
}

impl Polarity {
    /// `WindowAppearance` → 极性。`WindowAppearance` 没有 `is_dark()`，映射得自己写。
    pub fn of(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Polarity::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Polarity::Dark,
        }
    }

    /// 持久化用的键。
    pub fn key(self) -> &'static str {
        match self {
            Polarity::Dark => "dark",
            Polarity::Light => "light",
        }
    }

    /// 宽松解析：忽略大小写与首尾空白，认不出来返回 `None`（调用方退回默认）。
    pub fn from_key(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "dark" => Some(Polarity::Dark),
            "light" => Some(Polarity::Light),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Polarity::Dark => "深色",
            Polarity::Light => "浅色",
        }
    }

    pub fn skin(self) -> &'static Skin {
        match self {
            Polarity::Dark => &DARK,
            Polarity::Light => &LIGHT,
        }
    }
}

/// 用户的皮肤偏好（`System` = 跟随系统外观，是默认）。
///
/// 注意区分：视图里存的是**用户的选择**（本枚举），不是「当前长相」（[`Skin`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Preference {
    #[default]
    System,
    Fixed(Polarity),
}

impl Preference {
    /// 切换控件里的三选项，顺序即显示顺序（「跟随系统」排第一）。
    pub const OPTIONS: [Preference; 3] = [
        Preference::System,
        Preference::Fixed(Polarity::Dark),
        Preference::Fixed(Polarity::Light),
    ];

    /// 结合平台外观，得到这一帧该用的皮肤。
    pub fn resolve(self, appearance: WindowAppearance) -> &'static Skin {
        match self {
            Preference::System => Polarity::of(appearance).skin(),
            Preference::Fixed(polarity) => polarity.skin(),
        }
    }

    /// 持久化用的键。
    pub fn key(self) -> &'static str {
        match self {
            Preference::System => "system",
            Preference::Fixed(polarity) => polarity.key(),
        }
    }

    /// 宽松解析。认不出来返回 `None`；配置文件坏掉时由 `settings::load` 退回 `System`。
    pub fn from_key(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "system" => Some(Preference::System),
            other => Polarity::from_key(other).map(Preference::Fixed),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Preference::System => "跟随系统",
            Preference::Fixed(polarity) => polarity.label(),
        }
    }

    /// 切换控件里这一项当前是否被选中（三项恰好命中一项）。
    pub fn is_selected(self, current: Preference) -> bool {
        self == current
    }
}

/// 皮肤偏好作为 GPUI 全局状态存放：单窗口应用只需要一份，视图不必逐个持有副本。
pub struct SkinPreference(pub Preference);

impl Global for SkinPreference {}

/// 这一帧该用的皮肤。**每个 `render` 开头取一次**，不要跨帧缓存。
pub fn skin(cx: &gpui_kit::App) -> &'static Skin {
    preference(cx).resolve(cx.window_appearance())
}

/// 当前偏好（用户的选择）。
pub fn preference(cx: &gpui_kit::App) -> Preference {
    cx.global::<SkinPreference>().0
}

/// 皮肤自检日志：设了环境变量 `NGY_SKIN_TRACE=1` 才输出。
///
/// 为什么需要它：皮肤是否生效的最强证据本来是「抓窗口像素比亮度」，但在没有交互桌面
/// 的会话里（`GetForegroundWindow() == 0`、屏幕 DC 拒绝访问）抓不到任何像素。
/// 这条日志把「偏好 × 平台外观 → 选中的色板」这条链打出来，配合色板级单测，
/// 在没有桌面的机器上也能验证切换与持久化真的走通了。
pub fn trace(label: &str, cx: &gpui_kit::App) {
    if std::env::var_os("NGY_SKIN_TRACE").is_none() {
        return;
    }
    let preference = preference(cx);
    let appearance = cx.window_appearance();
    let skin = preference.resolve(appearance);
    let which = if std::ptr::eq(skin, &*DARK) {
        "dark"
    } else {
        "light"
    };
    eprintln!(
        "skin-trace {label}: preference={} platform={appearance:?} skin={which} canvas={:?} text={:?}",
        preference.key(),
        skin.canvas,
        skin.text,
    );
}

/// 切换偏好：更新全局 → 平台外观 → 写盘 → 重绘。
///
/// `window.refresh()` 是这里的关键：它让 `window.refreshing` 为真，而
/// `ViewElement` 的 prepaint 缓存在该标志下失效，于是**整棵视图树重渲染**。
/// 只对当前视图 `cx.notify()` 是不够的 —— 颜色是在各视图自己的 `render` 里取的，
/// 别的视图不重渲染就还是旧皮肤。
pub fn set_preference(next: Preference, window: &mut Window, cx: &mut gpui_kit::App) {
    // 去重：每次点击都写一次盘没必要。
    if preference(cx) == next {
        return;
    }

    cx.set_global(SkinPreference(next));
    // macOS 会真的切原生窗口外观（含标题栏）；Windows 是空实现，无害。
    cx.set_window_appearance(match next {
        Preference::System => None,
        Preference::Fixed(Polarity::Dark) => Some(WindowAppearance::Dark),
        Preference::Fixed(Polarity::Light) => Some(WindowAppearance::Light),
    });
    // 后台线程写盘，不阻塞 UI；写失败只影响下次启动的默认值。
    crate::settings::store(next);

    window.refresh();
    trace("switched", cx);
}

#[cfg(test)]
mod tests {
    use super::{Polarity, Preference, Skin, DARK, LIGHT};
    use gpui_kit::{Hsla, Rgba, WindowAppearance};

    /// 按固定顺序取出所有颜色字段，便于「两套逐字段比对」和「漏改一处」检测。
    fn colors(skin: &Skin) -> Vec<(&'static str, Hsla)> {
        vec![
            ("canvas", skin.canvas),
            ("surface", skin.surface),
            ("border", skin.border),
            ("text", skin.text),
            ("text_muted", skin.text_muted),
            ("text_faint", skin.text_faint),
            ("text_placeholder", skin.text_placeholder),
            ("selection", skin.selection),
            ("caret", skin.caret),
            ("primary", skin.primary),
            ("primary_hover", skin.primary_hover),
            ("primary_soft", skin.primary_soft),
            ("on_primary", skin.on_primary),
            ("danger", skin.danger),
            ("scrollbar_track", skin.scrollbar_track),
            ("scrollbar_thumb", skin.scrollbar_thumb),
            ("scrollbar_thumb_active", skin.scrollbar_thumb_active),
            ("input", skin.input),
            ("input_readonly", skin.input_readonly),
            ("input_border", skin.input_border),
            ("shadow", skin.shadow),
            ("shadow_hover", skin.shadow_hover),
        ]
    }

    /// 相对亮度（sRGB 系数足够做「深/浅」这种量级判断），换算成 0~255 便于和抓帧结果对照。
    fn luminance8(color: Hsla) -> f32 {
        let rgba: Rgba = color.into();
        (0.2126 * rgba.r + 0.7152 * rgba.g + 0.0722 * rgba.b) * 255.
    }

    #[test]
    fn every_color_differs_between_the_two_palettes() {
        // 两套皮肤是两列颜色：抄漏一处（深色下某个色还是浅色值）肉眼很难发现，
        // 这条断言把它变成编译后立刻可见的失败。
        let dark = colors(&DARK);
        let light = colors(&LIGHT);
        assert_eq!(dark.len(), light.len());
        for ((name, a), (_, b)) in dark.iter().zip(light.iter()) {
            assert_ne!(
                (a.h, a.s, a.l, a.a),
                (b.h, b.s, b.l, b.a),
                "字段 {name} 在两套皮肤里是同一个颜色"
            );
        }
    }

    #[test]
    fn palettes_are_actually_dark_and_light() {
        // 判据用 0~255 亮度（和抓帧得到的画面均值为同一量纲）：
        // 深色画布应落在 10~25，浅色画布应在 225 以上 —— 两者差一个数量级，几乎不会误判。
        let dark = luminance8(DARK.canvas);
        let light = luminance8(LIGHT.canvas);
        assert!((10.0..=25.0).contains(&dark), "深色画布亮度 {dark:.1} 不在 10~25");
        assert!(light > 225.0, "浅色画布亮度 {light:.1} 太暗");
        assert!(luminance8(DARK.text) > 200.0, "深色皮肤的文字要亮");
        assert!(luminance8(LIGHT.text) < 40.0, "浅色皮肤的文字要暗");
    }

    #[test]
    fn surface_layers_sit_above_canvas_in_both_palettes() {
        // 层级方向一致：卡片（surface）浮在画布（canvas）上。
        // 浅色 = 白卡片浮在灰底上，深色 = 亮面板浮在暗底上，两个方向都对。
        assert!(luminance8(DARK.surface) > luminance8(DARK.canvas));
        assert!(luminance8(LIGHT.surface) > luminance8(LIGHT.canvas));
    }

    #[test]
    fn polarity_maps_all_four_appearances() {
        assert_eq!(Polarity::of(WindowAppearance::Light), Polarity::Light);
        assert_eq!(Polarity::of(WindowAppearance::VibrantLight), Polarity::Light);
        assert_eq!(Polarity::of(WindowAppearance::Dark), Polarity::Dark);
        assert_eq!(Polarity::of(WindowAppearance::VibrantDark), Polarity::Dark);
    }

    #[test]
    fn polarity_key_roundtrip_and_tolerance() {
        for polarity in [Polarity::Dark, Polarity::Light] {
            assert_eq!(Polarity::from_key(polarity.key()), Some(polarity));
        }
        assert_eq!(Polarity::from_key("  DaRk \n"), Some(Polarity::Dark));
        assert_eq!(Polarity::from_key(""), None);
        assert_eq!(Polarity::from_key("blue"), None);
    }

    #[test]
    fn preference_key_roundtrip_and_fallback() {
        for option in Preference::OPTIONS {
            assert_eq!(Preference::from_key(option.key()), Some(option));
        }
        assert_eq!(Preference::from_key("SYSTEM"), Some(Preference::System));
        assert_eq!(Preference::from_key("今天"), None);
    }

    #[test]
    fn system_preference_follows_platform() {
        assert!(std::ptr::eq(
            Preference::System.resolve(WindowAppearance::Dark),
            &*DARK
        ));
        assert!(std::ptr::eq(
            Preference::System.resolve(WindowAppearance::VibrantLight),
            &*LIGHT
        ));
    }

    #[test]
    fn fixed_preference_ignores_platform() {
        // 固定深色：平台说浅色也照样深色（Windows 上 set_window_appearance 是空实现，
        // 所以这条兜底逻辑正是「固定皮肤」真正生效的地方）。
        let fixed = Preference::Fixed(Polarity::Dark);
        assert!(std::ptr::eq(fixed.resolve(WindowAppearance::Light), &*DARK));
    }

    #[test]
    fn exactly_one_option_is_selected_for_every_preference() {
        // 挡住「新增第四个皮肤项忘了改判据」这类问题。
        for current in Preference::OPTIONS {
            let selected = Preference::OPTIONS
                .iter()
                .filter(|option| option.is_selected(current))
                .count();
            assert_eq!(selected, 1, "偏好 {current:?} 命中了 {selected} 个选项");
        }
    }
}
