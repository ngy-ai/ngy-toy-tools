//! dev-tools：基于 GPUI 的桌面小工具集。
//!
//! 启动后默认进入首页（工具分类 + 卡片列表），点击工具卡片进入对应工具页。

// release 构建使用 windows 子系统：双击 exe 只出现 GUI，不弹命令行窗口。
// debug 构建保留控制台，方便看日志和 panic。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_root;
mod home;
mod md5;
mod model;
mod scroll_area;
mod section;
mod state;
mod text_input;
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

use crate::app_root::AppView;
use crate::state::AppState;
use crate::text_input::register_keys;
use gpui::prelude::*;
use gpui::{App, Bounds, WindowBackgroundAppearance, WindowBounds, WindowOptions, px, size};
use gpui_platform::application;

fn main() {
    application().run(move |cx: &mut App| {
        // 注册输入框所需的全局快捷键
        register_keys(cx);

        // 创建应用级共享状态
        let state = cx.new(|_| AppState::new());

        // 打开主窗口
        let window_size = size(px(1180.), px(820.));
        let bounds = Bounds::centered(None, window_size, cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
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
