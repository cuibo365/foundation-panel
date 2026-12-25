//! 控制端查询对端 Sunshine 的端口（发现服务的**客户端**这一半）。
//!
//! # 为什么需要它
//!
//! Sunshine 的 `port` 允许用户在被控端手改 `sunshine.conf`，控制端不可能猜到
//! 对端改成了什么。与其扫端口 / 让用户手动填（一张虚拟网里可能有多台被控端，
//! 每台端口可以各自不同），不如让被控端自己把答案说出来：
//!
//! - 被控端在**固定端口**（默认 48979 = Sunshine 基口 48989 − 10）监听，
//!   `GET /discover` 返回 `{installed, flavor, port}`，`port` 是
//!   **GameStream 基口**（被控端直接读 `sunshine.conf` 现下发，2026-12-20
//!   改版；旧版对端下发的是 Web UI 完整地址 `webui_url`，由控制端 −1 反推，
//!   [`PeerSunshine::base_port`] 同时兼容两种）；
//! - 控制端在配对 / 探测 / 串流前先查一次，**后续所有连接（含 mTLS 配对、
//!   Moonlight 串流）全部直连真实端口**。配对所需的 Web UI 请求走被控端
//!   同一端口的代理（`/peer/*`，svc 用 local-auth.token 认证本机
//!   Sunshine），**不再下发 Sunshine 账密**（2026-12-18 改版）。
//!
//! 控制端**必须**查到发现服务才继续：查不到视为「对端未运行 easy-remote
//! 服务」直接报错——产品语义就是被控端必须装好服务才能被控制，控制端不允许
//! 拿默认端口盲连（见 [`super::runtime`] 的调度器与动作路径约定）。
//!
//! # 服务端在哪
//!
//! **不在这个进程里**。应答那一半跑在 `easy-remote-svc`（Windows 系统服务）里，
//! 见 `easy-remote-svc/src/discovery.rs`。原因：本进程是 GUI、属于用户会话，
//! 开机还没人登录（或停在锁屏 / 登录界面）时压根不存在，那时发现服务就跟着
//! 消失，而「无人登录」正是最需要远程值守的场景。
//!
//! 本文件只保留查询逻辑，端口常量与响应体字段必须与服务端保持一致：
//! 端口 = [`DEFAULT_DISCOVERY_PORT`]，认证 = HTTP Basic（用户名 = 网络名、
//! 密码 = 网络密钥）。
//!
//! # 认证
//!
//! 控制端发请求时用本机运行网络的名 / 密钥逐套尝试（同机可能先后加入过
//! 多个网络），401 就换下一套；全部 401 视为「两台设备不在同一个网络」。

use std::time::Duration;
use tauri::AppHandle;

/// 发现服务的固定监听端口：**Sunshine 基口 − 10**（基口 48989 → 48979）。
///
/// 基口安装时写进被控端的 `sunshine.conf`（见 `build/easy-remote-foundation.iss`），
/// 所以这个偏移端口是常量。必须与服务端 `easy-remote-svc/src/discovery.rs`
/// 与 vplus `SunshineDiscovery.PORT` 一致。自 2026-12-18 起不再使用旧的 12011。
pub const DEFAULT_DISCOVERY_PORT: u16 = 48979;

/// 允许用环境变量覆盖端口，换端口调试时不必重编。
pub fn discovery_port() -> u16 {
    std::env::var("CC_REMOTE_DISCOVERY_PORT")
        .ok()
        .and_then(|v| v.trim().parse::<u16>().ok())
        .unwrap_or(DEFAULT_DISCOVERY_PORT)
}

/// 503 的两种情形在报错文本里的标记（调度器据此区分「没装」与「没启动」）。
///
/// 只在这里定义一份：调度器引用常量，不去匹配裸字面量。
pub const MARK_NOT_INSTALLED: &str = "未安装 Sunshine";
pub const MARK_NOT_RUNNING: &str = "Sunshine 未启动";

