//! 用户偏好的持久化。
//!
//! 故意**不引任何序列化依赖**：整份配置只有一行 `skin=...`，用极简 `key=value` 文本
//! 就够了，加 serde/toml 只会让依赖树变胖。
//!
//! 失败策略：`load()` 任何失败都静默退回 [`Preference::System`]（跟随系统外观）——
//! 配置文件坏掉不该拦着用户看图。这与项目「绝不静默失败」的原则不冲突：那条是给
//! 「用户主动发起的操作」定的，启动期读偏好退回默认是正确行为。

use crate::theme::Preference;
use std::path::PathBuf;

/// 配置目录名（`%APPDATA%\{APP_DIR}` / `~/.config/{APP_DIR}` / `~/Library/Application Support/{APP_DIR}`）。
/// 跟着包名走，避免改了 `Cargo.toml` 之后配置目录悄悄分家。
const APP_DIR: &str = env!("CARGO_PKG_NAME");
/// 配置文件名。
const FILE: &str = "config";
/// 配置键。
const KEY: &str = "skin";

/// 配置文件路径。取不到系统配置目录时返回 `None`（此时不持久化，仅本次生效）。
pub fn config_path() -> Option<PathBuf> {
    let base = base_dir()?;
    Some(base.join(APP_DIR).join(FILE))
}

fn base_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(PathBuf::from)
    }

    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    }
}

/// 读取偏好。文件不存在 / 读不了 / 内容认不出来，一律退回 [`Preference::System`]。
pub fn load() -> Preference {
    let Some(path) = config_path() else {
        return Preference::System;
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Preference::System;
    };
    decode(&text).unwrap_or_default()
}

/// 后台线程写盘：不阻塞 UI，也不为一次几十字节的写入同步等待。
pub fn store(preference: Preference) {
    let Some(path) = config_path() else {
        return;
    };
    let body = encode(preference);
    std::thread::spawn(move || {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&path, body);
    });
}

/// 配置文本。带两行注释 —— 其中一句写明「删掉本文件即恢复默认」，
/// 比让人去找设置项便宜。
pub fn encode(preference: Preference) -> String {
    format!(
        "# {APP_DIR} 配置\n\
         # 皮肤：system（跟随系统）/ dark / light\n\
         # 删除本文件即恢复默认（跟随系统外观）。\n\
         {KEY}={}\n",
        preference.key()
    )
}

/// 解析配置文本。认不出来的值返回 `None`（调用方决定退回什么）。
pub fn decode(text: &str) -> Option<Preference> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != KEY {
            continue;
        }
        // 文件里有 skin 行但值非法 → 明确返回 None，而不是继续找下一行。
        return Preference::from_key(value);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{decode, encode, KEY};
    use crate::theme::{Polarity, Preference};

    #[test]
    fn encode_decode_roundtrip() {
        for preference in Preference::OPTIONS {
            let text = encode(preference);
            assert!(text.contains(&format!("{KEY}={}", preference.key())));
            assert_eq!(decode(&text), Some(preference));
        }
    }

    #[test]
    fn decode_tolerates_comments_blank_lines_and_spaces() {
        let text = "# 注释\n\n   skin =  LiGhT  \n# 尾注释\n";
        assert_eq!(decode(text), Some(Preference::Fixed(Polarity::Light)));
    }

    #[test]
    fn decode_rejects_bad_input() {
        assert_eq!(decode(""), None);
        assert_eq!(decode("# 只有注释\n"), None);
        assert_eq!(decode("other=1\n"), None);
        assert_eq!(decode("skin=紫色\n"), None);
        assert_eq!(decode("skin\n"), None);
        // skin 行值非法时不再往后找：配置是「最后写入者生效」的单行状态。
        assert_eq!(decode("skin=紫色\nskin=dark\n"), None);
    }
}
