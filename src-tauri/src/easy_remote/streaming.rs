//! 客户端统一配置文件：`<exe 同级>\data\data.json`。
//!
//! 「控制端设置」页的持久化位置，存：
//!
//! - `moonlight_dir`：Moonlight 路径（配对 / 串流都从这里定位 `Moonlight.exe`）。
//!   **空 = 本机未安装 Moonlight**，发起串流直接报「未安装」。
//!   只认 exe 口径；指到目录算无效。
//! - `moonlight_display_mode` 等：串流时的 Moonlight 启动参数，以命令行参数
//!   形式传给 `moonlight stream`（不写 Moonlight 的任何配置文件）。
//!
//! **2026-12-21 起 Sunshine 相关字段全部退役**（sunshine_webui_url / flavor /
//! username / password）：本机 Sunshine 端口由 panel 原生的
//! `sunshine::parse_sunshine_config_sync` 直接读 `sunshine\config\sunshine.conf`
//! （第一真源），被控端设置页走 svc 回环分支（127.0.0.1:48979），对端的版本与端口由发现响应直发（见
//! discovery::PeerSunshine 的 `port` + `base_port()`；`webui_url` 只剩旧对端
//! 兼容用途，解析见 [`parse_webui_endpoint`]，版本枚举见
//! [`sunshine_flavor`]）。本模块另保留 [`sunshine_flavor`] 枚举供配对分流用。
//!
//! 另外登录态（server_url / username / token / device_id，见 client::LocalConfig）
//! 也存在这同一份文件里——各模块只合并写回自己的字段（[`update_data_json`]），
//! 不要整文件覆盖。
//!
//! # 为什么放在 exe 同级
//!
//! 与安装布局对齐：`data\` 目录本来就归我们（svc 也在里面写运行时数据），
//! 卸载脚本会整目录清理，便携包整目录拷走也带上配置。
//!
//! # 唯一来源
//!
//! Moonlight / Sunshine 的路径**只**认这份配置（未填 = 未安装该组件，
//! 探测默认值见 [`StreamingConfig::with_layout_defaults`]），不再有环境变量、
//! 硬编码候选、PATH 搜索等任何兜底——否则「到底用了哪个 Moonlight」永远
//! 说不清，排查成本远高于让用户在界面里填一次路径。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 串流配置。`#[serde(default)]` 让旧文件缺字段时自动补默认值。
///
/// **2026-12-21 起不再含 Sunshine 相关字段**（sunshine_webui_url / flavor /
/// username / password 全部退役）：本机 Sunshine 的端口从
/// `sunshine\config\sunshine.conf` 现读（`sunshine::parse_sunshine_config_sync`），
/// 被控端设置页直接
/// 走 svc 回环分支（127.0.0.1:48979），本机 Sunshine 版本概念已随官方版
/// 流程废弃。对端的版本与端口改由发现响应直发（见 discovery::PeerSunshine）。
/// 旧 data.json 里遗留的 sunshine_* 键反序列化时被忽略，落盘保留无害。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamingConfig {
    /// Moonlight 路径，只认 `Moonlight.exe` 完整路径（空 = 未安装）。
    pub moonlight_dir: String,
    /// 显示模式：`fullscreen`（全屏）/ `borderless`（无边框窗口）/ `windowed`（窗口化）。
    /// 启动串流时以 `-display-mode <值>` 传入，恒传（双向生效）。
    pub moonlight_display_mode: String,
    /// 分辨率，形如 `1920x1080`。默认 1080p，恒传。
    pub moonlight_resolution: String,
    /// 帧率（10-480）。默认 60，恒传。
    pub moonlight_fps: u32,
    /// 码率（Kbps，500-500000）。0 = 不传，由 Moonlight 按
    /// `getDefaultBitrate`（分辨率×帧率）自动计算，与前端展示的推荐值同源。
    pub moonlight_bitrate: u32,
    /// HDR：`on`（`-hdr`）/ `off`（`-no-hdr`）。旧文件遗留的空串视同 `off`。
    pub moonlight_hdr: String,
    /// 远程桌面优化的鼠标模式（`-absolute-mouse`，绝对坐标、不加速）。
    /// 关闭时传 `-no-absolute-mouse`（游戏相对鼠标模式）。
    pub moonlight_absolute_mouse: bool,
}

impl Default for StreamingConfig {
    fn default() -> Self {
        Self {
            moonlight_dir: String::new(),
            moonlight_display_mode: "windowed".to_string(),
            moonlight_resolution: "1920x1080".to_string(),
            moonlight_fps: 60,
            moonlight_bitrate: 0,
            moonlight_hdr: "off".to_string(),
            moonlight_absolute_mouse: true,
        }
    }
}

