//! 数据模型：分类与工具。

/// 工具分类。
///
/// 目前仅启用 `All` / `DevTools` / `Encrypt` / `Other`，其余枚举项保留以便后续扩展，
/// 渲染时会被过滤掉，不会显示在分类栏上。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    All,
    DevTools,
    Encrypt,
    WebOps,
    Daily,
    Query,
    Webmaster,
    Map,
    Ranking,
    Other,
}

impl Category {
    pub const ALL: &'static [Category] = &[
        Category::All,
        Category::DevTools,
        Category::WebOps,
        Category::Daily,
        Category::Query,
        Category::Webmaster,
        Category::Map,
        Category::Ranking,
    ];

    /// 当前已启用的分类（参与顶部 Tab 与首页分组展示）。
    pub const ENABLED: &'static [Category] = &[Category::DevTools, Category::Encrypt, Category::Other];

    pub fn label(&self) -> &'static str {
        match self {
            Category::All => "全部",
            Category::DevTools => "开发工具",
            Category::Encrypt => "加密解密",
            Category::WebOps => "网站运维",
            Category::Daily => "日常工具",
            Category::Query => "查询对照",
            Category::Webmaster => "站长工具",
            Category::Map => "地图",
            Category::Ranking => "排行榜",
            Category::Other => "其它工具",
        }
    }

    /// 分类对应的左侧分类块标题（在工具列表区按分类分组的标题）。
    pub fn section_title(&self) -> &'static str {
        match self {
            Category::All => "全部工具",
            Category::DevTools => "开发工具",
            Category::Encrypt => "加密解密",
            Category::Other => "其它工具",
            _ => "",
        }
    }
}

/// 单个工具。
#[derive(Debug, Clone)]
pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub view_count: &'static str,
    pub recommended: bool,
    pub category: Category,
    /// 首页卡片左上角的图标（emoji）。
    pub icon: &'static str,
    /// 图标底色主题色（0xRRGGBB）。
    pub color: u32,
}

/// 内置示例数据。
///
/// 当前启用分类：`DevTools`（开发工具）、`Encrypt`（加密解密）、`Other`（其它工具）。
/// 后续新增工具只需在此列表追加，并设置对应的 `category` 即可。
pub const TOOLS: &[Tool] = &[
    Tool {
        id: "timestamp",
        name: "时间戳转换",
        description: "Unix 时间戳与日期互转",
        view_count: "1.24千",
        recommended: true,
        category: Category::DevTools,
        icon: "🕒",
        color: 0x6366F1,
    },
    Tool {
        id: "json",
        name: "JSON 格式化",
        description: "JSON 美化与校验",
        view_count: "1.62千",
        recommended: true,
        category: Category::DevTools,
        icon: "🧾",
        color: 0x8B5CF6,
    },
    Tool {
        id: "uuid",
        name: "UUID 生成",
        description: "生成 UUID v4",
        view_count: "0.87千",
        recommended: false,
        category: Category::DevTools,
        icon: "🆔",
        color: 0xEC4899,
    },
    // ===== 加密解密 =====
    Tool {
        id: "md5",
        name: "MD5在线加密",
        description: "输入字符串生成 MD5",
        view_count: "2.31千",
        recommended: true,
        category: Category::Encrypt,
        icon: "🔐",
        color: 0x0EA5E9,
    },
    Tool {
        id: "sha1",
        name: "SHA1 哈希",
        description: "输入文本生成 SHA1",
        view_count: "0.71千",
        recommended: false,
        category: Category::Encrypt,
        icon: "🔏",
        color: 0x3B82F6,
    },
    Tool {
        id: "sha256",
        name: "SHA256 哈希",
        description: "输入文本生成 SHA256",
        view_count: "0.76千",
        recommended: true,
        category: Category::Encrypt,
        icon: "🛡️",
        color: 0x10B981,
    },
    Tool {
        id: "sha512",
        name: "SHA512 哈希",
        description: "输入文本生成 SHA512",
        view_count: "0.64千",
        recommended: false,
        category: Category::Encrypt,
        icon: "🔒",
        color: 0x0D9488,
    },
    Tool {
        id: "hmac",
        name: "HMAC-SHA256",
        description: "带密钥的消息摘要",
        view_count: "0.58千",
        recommended: false,
        category: Category::Encrypt,
        icon: "🔑",
        color: 0x6366F1,
    },
    Tool {
        id: "crc32",
        name: "CRC32 校验",
        description: "计算文本的 CRC32",
        view_count: "0.52千",
        recommended: false,
        category: Category::Encrypt,
        icon: "🔎",
        color: 0xF97316,
    },
    Tool {
        id: "base64",
        name: "Base64 编解码",
        description: "Base64 编码与解码",
        view_count: "0.98千",
        recommended: false,
        category: Category::Encrypt,
        icon: "📦",
        color: 0xF59E0B,
    },
    Tool {
        id: "url",
        name: "URL 编解码",
        description: "百分号编码与解码",
        view_count: "1.05千",
        recommended: false,
        category: Category::Encrypt,
        icon: "🔗",
        color: 0x14B8A6,
    },
    Tool {
        id: "hex",
        name: "Hex 编解码",
        description: "十六进制编码与解码",
        view_count: "0.61千",
        recommended: false,
        category: Category::Encrypt,
        icon: "🔡",
        color: 0x8B5CF6,
    },
];