/// `GET /sunshine` 的响应体：对端 Sunshine 的连接信息。
///
/// 服务端（生成这份 JSON 的那一侧）已经搬到 `easy-remote-svc`，所以本进程
/// 只做反序列化。`Serialize` 仍然保留：调用方若要把整份信息回给前端，
/// 不必再手拼一份结构。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PeerSunshine {
    /// **GameStream 基口**（2026-12-20 新字段）：被控端从
    /// `sunshine.conf` 的 `port` 现读直接下发（默认 48989）。控制端不再
    /// 自己 −1 反推。`0` = 旧版对端没下发这个字段（serde default），走
    /// [`Self::base_port`] 的 webui_url 兼容路径。
    #[serde(default)]
    pub port: u16,
    /// **已废弃（2026-12-20）**：旧版对端下发 Web UI 完整地址（形如
    /// `https://127.0.0.1:48990`），GameStream base = 端口 − 1 由控制端
    /// 反推。字段保留只为兼容旧对端的响应，取端口一律走
    /// [`Self::base_port`]。
    #[serde(default)]
    pub webui_url: String,
    /// 对端 Sunshine 版本（`official` 官方版 / `foundation` 基地版），
    /// 控制端据此选择自动配对逻辑（见 [`crate::easy_remote::streaming::sunshine_flavor`]）。
    /// 新版服务端恒下发 `foundation`。
    #[serde(default)]
    pub flavor: String,
    /// **已废弃（2026-12-18）**：服务端不再下发 Sunshine 账密，配对请求全部
    /// 走被控端发现端口的代理（basic auth = 网络名/密钥）。字段保留只为
    /// 反序列化兼容旧对端，不再消费。
    #[serde(default)]
    #[allow(dead_code)]
    pub username: String,
    /// 同上，已废弃。
    #[serde(default)]
    #[allow(dead_code)]
    pub password: String,
    /// 对端局域网 IPv4 列表（2026-12-24 新字段，svc 的 `discover_handler`
    /// 下发）。控制端逐个 TCP 探测后优选「物理直连」地址；旧版对端不下发
    /// → 空列表，退回虚拟 IP 直连。
    #[serde(default)]
    pub lan_ips: Vec<String>,
}

impl PeerSunshine {
    /// 对端 Sunshine 的 **GameStream 基口**。优先用新版 `port` 字段；旧版
    /// 对端只下发 `webui_url`，此时按老规则「Web UI 端口 − 1」反推。
    /// 两处都拿不到 → `None`（调用方报「无法确定对端端口」）。
    pub fn base_port(&self) -> Option<u16> {
        if self.port != 0 {
            return Some(self.port);
        }
        crate::easy_remote::streaming::parse_webui_endpoint(&self.webui_url)
            .and_then(|(_, webui_port)| webui_port.checked_sub(1))
    }
}

/// 剥离 host 上可能携带的 `:端口` 后缀，返回纯 IP。
///
/// 端口**一律**以发现服务下发为准（被控端设置页配置），host 上显式写的端口
/// 不生效——统一语义，避免「带端口就绕过发现服务」的暗门。
pub fn split_host(raw: &str) -> String {
    let raw = raw.trim();
    // IPv6 字面量暂不支持：本项目只用隧道里的 IPv4 虚拟地址。
    if let Some((head, tail)) = raw.rsplit_once(':') {
        if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
            return head.to_string();
        }
    }
    raw.to_string()
}

