//! App 私有数据的统一落盘位置。
//!
//! 全部放 exe 同级的 `data\`（参考 easy-remote-client 的做法：exe 目录即
//! 安装根，数据随身携带、绿色可搬）。不再用 `%APPDATA%\Sunshine GUI`：
//! fork 与原版 Sunshine GUI 并存时数据天然隔离，多实例/多份安装也不串。
//!
//! 调用方一律经本模块取目录，禁止再散写 `dirs::config_dir().join("Sunshine GUI")`。

use std::path::PathBuf;

/// exe 所在目录（安装根）。拿不到时退回当前目录，调用方自行兜底。
pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// exe 同级的 `data\` 目录（easy-remote-client 同款布局）。
pub fn data_dir() -> PathBuf {
    exe_dir().join("data")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_is_sibling_of_exe() {
        let dir = data_dir();
        assert!(dir.ends_with("data"), "data_dir should end with data: {dir:?}");
        assert!(dir.starts_with(exe_dir()));
    }
}