impl StreamingConfig {
    /// 空的字段按 **exe 同级的组件目录是否存在** 探测默认值：
    ///
    /// `moonlight_dir`：`<exe 同级>\moonlight\Moonlight.exe` 存在 →
    /// 填该 **exe 完整路径**（安装时带上了 Moonlight）。
    ///
    /// 不存在 → 字段**保持为空**。空的语义 = 「本机没装 Moonlight」，
    /// `resolve_moonlight_path` 会报「未安装」。
    ///
    /// `Default` 做不了这件事（拿 exe 路径可能失败），所以放在 `load()` 的
    /// 返回路径上：读出来的配置里空字段被就地补上，前端打开「控制端设置」页
    /// 就能看到默认值长什么样。用户在设置页手动填的值优先级永远最高。
    pub fn with_layout_defaults(mut self) -> Self {
        let Some(dir) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        else {
            return self;
        };
        if self.moonlight_dir.trim().is_empty() {
            let exe = dir.join("moonlight").join("Moonlight.exe");
            if exe.is_file() {
                self.moonlight_dir = exe.display().to_string();
            }
        }
        self
    }
}

/// 对端 Sunshine 版本（本机版本概念已随官方版流程废弃）。
///
/// 这是「自动配对逻辑」的分流依据：不同版本的 Sunshine 配对协议细节不同
/// （基地版有 `/api/qr-pair` 预置 PIN、没有 `GET /api/pin`）。未来出现
/// 其他版本时在这里加变体 + 在 pairing/flavor.rs 里补对应策略。
pub mod sunshine_flavor {
    pub const OFFICIAL: &str = "official";
    pub const FOUNDATION: &str = "foundation";

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SunshineFlavor {
        /// 官方 Sunshine。
        Official,
        /// 基地版（AlkaidLab/foundation-sunshine）。
        Foundation,
    }

    impl SunshineFlavor {
        /// 宽松解析：空/未知值一律回落官方版（旧 data.json 没有这个字段）。
        pub fn parse(s: &str) -> Self {
            match s.trim() {
                FOUNDATION => Self::Foundation,
                _ => Self::Official,
            }
        }

        pub fn as_str(&self) -> &'static str {
            match self {
                Self::Official => OFFICIAL,
                Self::Foundation => FOUNDATION,
            }
        }
    }
}

/// 解析 WebUI 地址为 `(scheme, port)`。
///
/// 2026-12-21 起只服务一个用途：**对端发现响应的废弃兼容字段**
/// `webui_url`（discovery::PeerSunshine::base_port，旧版对端只发地址不发
/// port 时用它反推基口）。本机配置已不再有 WebUI 地址字段。
///
/// - scheme 只认 `https://` / `http://` 前缀，其余按 `https`；
/// - 没写端口 → Web UI 默认值 48990；端口非法 → `None`；
/// - host 部分调用方**不要**直接用——对端配置里写的是本机地址
///   （如 `127.0.0.1`），控制端要用对端虚拟 IP 替换。
pub fn parse_webui_endpoint(url: &str) -> Option<(&'static str, u16)> {
    let url = url.trim();
    if url.is_empty() {
        return None;
    }
    let (scheme, rest) = if let Some(rest) = url.strip_prefix("https://") {
        ("https", rest)
    }
    else if let Some(rest) = url.strip_prefix("http://") {
        ("http", rest)
    }
    else {
        ("https", url)
    };
    // 去掉路径部分，只留 host[:port]
    let host_port = rest.split('/').next().unwrap_or(rest);
    let port = match host_port.rsplit_once(':') {
        // IPv6 字面量里没有裸 host:port 的写法（本项目只用 IPv4/本机）
        Some((_, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => {
            p.parse::<u16>().ok()?
        }
        // 没写端口 → Web UI 默认值
        _ => DEFAULT_SUNSHINE_WEBUI_PORT,
    };
    Some((scheme, port))
}

/// Sunshine Web UI 的默认端口（GameStream base 48989 + 1）。
pub const DEFAULT_SUNSHINE_WEBUI_PORT: u16 = 48990;

/// `data.json` 的落盘位置；拿不到 exe 路径时返回 `None`（读→默认值，写→报错）。
fn config_path() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|dir| dir.join("data").join("data.json"))
}

// ---------------------------------------------------------------------------
// data.json 文件级读写（client 模块的登录态也存这份文件，见 client::LocalConfig）
// ---------------------------------------------------------------------------

/// data.json 的进程内写锁：streaming 与 client 两个模块都对同一份文件做
/// 「读出 → 改自己的字段 → 写回」，必须互斥，否则并发写会互相覆盖字段。
static DATA_JSON_WRITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 读 data.json 为任意 JSON；文件不存在 / 坏 JSON / 顶层不是对象都返回 `{}`。
pub(crate) fn read_data_json() -> serde_json::Value {
    let Some(path) = config_path() else {
        return serde_json::json!({});
    };
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .filter(|v| v.is_object())
        .unwrap_or_else(|| serde_json::json!({}))
}

