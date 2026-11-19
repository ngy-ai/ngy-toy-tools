//! dev-tools：基于 GPUI 的桌面小工具集。
//!
//! 启动后默认进入首页（工具分类 + 卡片列表），点击工具卡片进入对应工具页。

// release 构建使用 windows 子系统：双击 exe 只出现 GUI，不弹命令行窗口。
// debug 构建保留控制台，方便看日志和 panic。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_root;
mod home;
mod md5;
mod multiline_field;
mod model;
mod scroll_area;
mod section;
mod settings;
mod skin_picker;
mod state;
mod text_input;
mod theme;
mod timestamp;
mod tool_card;
mod url;
mod base64;
mod json;
mod uuid;
mod sha256;
mod sha1;
mod sha512;
mod hmac;
mod crc32;
mod hex;
mod unicode;

use crate::app_root::AppView;
use crate::state::AppState;
use crate::text_input::register_keys;
use crate::theme::{Preference, SkinPreference};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, WindowAppearance, WindowBackgroundAppearance, WindowBounds, WindowOptions, px, size,
};
use gpui_kit::application;

fn main() {
    application().run(move |cx: &mut App| {
        // 注册输入框所需的全局快捷键
        register_keys(cx);

        // 皮肤偏好：启动时读一次盘，作为全局状态 + 平台外观。
        // 必须在 open_window 之前设置：WindowOptions 里没有 appearance 字段，
        // 只有先设好，第一帧才会是正确的皮肤（Windows 上 set_window_appearance
        // 是空实现，靠 theme::skin() 每帧读偏好兜底，两条路互为保险）。
        let preference = settings::load();
        cx.set_global(SkinPreference(preference));
        cx.set_window_appearance(match preference {
            Preference::System => None,
            Preference::Fixed(polarity) => {
                Some(match polarity {
                    crate::theme::Polarity::Dark => WindowAppearance::Dark,
                    crate::theme::Polarity::Light => WindowAppearance::Light,
                })
            }
        });
        // 设 NGY_SKIN_TRACE=1 时把「偏好 × 平台外观 → 选中的色板」打出来，
        // 供没有交互桌面的环境做皮肤自检（抓不到像素时这是唯一可用的证据）。
        theme::trace("startup", cx);

        // 创建应用级共享状态
        let state = cx.new(|_| AppState::new());

        // 打开主窗口
        let window_size = size(px(1180.), px(820.));
        let bounds = Bounds::centered(None, window_size, cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui_kit::TitlebarOptions {
                    title: Some("开发者小工具".into()),
                    appears_transparent: false,
                    ..Default::default()
                }),
                window_background: WindowBackgroundAppearance::default(),
                ..Default::default()
            },
            move |_, cx| cx.new(|cx| AppView::new(state.clone(), cx)),
        )
        .expect("failed to open main window");

        cx.activate(true);
    });
}
