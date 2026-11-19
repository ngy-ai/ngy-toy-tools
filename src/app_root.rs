//! 根视图：根据 `AppState.current_tool` 在「首页」与「各工具页」之间切换。

use crate::base64::Base64View;
use crate::crc32::Crc32View;
use crate::hex::HexView;
use crate::home::HomeView;
use crate::hmac::HmacView;
use crate::json::JsonView;
use crate::md5::Md5View;
use crate::sha1::Sha1View;
use crate::sha256::Sha256View;
use crate::sha512::Sha512View;
use crate::state::AppState;
use crate::timestamp::TimestampView;
use crate::theme::{self};
use crate::unicode::UnicodeView;
use crate::url::UrlView;
use crate::uuid::UuidView;
use gpui_kit::prelude::*;
use gpui_kit::{div, App, AnyElement, Context, Entity, Render, Window};

/// 应用根视图，持有所有页面实体；按当前路由渲染对应页面。
pub struct AppView {
    state: Entity<AppState>,
    home: Entity<HomeView>,
    timestamp: Entity<TimestampView>,
    md5: Entity<Md5View>,
    url: Entity<UrlView>,
    base64: Entity<Base64View>,
    json: Entity<JsonView>,
    uuid: Entity<UuidView>,
    sha256: Entity<Sha256View>,
    sha1: Entity<Sha1View>,
    sha512: Entity<Sha512View>,
    hmac: Entity<HmacView>,
    crc32: Entity<Crc32View>,
    hex: Entity<HexView>,
    unicode: Entity<UnicodeView>,
}

impl AppView {
    pub fn new(state: Entity<AppState>, cx: &mut App) -> Self {
        let home = cx.new(|cx| HomeView::new(state.clone(), cx));
        let timestamp = cx.new(|cx| TimestampView::new(state.clone(), cx));
        let md5 = cx.new(|cx| Md5View::new(state.clone(), cx));
        let url = cx.new(|cx| UrlView::new(state.clone(), cx));
        let base64 = cx.new(|cx| Base64View::new(state.clone(), cx));
        let json = cx.new(|cx| JsonView::new(state.clone(), cx));
        let uuid = cx.new(|cx| UuidView::new(state.clone(), cx));
        let sha256 = cx.new(|cx| Sha256View::new(state.clone(), cx));
        let sha1 = cx.new(|cx| Sha1View::new(state.clone(), cx));
        let sha512 = cx.new(|cx| Sha512View::new(state.clone(), cx));
        let hmac = cx.new(|cx| HmacView::new(state.clone(), cx));
        let crc32 = cx.new(|cx| Crc32View::new(state.clone(), cx));
        let hex = cx.new(|cx| HexView::new(state.clone(), cx));
        let unicode = cx.new(|cx| UnicodeView::new(state.clone(), cx));

        Self {
            state,
            home,
            timestamp,
            md5,
            url,
            base64,
            json,
            uuid,
            sha256,
            sha1,
            sha512,
            hmac,
            crc32,
            hex,
            unicode,
        }
    }
}

impl Render for AppView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = theme::skin(cx);
        let content: AnyElement = match self.state.read(cx).current_tool {
            None => self.home.clone().into_any_element(),
            Some("timestamp") => self.timestamp.clone().into_any_element(),
            Some("md5") => self.md5.clone().into_any_element(),
            Some("url") => self.url.clone().into_any_element(),
            Some("base64") => self.base64.clone().into_any_element(),
            Some("json") => self.json.clone().into_any_element(),
            Some("uuid") => self.uuid.clone().into_any_element(),
            Some("sha256") => self.sha256.clone().into_any_element(),
            Some("sha1") => self.sha1.clone().into_any_element(),
            Some("sha512") => self.sha512.clone().into_any_element(),
            Some("hmac") => self.hmac.clone().into_any_element(),
            Some("crc32") => self.crc32.clone().into_any_element(),
            Some("hex") => self.hex.clone().into_any_element(),
            Some("unicode") => self.unicode.clone().into_any_element(),
            // 未知 id 兜底回首页
            Some(_) => self.home.clone().into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(skin.canvas)
            .child(content)
    }
}