/// 查询对端的 Sunshine 连接信息。
///
/// 用本机已知网络凭据逐套尝试：网络错误直接放弃（换凭据救不了不通的网络），
/// 401 换下一套，全部 401 视为查不到（两台设备不在同一个网络 / 凭据不一致）。
///
/// 返回值三态：
/// - `Ok(Some)`：对端可用，拿到了连接信息；
/// - `Ok(None)`：查不到（网络不通 / 鉴权失败 / 响应异常），调用方给通用报错；
/// - `Err(text)`：**对端明确说了不支持**（503，Sunshine 未装/未启动），
///   报错文案来自对端，直接透传给用户。
///
/// 凭据（2026-12-25 拍板）：本机已知网络凭据逐套尝试只服务于**请求本身的
/// Basic 认证**，命中的凭据不外传——凭据不一致则组网都不可能成功，消费方
/// （配对代理请求）直接取本机唯一那套配置即可，无需从这里二次传递。
pub(crate) async fn fetch_peer_sunshine_hit(
    app: &AppHandle,
    host: &str,
) -> Result<Option<PeerSunshine>, String> {
    let host = host.trim();
    if host.is_empty() {
        return Ok(None);
    }
    // 调用链上 host 已先经 split_host 剥离端口后缀，这里是裸 IP。
    let url = format!("http://{host}:{}/discover", discovery_port());
    // 虚拟网地址不走系统代理（与 pairing::http_client 同理：dev 环境的
    // HTTPS_PROXY 会把隧道 IP 塞给代理导致握手 RST）。3 秒覆盖虚拟网 RTT。
    let client = match reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(3))
        .build()
    {
        Ok(client) => client,
        Err(e) => {
            log::warn!("[discovery] 构建 HTTP 客户端失败：{e}");
            return Ok(None);
        }
    };
    let creds = crate::easy_remote::collect_network_credentials(app).await;
    if creds.is_empty() {
        log::warn!(
            "[discovery] 本机没有可用的网络凭据（没有任何已保存的网络配置），无法通过对端发现服务的 Basic 认证"
        );
        return Ok(None);
    }
    for (name, secret) in &creds {
        let resp = match client
            .get(&url)
            .basic_auth(name, Some(secret))
            .send()
            .await
        {
            Ok(resp) => resp,
            Err(e) => {
                log::warn!("[discovery] 查询 {url} 失败：{e}");
                return Ok(None);
            }
        };
        match resp.status().as_u16() {
            200 => {
                return match resp.json::<PeerSunshine>().await {
                    Ok(info) => {
                        // 成功日志在调用侧（discovery_scheduler 的
                        // `[discover] {ip} ok（耗时）：候选 [...]`），那里信息
                        // 更全（带耗时 + 候选 IP 全列表），这里不再重复打。
                        Ok(Some(info))
                    }
                    Err(e) => {
                        log::warn!("[discovery] 解析 {url} 响应失败：{e}");
                        Ok(None)
                    }
                };
            }
            // 对端装了 easy-remote 但 Sunshine 不可用：明确的「不支持远程
            // 控制」，透传对端的解释给调用方，别让用户以为是网络或配对问题。
            // 503 有两种（svc 的探活结果）：
            //   - sunshine_not_installed：根本没装 Sunshine；
            //   - sunshine_not_running：装了但没启动（探活失败）。
            503 => {
                // 读 body 里的 error 字段区分两种。body 读失败就按「未安装」
                // 处理（保守：没装的话更常见，且文案都指向被控端）。
                let body = resp.text().await.unwrap_or_default();
                if body.contains("sunshine_not_running") {
                    log::warn!("[discovery] {url} 返回 503：对端的 Sunshine 未启动");
                    return Err(format!(
                        "被控端的 {MARK_NOT_RUNNING}（请在被控端启动 Sunshine 后重试）"
                    ));
                }
                log::warn!("[discovery] {url} 返回 503：对端未安装 Sunshine");
                return Err(format!(
                    "被控端{MARK_NOT_INSTALLED}（不支持远程控制）——\
                     需要在被控端安装 easy-remote 时勾选 Sunshine 组件"
                ));
            }
            // 这套凭据对端不认，换下一套（同机可能保存过多个网络的配置）。
            401 => continue,
            code => {
                log::warn!("[discovery] 查询 {url} 返回 {code}");
                return Ok(None);
            }
        }
    }
    log::warn!(
        "[discovery] {url} 鉴权失败：本机 {} 套网络凭据均被拒绝——两台设备可能不在同一个网络里",
        creds.len()
    );
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_host_strips_explicit_port() {
        assert_eq!(split_host("10.144.0.2"), "10.144.0.2");
        assert_eq!(split_host("10.144.0.2:40000"), "10.144.0.2");
        assert_eq!(split_host(" 10.144.0.2 "), "10.144.0.2");
    }
}