/// 对 data.json 做读-改-写：`mutate` 拿到整个 JSON 对象随便改，其余字段原样保留。
pub(crate) fn update_data_json<F>(mutate: F) -> Result<(), String>
where
    F: FnOnce(&mut serde_json::Value),
{
    let _guard = DATA_JSON_WRITE_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let path = config_path()
        .ok_or_else(|| "拿不到可执行文件路径，无法定位 data/data.json".to_string())?;
    let mut root = read_data_json();
    mutate(&mut root);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("创建 {} 失败：{e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(&root).map_err(|e| format!("序列化配置失败：{e}"))?;
    std::fs::write(&path, text).map_err(|e| format!("写入 {} 失败：{e}", path.display()))
}

/// 读配置。文件不存在 / 不是合法 JSON 都回落默认值（目录字段补 exe 相对布局），
/// 不打断流程。
pub fn load() -> StreamingConfig {
    let fallback = || StreamingConfig::default().with_layout_defaults();
    let Some(path) = config_path() else {
        return fallback();
    };
    match std::fs::read_to_string(&path) {
        // 合法 JSON 也要补：旧文件 / 用户清空的目录字段回落布局默认值。
        Ok(text) => serde_json::from_str::<StreamingConfig>(&text)
            .map(StreamingConfig::with_layout_defaults)
            .unwrap_or_else(|_| fallback()),
        Err(_) => fallback(),
    }
}

/// 保存配置：把 StreamingConfig 的字段合并进 data.json（其余字段原样保留——
/// client 模块的登录态也在这份文件里，不能整文件覆盖）。
fn save(cfg: &StreamingConfig) -> Result<(), String> {
    update_data_json(|root| {
        if let Ok(self_val) = serde_json::to_value(cfg) {
            if let (Some(dst), Some(src)) = (root.as_object_mut(), self_val.as_object()) {
                for (key, value) in src {
                    dst.insert(key.clone(), value.clone());
                }
            }
        }
    })
}

#[tauri::command]
pub fn get_streaming_config() -> StreamingConfig {
    load()
}

#[tauri::command]
pub fn set_streaming_config(config: StreamingConfig) -> Result<(), String> {
    save(&config)
}

/// Moonlight 可执行文件的解析结果：**只认配置**，没有任何其它来源。
///
/// `moonlight_dir` 只认一种填法：直接指到 `Moonlight.exe` 文件（浏览按钮
/// 选出来的也是它）。指到目录、指到别的文件都算无效。找不到就报错，报错
/// 文案直接指回「控制端设置」页，用户知道去哪里修。
pub fn resolve_moonlight_path() -> Result<PathBuf, String> {
    let cfg = load();
    let raw = cfg.moonlight_dir.trim();
    if raw.is_empty() {
        return Err(
            "本机未安装 Moonlight（安装时未勾选 Moonlight 组件），无法发起串流。\
             可在「控制端设置」手动指定 Moonlight.exe 路径，或重装时勾选 Moonlight。"
                .to_string(),
        );
    }
    let configured = PathBuf::from(raw);
    if configured.is_file() {
        return Ok(configured);
    }
    Err(format!(
        "Moonlight 路径无效：{raw}（不是 Moonlight.exe 文件），请到「控制端设置」页重新选择"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_webui_endpoint_scheme_and_port() {
        // 标准形态：scheme + 端口都保留
        assert_eq!(parse_webui_endpoint("https://127.0.0.1:48990"), Some(("https", 48990)));
        // http 的 WebUI 也支持（scheme 跟着配置走）
        assert_eq!(parse_webui_endpoint("http://10.144.1.2:50000/"), Some(("http", 50000)));
        // 没写 scheme → 按 https
        assert_eq!(parse_webui_endpoint("127.0.0.1:48990"), Some(("https", 48990)));
        // 没写端口 → WebUI 默认值
        assert_eq!(
            parse_webui_endpoint("https://127.0.0.1"),
            Some(("https", DEFAULT_SUNSHINE_WEBUI_PORT))
        );
        // 带路径也认
        assert_eq!(parse_webui_endpoint("https://127.0.0.1:48990/#a"), Some(("https", 48990)));
        // 空 / 端口非法
        assert_eq!(parse_webui_endpoint(""), None);
        assert_eq!(parse_webui_endpoint("https://127.0.0.1:abc"), None);
    }

    #[test]
    fn flavor_parse_is_lenient() {
        use sunshine_flavor::SunshineFlavor;
        assert_eq!(SunshineFlavor::parse("foundation"), SunshineFlavor::Foundation);
        assert_eq!(SunshineFlavor::parse(" foundation "), SunshineFlavor::Foundation);
        assert_eq!(SunshineFlavor::parse("official"), SunshineFlavor::Official);
        // 空 / 未知值回落官方版（旧 data.json 没有这个字段）
        assert_eq!(SunshineFlavor::parse(""), SunshineFlavor::Official);
        assert_eq!(SunshineFlavor::parse("whatever"), SunshineFlavor::Official);
        assert_eq!(SunshineFlavor::Official.as_str(), "official");
        assert_eq!(SunshineFlavor::Foundation.as_str(), "foundation");
    }
}
