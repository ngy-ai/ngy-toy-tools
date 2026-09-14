//! 应用全局状态。
//!
//! - `current_category`：首页顶部选中的分类（首页内使用）。
//! - `current_tool`：当前打开的具体工具页（`None` 表示停留在首页）。

use crate::model::Category;

#[derive(Debug, Clone)]
pub struct AppState {
    pub current_category: Category,
    pub current_tool: Option<&'static str>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            // 默认进入"全部"
            current_category: Category::All,
            // 默认停留在首页
            current_tool: None,
        }
    }

    pub fn select(&mut self, category: Category) {
        self.current_category = category;
    }

    /// 打开某个具体工具页（按 `model::TOOLS` 中的 `id` 匹配）。
    pub fn open_tool(&mut self, id: &'static str) {
        self.current_tool = Some(id);
    }

    /// 关闭当前工具页，回到首页。
    pub fn back_home(&mut self) {
        self.current_tool = None;
    }
}
